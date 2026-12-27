//! Earlier builds added a status line to the user's Claude Code settings. It is no longer
//! needed, so connecting removes it. Everything else in that file belongs to the user and
//! keeps its value and its order.

use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use serde_json::{Map, Value};

const HELPER: &str = "limitloom-claude-bridge.exe";
const KEY: &str = "statusLine";
const BYTE_ORDER_MARK: &[u8] = b"\xef\xbb\xbf";

/// A failure leaves an entry that does nothing. The next connection tries again.
pub fn remove_status_line(app_data: &Path, configuration: Option<&Path>) {
    if let Some(directory) = configuration {
        let _ = remove_entry(&directory.join("settings.json"));
    }
    let _ = fs::remove_dir_all(app_data.join("claude-bridge"));
}

fn remove_entry(file: &Path) -> io::Result<()> {
    // Following a link would change a file somewhere else.
    if fs::symlink_metadata(file)?.is_symlink() {
        return Ok(());
    }
    let original = fs::read(file)?;
    let text = original.strip_prefix(BYTE_ORDER_MARK).unwrap_or(&original);
    let mut values: Map<String, Value> = serde_json::from_slice(text)?;
    let own = values
        .get(KEY)
        .and_then(|entry| entry.get("command")?.as_str())
        .is_some_and(is_own_command);
    if !own {
        return Ok(());
    }
    values.shift_remove(KEY);
    let mut updated = serde_json::to_string_pretty(&values)?;
    if original.ends_with(b"\n") {
        updated.push('\n');
    }
    if original.windows(2).any(|pair| pair == b"\r\n") {
        updated = updated.replace('\n', "\r\n");
    }
    // Claude Code may have saved the file in the meantime. Its version wins.
    if fs::read(file)? == original {
        replace(file, updated.as_bytes())?;
        let _ = fs::remove_file(with_suffix(file, ".limitloom-backup"));
    }
    Ok(())
}

/// The command starts our helper and nothing else, quoted for either shell or not.
fn is_own_command(command: &str) -> bool {
    let command = command.trim();
    let path = command.strip_prefix("& ").unwrap_or(command);
    let quoted = path
        .strip_prefix('\'')
        .and_then(|path| path.strip_suffix('\''));
    let path = quoted
        .unwrap_or(path)
        .replace(r"'\''", "")
        .replace("''", "");
    let plain = quoted.is_some() || !path.contains(char::is_whitespace);
    plain
        && path.ends_with(&format!("/{HELPER}"))
        && !path.contains(['\'', '"', '|', ';', '&', '<', '>', '$', '`', '\n'])
}

/// Readers see either the old or the new file, never a part of it.
fn replace(target: &Path, content: &[u8]) -> io::Result<()> {
    let temporary = with_suffix(target, ".limitloom-tmp");
    let mut file = OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&temporary)?;
    let written = file.write_all(content).and_then(|()| file.sync_all());
    drop(file);
    written
        .and_then(|()| fs::rename(&temporary, target))
        .inspect_err(|_| {
            let _ = fs::remove_file(&temporary);
        })
}

fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);
    name.into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removes_only_the_entry_of_an_earlier_build() {
        let root = std::env::temp_dir().join(format!("limitloom {}", uuid::Uuid::new_v4()));
        let user = root.join(".claude");
        fs::create_dir_all(root.join("claude-bridge")).unwrap();
        fs::create_dir_all(&user).unwrap();
        let file = user.join("settings.json");
        let after = |content: &str| {
            fs::write(&file, content).unwrap();
            remove_status_line(&root, Some(&user));
            fs::read_to_string(&file).unwrap()
        };
        let entry = |command: &str| {
            format!(
                "{{\r\n  \"z\": 1,\r\n  \"statusLine\": {{ \"type\": \"command\", \"command\": \"{command}\" }},\r\n  \"a\": [\r\n    2\r\n  ]\r\n}}\r\n"
            )
        };
        let clean = "{\r\n  \"z\": 1,\r\n  \"a\": [\r\n    2\r\n  ]\r\n}\r\n";
        fs::write(user.join("settings.json.limitloom-backup"), "copy").unwrap();
        for own in [
            "C:/Users/Ç/Limitloom/limitloom-claude-bridge.exe",
            "'C:/a b/limitloom-claude-bridge.exe'",
            "& 'C:/a b/limitloom-claude-bridge.exe'",
        ] {
            assert_eq!(after(&entry(own)), clean, "{own}");
        }
        assert_eq!(fs::read_dir(&user).unwrap().count(), 1);
        assert!(!root.join("claude-bridge").exists());
        for foreign in [
            entry("my-line.sh"),
            entry("node line.js C:/x/limitloom-claude-bridge.exe"),
            entry("tee log | C:/x/limitloom-claude-bridge.exe"),
            "// comment\n{}".into(),
            String::new(),
        ] {
            assert_eq!(after(&foreign), foreign);
        }
        remove_status_line(&root, Some(&root.join("missing")));
        remove_status_line(&root, None);
        fs::remove_dir_all(root).unwrap();
    }
}
