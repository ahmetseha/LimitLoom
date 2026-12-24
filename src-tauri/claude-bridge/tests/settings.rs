//! The user's settings file. Every test uses a directory of its own below `target`.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use claude_bridge::integration;
use claude_bridge::settings::{Entry, NotChanged, Settings};

const HELPER: &str = "C:/Apps/Limitloom/limitloom-claude-bridge.exe";

fn directory(name: &str) -> PathBuf {
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("settings Ç {name}"));
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(&directory).unwrap();
    directory
}

fn files(directory: &Path) -> Vec<String> {
    let entries = fs::read_dir(directory).unwrap();
    let mut names: Vec<_> = entries
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

#[test]
fn connecting_and_disconnecting_restores_the_file_byte_for_byte() {
    let helper = Path::new(HELPER);
    for (name, original) in [
        (
            "order",
            "{\n  \"zeta\": 1,\n  \"alpha\": {\n    \"b\": [\n      1.5,\n      \"ğ\"\n    ],\n    \"a\": null\n  }\n}\n",
        ),
        ("no newline", "{\n  \"model\": \"opus\"\n}"),
        ("windows", "{\r\n  \"model\": \"opus\"\r\n}\r\n"),
    ] {
        let directory = directory(name);
        let file = directory.join("settings.json");
        fs::write(&file, original).unwrap();
        let settings = Settings::in_directory(directory.clone());
        assert_eq!(settings.entry(helper), Entry::Missing);

        settings.install(helper).unwrap();
        assert_eq!(settings.entry(helper), Entry::Installed);
        let text = fs::read_to_string(&file).unwrap();
        let value: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(value["statusLine"]["command"], HELPER);
        assert_eq!(value["statusLine"]["type"], "command");
        assert_eq!(
            files(&directory),
            ["settings.json", "settings.json.limitloom-backup"]
        );
        let backup = fs::read_to_string(directory.join("settings.json.limitloom-backup"));
        assert_eq!(backup.unwrap(), original, "{name}");
        settings.install(helper).unwrap();
        assert_eq!(
            fs::read_to_string(&file).unwrap(),
            text,
            "repeating changes nothing"
        );

        settings.uninstall().unwrap();
        assert_eq!(fs::read_to_string(&file).unwrap(), original, "{name}");
        assert_eq!(files(&directory), ["settings.json"]);
    }
}

#[test]
fn changes_made_in_between_survive() {
    let directory = directory("between");
    let file = directory.join("settings.json");
    let settings = Settings::in_directory(directory);
    settings.install(Path::new(HELPER)).unwrap();
    let text = fs::read_to_string(&file).unwrap();
    fs::write(&file, text.replacen('{', "{\n  \"added\": true,", 1)).unwrap();
    settings.uninstall().unwrap();
    assert_eq!(
        fs::read_to_string(&file).unwrap(),
        "{\n  \"added\": true\n}\n"
    );
}

#[test]
fn a_foreign_status_line_is_never_touched() {
    let helper = Path::new(HELPER);
    for command in [
        "~/.claude/statusline.sh",
        "tee log.txt | C:/Apps/limitloom-claude-bridge.exe",
        "C:/Apps/limitloom-claude-bridge.exe --quiet",
        "notes.sh limitloom-claude-bridge.exe",
        "'C:/a'; & 'C:/Apps/limitloom-claude-bridge.exe'",
    ] {
        let directory = directory("foreign");
        let file = directory.join("settings.json");
        let line = serde_json::json!({ "statusLine": { "type": "command", "command": command } });
        fs::write(&file, line.to_string()).unwrap();
        let settings = Settings::in_directory(directory.clone());
        assert_eq!(settings.entry(helper), Entry::Foreign, "{command}");
        assert_eq!(settings.install(helper), Err(NotChanged));
        settings.uninstall().unwrap();
        assert_eq!(fs::read_to_string(&file).unwrap(), line.to_string());
        assert_eq!(files(&directory), ["settings.json"]);
    }
}

#[test]
fn an_entry_of_an_earlier_installation_is_updated() {
    let directory = directory("moved");
    let settings = Settings::in_directory(directory.clone());
    let old = Path::new(r"D:\Eski Yer\O'Kaya\limitloom-claude-bridge.exe");
    for command in [
        integration::bash_command(old),
        integration::powershell_command(old),
    ] {
        let line = serde_json::json!({ "statusLine": { "type": "command", "command": command, "padding": 2 } });
        fs::write(directory.join("settings.json"), line.to_string()).unwrap();
        assert_eq!(settings.entry(old), Entry::Installed);
        assert_eq!(settings.entry(Path::new(HELPER)), Entry::Missing);
        settings.install(Path::new(HELPER)).unwrap();
        assert_eq!(settings.entry(Path::new(HELPER)), Entry::Installed);
        let text = fs::read_to_string(directory.join("settings.json")).unwrap();
        assert!(text.contains("\"padding\": 2"));
    }
}

#[test]
fn unreadable_files_stay_as_they_are() {
    for (name, text, blocks_removal) in [
        ("comment", "{ // mine\n}", false),
        ("list", "[]", false),
        (
            "broken",
            "{ \"statusLine\": limitloom-claude-bridge.exe",
            true,
        ),
    ] {
        let directory = directory(name);
        let file = directory.join("settings.json");
        fs::write(&file, text).unwrap();
        let settings = Settings::in_directory(directory.clone());
        assert_eq!(settings.entry(Path::new(HELPER)), Entry::Unreadable);
        assert_eq!(settings.install(Path::new(HELPER)), Err(NotChanged));
        assert_eq!(settings.uninstall().is_err(), blocks_removal, "{name}");
        assert_eq!(fs::read_to_string(&file).unwrap(), text);
    }
    assert_eq!(Settings::in_directory("relative".into()).file(), None);
}

/// What the uninstaller runs.
#[test]
fn the_helper_removes_its_own_entry() {
    let directory = directory("uninstall");
    let settings = Settings::in_directory(directory.clone());
    settings.install(Path::new(HELPER)).unwrap();
    let status = Command::new(env!("CARGO_BIN_EXE_limitloom-claude-bridge"))
        .arg("--uninstall")
        .env("CLAUDE_CONFIG_DIR", &directory)
        .env("LOCALAPPDATA", &directory)
        .status()
        .unwrap();
    assert!(status.success());
    assert_eq!(settings.entry(Path::new(HELPER)), Entry::Missing);
}
