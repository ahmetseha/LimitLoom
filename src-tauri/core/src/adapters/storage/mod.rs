//! SQLite repository. The core thread is the only writer.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

use jiff::Timestamp;
use rusqlite::{Connection, ErrorCode, OpenFlags, OptionalExtension, params};
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::application::contract::StorageHealth;
use crate::application::ports::{ConnectionRecord, Storage, StorageFailed, StoredData};
use crate::domain::alerts::AlertPeriod;
use crate::domain::preferences::Preferences;
use crate::domain::quota::{Risk, WindowKey};

const FILE_NAME: &str = "limitloom.db";

/// Append only. The position is the schema version.
const MIGRATIONS: &[&str] = &[include_str!("../../../migrations/0001_initial.sql")];

pub struct SqliteStorage {
    connection: Connection,
}

impl From<rusqlite::Error> for StorageFailed {
    fn from(_: rusqlite::Error) -> Self {
        Self
    }
}

impl SqliteStorage {
    /// Never deletes or rewrites a file it cannot understand.
    pub fn open(app_data: &Path) -> Result<Self, StorageHealth> {
        fs::create_dir_all(app_data).map_err(|_| StorageHealth::Unavailable)?;
        let path = app_data.join(FILE_NAME);
        if path.exists() {
            inspect(&path)?;
        }
        let mut connection = Connection::open(&path).map_err(|error| health(&error))?;
        migrate(&mut connection, MIGRATIONS).map_err(|error| health(&error))?;
        Ok(Self { connection })
    }

    /// Sets an unusable database aside under a new name and starts with an empty one.
    pub fn replace_unusable(app_data: &Path) -> Result<Self, StorageHealth> {
        let suffix = Timestamp::now().as_second();
        for extension in ["", "-wal", "-shm"] {
            let source = app_data.join(format!("{FILE_NAME}{extension}"));
            let target = app_data.join(format!("{FILE_NAME}.unusable-{suffix}{extension}"));
            match fs::rename(source, target) {
                Err(error) if error.kind() != io::ErrorKind::NotFound => {
                    return Err(StorageHealth::Unavailable);
                }
                _ => {}
            }
        }
        Self::open(app_data)
    }

    /// Older databases that were set aside during a recovery.
    pub fn remove_unusable_copies(app_data: &Path) -> io::Result<()> {
        let prefix = format!("{FILE_NAME}.unusable-");
        for entry in fs::read_dir(app_data)? {
            let path: PathBuf = entry?.path();
            let name = path.file_name().map(|name| name.to_string_lossy());
            if name.is_some_and(|name| name.starts_with(&prefix)) {
                fs::remove_file(path)?;
            }
        }
        Ok(())
    }
}

/// Reads the version without write access, so an unknown file stays untouched.
fn inspect(path: &Path) -> Result<(), StorageHealth> {
    let connection = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .map_err(|error| health(&error))?;
    let _ = connection.busy_timeout(Duration::from_secs(2));
    let version = schema_version(&connection).map_err(|error| health(&error))?;
    if version > MIGRATIONS.len() {
        return Err(StorageHealth::Newer);
    }
    let check: String = connection
        .query_row("PRAGMA quick_check(1)", [], |row| row.get(0))
        .map_err(|error| health(&error))?;
    if check == "ok" {
        Ok(())
    } else {
        Err(StorageHealth::Damaged)
    }
}

fn health(error: &rusqlite::Error) -> StorageHealth {
    match error.sqlite_error_code() {
        Some(
            ErrorCode::DatabaseBusy
            | ErrorCode::DatabaseLocked
            | ErrorCode::CannotOpen
            | ErrorCode::PermissionDenied
            | ErrorCode::ReadOnly
            | ErrorCode::DiskFull
            | ErrorCode::SystemIoFailure,
        ) => StorageHealth::Unavailable,
        _ => StorageHealth::Damaged,
    }
}

fn schema_version(connection: &Connection) -> rusqlite::Result<usize> {
    let version: i64 = connection.query_row("PRAGMA user_version", [], |row| row.get(0))?;
    Ok(usize::try_from(version).unwrap_or(usize::MAX))
}

fn migrate(connection: &mut Connection, migrations: &[&str]) -> rusqlite::Result<()> {
    connection.busy_timeout(Duration::from_secs(2))?;
    let current = schema_version(connection)?;
    for (index, sql) in migrations.iter().enumerate().skip(current) {
        let transaction = connection.transaction()?;
        transaction.execute_batch(sql)?;
        transaction.pragma_update(None, "user_version", (index + 1) as i64)?;
        transaction.commit()?;
    }
    Ok(())
}

fn to_text(value: &impl Serialize) -> Result<String, StorageFailed> {
    serde_json::to_string(value).map_err(|_| StorageFailed)
}

fn from_text<T: DeserializeOwned>(text: &str) -> Result<T, StorageFailed> {
    serde_json::from_str(text).map_err(|_| StorageFailed)
}

impl Storage for SqliteStorage {
    fn load(&mut self) -> Result<StoredData, StorageFailed> {
        let stored: Option<(i64, String)> = self
            .connection
            .query_row("SELECT version, document FROM preferences", [], |row| {
                Ok((row.get(0)?, row.get(1)?))
            })
            .optional()?;
        let (preferences_version, preferences) = match stored {
            Some((version, document)) => {
                let preferences: Preferences = from_text(&document)?;
                if !preferences.is_valid() {
                    return Err(StorageFailed);
                }
                (version as u64, preferences)
            }
            None => (0, Preferences::default()),
        };

        let connections = self
            .connection
            .prepare("SELECT provider_id, connection_id, generation, enabled FROM connections")?
            .query_map([], |row| {
                Ok(ConnectionRecord {
                    provider_id: row.get(0)?,
                    connection_id: row.get(1)?,
                    generation: row.get::<_, i64>(2)? as u64,
                    enabled: row.get(3)?,
                })
            })?
            .collect::<rusqlite::Result<_>>()?;

        let mut alerts = Vec::new();
        let mut statement = self.connection.prepare(
            "SELECT connection_id, generation, bucket_id, slot, duration_seconds, reset_at, level
             FROM announced_levels",
        )?;
        let mut rows = statement.query([])?;
        while let Some(row) = rows.next()? {
            let period = AlertPeriod {
                connection_id: row.get(0)?,
                generation: row.get::<_, i64>(1)? as u64,
                window: WindowKey {
                    bucket_id: row.get(2)?,
                    slot: from_text(&row.get::<_, String>(3)?)?,
                    duration_seconds: row.get(4)?,
                },
                reset_at: Timestamp::from_second(row.get(5)?).ok(),
            };
            alerts.push((period, from_text::<Risk>(&row.get::<_, String>(6)?)?));
        }
        Ok(StoredData {
            preferences,
            preferences_version,
            connections,
            alerts,
        })
    }

    fn save_preferences(
        &mut self,
        preferences: &Preferences,
        version: u64,
    ) -> Result<(), StorageFailed> {
        self.connection.execute(
            "INSERT INTO preferences (id, version, document) VALUES (1, ?1, ?2)
             ON CONFLICT (id) DO UPDATE SET version = ?1, document = ?2",
            params![version as i64, to_text(preferences)?],
        )?;
        Ok(())
    }

    fn save_connection(&mut self, connection: &ConnectionRecord) -> Result<(), StorageFailed> {
        self.connection.execute(
            "INSERT INTO connections (provider_id, connection_id, generation, enabled)
             VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT (provider_id) DO UPDATE
             SET connection_id = ?2, generation = ?3, enabled = ?4",
            params![
                connection.provider_id,
                connection.connection_id,
                connection.generation as i64,
                connection.enabled
            ],
        )?;
        Ok(())
    }

    fn save_alerts(&mut self, alerts: &[(AlertPeriod, Risk)]) -> Result<(), StorageFailed> {
        let transaction = self.connection.transaction()?;
        transaction.execute("DELETE FROM announced_levels", [])?;
        for (period, risk) in alerts {
            let Some(reset_at) = period.reset_at else {
                continue;
            };
            transaction.execute(
                "INSERT INTO announced_levels VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    period.connection_id,
                    period.generation as i64,
                    period.window.bucket_id,
                    to_text(&period.window.slot)?,
                    period.window.duration_seconds,
                    reset_at.as_second(),
                    to_text(risk)?
                ],
            )?;
        }
        transaction.commit()?;
        Ok(())
    }

    fn clear(&mut self) -> Result<(), StorageFailed> {
        let transaction = self.connection.transaction()?;
        for table in ["preferences", "connections", "announced_levels"] {
            transaction.execute(&format!("DELETE FROM {table}"), [])?;
        }
        transaction.commit()?;
        self.connection.execute_batch("VACUUM")?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::engine::new_connection;
    use crate::domain::preferences::ThemePreference;
    use crate::domain::quota::WindowSlot;

    fn directory(name: &str) -> PathBuf {
        let unique = uuid::Uuid::new_v4();
        let path = std::env::temp_dir().join(format!("limitloom-test-{name}-{unique}"));
        fs::create_dir_all(&path).unwrap();
        path
    }

    #[test]
    fn data_survives_reopening_and_clear_removes_all_of_it() {
        let directory = directory("roundtrip");
        let preferences = Preferences {
            theme: ThemePreference::Light,
            ..Preferences::default()
        };
        let connection = ConnectionRecord {
            enabled: true,
            generation: 4,
            ..new_connection("example")
        };
        let period = AlertPeriod {
            connection_id: "c".into(),
            generation: 2,
            window: WindowKey {
                bucket_id: "çoklu".into(),
                slot: WindowSlot::Secondary,
                duration_seconds: None,
            },
            reset_at: Timestamp::from_second(2_000_000_000).ok(),
        };
        let alerts = vec![(period, Risk::Critical)];
        {
            let mut storage = SqliteStorage::open(&directory).unwrap();
            assert_eq!(storage.load().unwrap().preferences_version, 0);
            storage.save_preferences(&preferences, 1).unwrap();
            storage.save_connection(&connection).unwrap();
            storage.save_alerts(&alerts).unwrap();
        }
        let mut storage = SqliteStorage::open(&directory).unwrap();
        let stored = storage.load().unwrap();
        assert_eq!(stored.preferences, preferences);
        assert_eq!(stored.preferences_version, 1);
        assert_eq!(stored.connections, [connection]);
        assert_eq!(stored.alerts, alerts);

        storage.clear().unwrap();
        let empty = storage.load().unwrap();
        assert!(empty.connections.is_empty() && empty.alerts.is_empty());
        assert_eq!(empty.preferences, Preferences::default());
        drop(storage);
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn unusable_files_are_kept_until_the_user_decides() {
        let directory = directory("recovery");
        let path = directory.join(FILE_NAME);
        let garbage = b"this is definitely not a database file, not even close";
        fs::write(&path, garbage).unwrap();
        let opened = SqliteStorage::open(&directory);
        assert_eq!(opened.err(), Some(StorageHealth::Damaged));
        assert_eq!(fs::read(&path).unwrap(), garbage);

        let copies = || {
            fs::read_dir(&directory)
                .unwrap()
                .filter(|entry| {
                    let name = entry.as_ref().unwrap().file_name();
                    name.to_string_lossy().contains("unusable")
                })
                .count()
        };
        drop(SqliteStorage::replace_unusable(&directory).unwrap());
        assert_eq!(copies(), 1);
        SqliteStorage::remove_unusable_copies(&directory).unwrap();
        assert_eq!(copies(), 0);

        let newer = Connection::open(&path).unwrap();
        newer.pragma_update(None, "user_version", 99).unwrap();
        drop(newer);
        let opened = SqliteStorage::open(&directory);
        assert_eq!(opened.err(), Some(StorageHealth::Newer));
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn a_failing_migration_leaves_the_previous_version() {
        let mut connection = Connection::open_in_memory().unwrap();
        let broken = ["CREATE TABLE a (x);", "CREATE TABLE b (x); NOT SQL;"];
        assert!(migrate(&mut connection, &broken).is_err());
        assert_eq!(schema_version(&connection).unwrap(), 1);
        assert!(connection.prepare("SELECT * FROM b").is_err());
        let fixed = ["CREATE TABLE a (x);", "CREATE TABLE b (x);"];
        migrate(&mut connection, &fixed).unwrap();
        assert_eq!(schema_version(&connection).unwrap(), 2);
    }
}
