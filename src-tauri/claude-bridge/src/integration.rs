//! Commands for the user's Claude Code configuration. Claude Code runs status line
//! commands through Git Bash if it is installed and through PowerShell otherwise.

use std::path::{Path, PathBuf};

pub const HELPER: &str = "limitloom-claude-bridge.exe";

/// One command that means the same in both shells, or `None` if the path needs quotes.
pub fn shared_command(helper: &Path) -> Option<String> {
    let path = forward_slashes(helper);
    path.chars()
        .all(|character| character.is_alphanumeric() || "/:._-".contains(character))
        .then_some(path)
}

pub fn bash_command(helper: &Path) -> String {
    format!("'{}'", forward_slashes(helper).replace('\'', r"'\''"))
}

pub fn powershell_command(helper: &Path) -> String {
    format!("& '{}'", forward_slashes(helper).replace('\'', "''"))
}

/// For a script that already stored its stdin in `input`.
pub fn bash_script_line(helper: &Path) -> String {
    let command = bash_command(helper);
    format!("printf '%s' \"$input\" | {command} --quiet >/dev/null 2>&1 || true")
}

/// For a script that already stored its stdin in `$payload`.
pub fn powershell_script_line(helper: &Path) -> String {
    let command = powershell_command(helper);
    format!(
        "$before = $global:LASTEXITCODE; $payload | {command} --quiet *> $null; $global:LASTEXITCODE = $before"
    )
}

fn forward_slashes(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

/// The command for this computer. Only paths that need quotes depend on the shell.
pub fn command(helper: &Path) -> String {
    shared_command(helper).unwrap_or_else(|| {
        if git_bash_is_installed() {
            bash_command(helper)
        } else {
            powershell_command(helper)
        }
    })
}

/// Whether a configured command starts exactly this helper, in any supported form.
pub fn starts(command: &str, helper: &Path) -> bool {
    let command = command.trim();
    shared_command(helper).is_some_and(|own| own == command)
        || bash_command(helper) == command
        || powershell_command(helper) == command
}

/// A command that does nothing but start the helper, wherever it is installed. A line
/// that combines it with something else belongs to the user.
pub fn is_own_command(command: &str) -> bool {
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

fn git_bash_is_installed() -> bool {
    let chosen = std::env::var_os("CLAUDE_CODE_GIT_BASH_PATH").map(PathBuf::from);
    let program_files = std::env::var_os("ProgramFiles")
        .map(|root| PathBuf::from(root).join("Git").join("bin").join("bash.exe"));
    let path = std::env::var_os("PATH").unwrap_or_default();
    chosen
        .into_iter()
        .chain(program_files)
        .chain(std::env::split_paths(&path).map(|directory| directory.join("git.exe")))
        .any(|file| file.is_absolute() && file.is_file())
}
