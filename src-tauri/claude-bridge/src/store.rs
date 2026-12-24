use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;

use jiff::Timestamp;
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::{APP_IDENTIFIER, BridgeConfig, Observation, Reading, SCHEMA_VERSION};

const DIRECTORY: &str = "claude-bridge";
const CONFIG_FILE: &str = "bridge.json";
const OBSERVATION_FILE: &str = "observation.json";
const LOCK_FILE: &str = "bridge.lock";
const MAX_FILE_BYTES: u64 = 16 * 1024;
const LOCK_ATTEMPTS: u32 = 40;
const LOCK_PAUSE: Duration = Duration::from_millis(5);

#[derive(Debug)]
pub enum StoreError {
    Io(io::Error),
    /// Another process held the lock for longer than a status line may wait.
    Busy,
    /// The directory or a file inside it is a link. Nothing is followed or written.
    Redirected,
}

impl From<io::Error> for StoreError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StoreOutcome {
    Stored,
    /// The same numbers were already recorded. The original observation time is kept.
    Unchanged,
    /// A process that started later already published its reading.
    Superseded,
    Disabled,
    Empty,
}

/// The fixed, app-owned directory both processes meet in.
#[derive(Debug, Clone)]
pub struct Bridge {
    directory: PathBuf,
}

impl Bridge {
    pub fn in_app_data(app_data: &Path) -> Self {
        Self {
            directory: app_data.join(DIRECTORY),
        }
    }

    /// Resolves the same location as the app without accepting a path argument.
    pub fn for_current_user() -> Option<Self> {
        let local = PathBuf::from(std::env::var_os("LOCALAPPDATA")?);
        local
            .is_absolute()
            .then(|| Self::in_app_data(&local.join(APP_IDENTIFIER)))
    }

    pub fn directory(&self) -> &Path {
        &self.directory
    }

    pub fn config(&self) -> Option<BridgeConfig> {
        self.read::<BridgeConfig>(CONFIG_FILE)
            .filter(|config| config.schema_version == SCHEMA_VERSION)
    }

    /// Returns the observation only if it belongs to the given consent generation.
    pub fn observation(&self, generation: u64) -> Option<Observation> {
        self.read::<Observation>(OBSERVATION_FILE)
            .filter(|found| found.schema_version == SCHEMA_VERSION)
            .filter(|found| found.generation == generation)
    }

    /// Replaces the consent. A new generation removes whatever was recorded before.
    pub fn configure(&self, config: &BridgeConfig) -> Result<(), StoreError> {
        fs::create_dir_all(&self.directory)?;
        let _lock = self.lock()?;
        let keeps_observation = config.enabled
            && self
                .config()
                .is_some_and(|previous| previous.generation == config.generation);
        self.replace(CONFIG_FILE, config)?;
        if !keeps_observation {
            remove_if_present(&self.directory.join(OBSERVATION_FILE))?;
        }
        Ok(())
    }

    /// Removes consent and observation. The helper is inert afterwards.
    pub fn clear(&self) -> Result<(), StoreError> {
        if !self.directory.exists() {
            return Ok(());
        }
        let _lock = self.lock()?;
        remove_if_present(&self.directory.join(CONFIG_FILE))?;
        remove_if_present(&self.directory.join(OBSERVATION_FILE))?;
        Ok(())
    }

    /// `captured_at` is taken when the helper starts, so a delayed process cannot
    /// overwrite the reading of one that started after it.
    pub fn record(
        &self,
        reading: Reading,
        captured_at: Timestamp,
    ) -> Result<StoreOutcome, StoreError> {
        if reading.is_empty() {
            return Ok(StoreOutcome::Empty);
        }
        if !self.config().is_some_and(|config| config.enabled) {
            return Ok(StoreOutcome::Disabled);
        }
        let _lock = self.lock()?;
        // Consent may have been withdrawn while this process waited for the lock.
        let Some(config) = self.config().filter(|config| config.enabled) else {
            return Ok(StoreOutcome::Disabled);
        };
        if let Some(previous) = self.observation(config.generation) {
            if previous.five_hour == reading.five_hour && previous.seven_day == reading.seven_day {
                return Ok(StoreOutcome::Unchanged);
            }
            if previous.observed_at > captured_at {
                return Ok(StoreOutcome::Superseded);
            }
        }
        self.replace(
            OBSERVATION_FILE,
            &Observation {
                schema_version: SCHEMA_VERSION,
                generation: config.generation,
                observed_at: captured_at,
                five_hour: reading.five_hour,
                seven_day: reading.seven_day,
            },
        )?;
        Ok(StoreOutcome::Stored)
    }

    fn lock(&self) -> Result<File, StoreError> {
        if is_link(&self.directory) || is_link(&self.directory.join(LOCK_FILE)) {
            return Err(StoreError::Redirected);
        }
        let file = OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(self.directory.join(LOCK_FILE))?;
        for _ in 0..LOCK_ATTEMPTS {
            if file.try_lock().is_ok() {
                return Ok(file);
            }
            thread::sleep(LOCK_PAUSE);
        }
        Err(StoreError::Busy)
    }

    fn read<T: DeserializeOwned>(&self, name: &str) -> Option<T> {
        let path = self.directory.join(name);
        if is_link(&self.directory) || is_link(&path) {
            return None;
        }
        let mut bytes = Vec::new();
        File::open(path)
            .ok()?
            .take(MAX_FILE_BYTES + 1)
            .read_to_end(&mut bytes)
            .ok()?;
        if bytes.len() as u64 > MAX_FILE_BYTES {
            return None;
        }
        serde_json::from_slice(&bytes).ok()
    }

    /// Callers hold the lock, so one fixed temporary name is enough and a crash can
    /// leave at most one partial file that the next write replaces.
    fn replace(&self, name: &str, value: &impl Serialize) -> Result<(), StoreError> {
        let target = self.directory.join(name);
        let temporary = self.directory.join(format!("{name}.tmp"));
        if is_link(&target) {
            return Err(StoreError::Redirected);
        }
        remove_if_present(&temporary)?;
        let mut file = OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&temporary)?;
        file.write_all(&serde_json::to_vec(value).map_err(io::Error::other)?)?;
        file.sync_all()?;
        drop(file);
        fs::rename(&temporary, &target)?;
        Ok(())
    }
}

pub(crate) fn is_link(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|metadata| metadata.file_type().is_symlink())
}

pub(crate) fn remove_if_present(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}
