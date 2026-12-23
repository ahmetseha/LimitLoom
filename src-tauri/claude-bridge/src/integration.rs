//! Texts that users copy into their own configuration. Claude Code runs status line
//! commands through Git Bash if it is installed and through PowerShell otherwise.

use std::path::Path;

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
