//! The `statusLine` entry in the user's Claude Code settings. Everything else in that
//! file belongs to the user and keeps its value and its order.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

use serde_json::{Map, Value, json};

use crate::integration;
use crate::store::{is_link, remove_if_present};

const FILE: &str = "settings.json";
const KEY: &str = "statusLine";
const BACKUP_SUFFIX: &str = ".limitloom-backup";
const TEMPORARY_SUFFIX: &str = ".limitloom-tmp";
const MAX_BYTES: u64 = 4 * 1024 * 1024;
const BYTE_ORDER_MARK: &[u8] = b"\xef\xbb\xbf";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Entry {
    Installed,
    Missing,
    /// Another status line. It is never changed.
    Foreign,
    /// Not valid JSON, a link or not accessible. The file is left alone.
    Unreadable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NotChanged;

impl From<io::Error> for NotChanged {
    fn from(_: io::Error) -> Self {
        Self
    }
}

#[derive(Debug, Clone)]
pub struct Settings {
    /// `None` if the system does not say where the user's files are.
    directory: Option<PathBuf>,
}

struct Document {
    /// Exactly what was read. Empty if the file does not exist.
    original: Vec<u8>,
    values: Map<String, Value>,
}

impl Settings {
    pub fn in_directory(directory: PathBuf) -> Self {
        Self {
            directory: directory.is_absolute().then_some(directory),
        }
    }

    pub fn for_current_user() -> Self {
        let chosen = std::env::var_os("CLAUDE_CONFIG_DIR").filter(|value| !value.is_empty());
        let directory = chosen.map(PathBuf::from).or_else(|| {
            std::env::var_os("USERPROFILE").map(|home| PathBuf::from(home).join(".claude"))
        });
        Self::in_directory(directory.unwrap_or_default())
    }

    pub fn file(&self) -> Option<PathBuf> {
        self.directory.as_ref().map(|found| found.join(FILE))
    }

    pub fn entry(&self, helper: &Path) -> Entry {
        let Ok(document) = self.read() else {
            return Entry::Unreadable;
        };
        match document.values.get(KEY) {
            None | Some(Value::Null) => Entry::Missing,
            Some(entry) => match command_of(entry) {
                Some(command) if integration::starts(command, helper) => Entry::Installed,
                // Points to an earlier installation directory.
                Some(command) if integration::is_own_command(command) => Entry::Missing,
                _ => Entry::Foreign,
            },
        }
    }

    /// Adds the entry after saving a copy of the file next to it.
    pub fn install(&self, helper: &Path) -> Result<(), NotChanged> {
        match self.entry(helper) {
            Entry::Installed => return Ok(()),
            Entry::Missing => {}
            Entry::Foreign | Entry::Unreadable => return Err(NotChanged),
        }
        let mut document = self.read()?;
        let command = json!(integration::command(helper));
        match document.values.get_mut(KEY) {
            Some(Value::Object(entry)) => {
                entry.insert("command".into(), command);
            }
            _ => {
                let entry = json!({ "type": "command", "command": command });
                document.values.insert(KEY.into(), entry);
            }
        }
        let file = self.file().ok_or(NotChanged)?;
        if !document.original.is_empty() {
            self.replace(&with_suffix(&file, BACKUP_SUFFIX), &document.original)?;
        }
        self.write(&document)
    }

    /// Removes the entry if it is ours, and then the copy that `install` saved.
    pub fn uninstall(&self) -> Result<(), NotChanged> {
        let Ok(mut document) = self.read() else {
            return if self.mentions_helper() {
                Err(NotChanged)
            } else {
                Ok(())
            };
        };
        let own = document
            .values
            .get(KEY)
            .and_then(command_of)
            .is_some_and(integration::is_own_command);
        if !own {
            return Ok(());
        }
        document.values.shift_remove(KEY);
        self.write(&document)?;
        let file = self.file().ok_or(NotChanged)?;
        // The user's settings are complete again. A copy that stays behind is harmless.
        let _ = remove_if_present(&with_suffix(&file, BACKUP_SUFFIX));
        Ok(())
    }

    /// For a file that cannot be parsed or is a link: is there anything to remove at all?
    fn mentions_helper(&self) -> bool {
        self.file()
            .and_then(|file| fs::read(file).ok())
            .is_some_and(|text| String::from_utf8_lossy(&text).contains(integration::HELPER))
    }

    fn read(&self) -> Result<Document, NotChanged> {
        let original = self.read_bytes()?;
        let text = original.strip_prefix(BYTE_ORDER_MARK).unwrap_or(&original);
        let values = if text.iter().all(u8::is_ascii_whitespace) {
            Map::new()
        } else {
            serde_json::from_slice(text).map_err(|_| NotChanged)?
        };
        Ok(Document { original, values })
    }

    fn read_bytes(&self) -> Result<Vec<u8>, NotChanged> {
        let file = self.file().ok_or(NotChanged)?;
        if is_link(&file) {
            return Err(NotChanged);
        }
        let mut bytes = Vec::new();
        match File::open(file) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(bytes),
            opened => opened?.take(MAX_BYTES + 1).read_to_end(&mut bytes)?,
        };
        if bytes.len() as u64 > MAX_BYTES {
            return Err(NotChanged);
        }
        Ok(bytes)
    }

    fn write(&self, document: &Document) -> Result<(), NotChanged> {
        let file = self.file().ok_or(NotChanged)?;
        let mut text = serde_json::to_string_pretty(&document.values).map_err(|_| NotChanged)?;
        if document.original.is_empty() || document.original.ends_with(b"\n") {
            text.push('\n');
        }
        if document.original.windows(2).any(|pair| pair == b"\r\n") {
            text = text.replace('\n', "\r\n");
        }
        // Claude Code may have saved the file in the meantime. Its version wins.
        if self.read_bytes()? != document.original {
            return Err(NotChanged);
        }
        self.replace(&file, text.as_bytes())
    }

    /// Readers see either the old or the new file, never a part of it.
    fn replace(&self, target: &Path, content: &[u8]) -> Result<(), NotChanged> {
        let directory = self.directory.as_ref().ok_or(NotChanged)?;
        fs::create_dir_all(directory)?;
        if is_link(target) {
            return Err(NotChanged);
        }
        let temporary = with_suffix(target, TEMPORARY_SUFFIX);
        remove_if_present(&temporary)?;
        let mut file = OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&temporary)?;
        let written = file.write_all(content).and_then(|()| file.sync_all());
        drop(file);
        written
            .and_then(|()| fs::rename(&temporary, target))
            .map_err(|error| {
                let _ = remove_if_present(&temporary);
                error.into()
            })
    }
}

fn command_of(entry: &Value) -> Option<&str> {
    entry.get("command")?.as_str()
}

fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);
    name.into()
}
