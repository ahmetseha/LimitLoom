use std::path::Path;

use claude_bridge::integration;
use claude_bridge::settings::{Entry, Settings};
use serde_json::json;

use crate::application::contract::{Shell, ShellSnippet, StatusLineSetup, StatusLineState};

pub fn describe(helper: &Path, user: &Settings) -> StatusLineSetup {
    let snippet = |shell, code| ShellSnippet { shell, code };
    let settings = match integration::shared_command(helper) {
        Some(command) => vec![snippet(Shell::Any, settings_json(&command))],
        None => vec![
            snippet(
                Shell::GitBash,
                settings_json(&integration::bash_command(helper)),
            ),
            snippet(
                Shell::PowerShell,
                settings_json(&integration::powershell_command(helper)),
            ),
        ],
    };
    StatusLineSetup {
        state: if helper.is_file() {
            match user.entry(helper) {
                Entry::Installed => StatusLineState::Installed,
                Entry::Missing => StatusLineState::Missing,
                Entry::Foreign => StatusLineState::Foreign,
                Entry::Unreadable => StatusLineState::Unreadable,
            }
        } else {
            StatusLineState::HelperMissing
        },
        settings_file: user
            .file()
            .map(|file| file.to_string_lossy().into_owned())
            .unwrap_or_default(),
        settings,
        scripts: vec![
            snippet(Shell::GitBash, integration::bash_script_line(helper)),
            snippet(
                Shell::PowerShell,
                integration::powershell_script_line(helper),
            ),
        ],
    }
}

fn settings_json(command: &str) -> String {
    let command = json!(command);
    format!(
        "{{\n  \"statusLine\": {{\n    \"type\": \"command\",\n    \"command\": {command}\n  }}\n}}"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_are_valid_json_for_every_path() {
        let commands = |path: &str| -> Vec<String> {
            describe(Path::new(path), &Settings::in_directory("".into()))
                .settings
                .iter()
                .map(|snippet| {
                    let parsed: serde_json::Value = serde_json::from_str(&snippet.code).unwrap();
                    parsed["statusLine"]["command"].as_str().unwrap().to_owned()
                })
                .collect()
        };
        assert_eq!(commands(r"C:\Çağrı\b.exe"), ["C:/Çağrı/b.exe"]);
        assert_eq!(
            commands(r"C:\Çağrı O'Kaya\b.exe"),
            [r"'C:/Çağrı O'\''Kaya/b.exe'", "& 'C:/Çağrı O''Kaya/b.exe'"]
        );
    }
}
