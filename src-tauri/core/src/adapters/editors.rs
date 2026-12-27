//! Official editor extensions bring their own copy of a command line tool.

use std::path::{Path, PathBuf};

const EDITORS: [&str; 4] = [".vscode", ".vscode-insiders", ".cursor", ".windsurf"];

/// Directories `inner` of all installed versions of one extension. Newest version first.
pub fn extension_directories(home: &Path, extension: &str, inner: &str) -> Vec<PathBuf> {
    let mut found: Vec<(Vec<u64>, PathBuf)> = EDITORS
        .iter()
        .filter_map(|editor| std::fs::read_dir(home.join(editor).join("extensions")).ok())
        .flat_map(|entries| entries.flatten())
        .filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            let version = name.strip_prefix(extension)?.strip_prefix('-')?;
            let version = version.split('-').next()?.split('.');
            let version = version.map_while(|part| part.parse().ok()).collect();
            Some((version, entry.path().join(inner)))
        })
        .collect();
    found.sort_by(|first, second| second.0.cmp(&first.0));
    found.into_iter().map(|(_, directory)| directory).collect()
}
