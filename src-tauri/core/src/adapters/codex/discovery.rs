use std::path::{Path, PathBuf};

const PACKAGE_EXECUTABLES: [&str; 2] = [
    "vendor/x86_64-pc-windows-msvc/bin/codex.exe",
    // Layout used by older npm releases.
    "vendor/x86_64-pc-windows-msvc/codex/codex.exe",
];

/// Finds the native Codex executable. npm launchers (`codex.cmd`) are never executed:
/// they are resolved to the native binary of the same installation instead.
#[derive(Debug, Clone)]
pub struct Discovery {
    /// Installation directories in order of preference. Relative entries are ignored.
    directories: Vec<PathBuf>,
}

impl Discovery {
    pub fn new(directories: impl IntoIterator<Item = PathBuf>) -> Self {
        Self {
            directories: directories
                .into_iter()
                .filter(|directory| directory.is_absolute())
                .collect(),
        }
    }

    pub fn from_environment() -> Self {
        let known = |variable: &str, suffix: &str| {
            std::env::var_os(variable).map(|root| PathBuf::from(root).join(suffix))
        };
        let path = std::env::var_os("PATH").unwrap_or_default();
        let candidates = known("LOCALAPPDATA", "Programs/OpenAI/Codex/bin")
            .into_iter()
            .chain(known("APPDATA", "npm"))
            .chain(std::env::split_paths(&path))
            .chain(
                known("USERPROFILE", "")
                    .into_iter()
                    .flat_map(|home| in_editors(&home)),
            );
        let current = std::env::current_dir().ok();
        Self::new(candidates.filter(|directory| Some(directory) != current.as_ref()))
    }

    pub fn find(&self) -> Option<PathBuf> {
        self.directories
            .iter()
            .find_map(|directory| executable_in(directory))
    }
}

const EDITORS: [&str; 4] = [".vscode", ".vscode-insiders", ".cursor", ".windsurf"];
const EXTENSION: &str = "openai.chatgpt-";

/// The official editor extension brings its own Codex. Newest version first.
fn in_editors(home: &Path) -> Vec<PathBuf> {
    let mut found: Vec<(Vec<u64>, PathBuf)> = EDITORS
        .iter()
        .filter_map(|editor| std::fs::read_dir(home.join(editor).join("extensions")).ok())
        .flat_map(|entries| entries.flatten())
        .filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            let version = name.strip_prefix(EXTENSION)?.split('-').next()?;
            let version = version.split('.').map_while(|part| part.parse().ok());
            Some((version.collect(), entry.path().join("bin/windows-x86_64")))
        })
        .collect();
    found.sort_by(|first, second| second.0.cmp(&first.0));
    found.into_iter().map(|(_, directory)| directory).collect()
}

fn executable_in(directory: &Path) -> Option<PathBuf> {
    let direct = directory.join("codex.exe");
    if direct.is_file() {
        return Some(direct);
    }
    if !directory.join("codex.cmd").is_file() {
        return None;
    }
    let modules = directory.join("node_modules/@openai");
    [
        modules.join("codex/node_modules/@openai/codex-win32-x64"),
        modules.join("codex-win32-x64"),
        modules.join("codex"),
    ]
    .iter()
    .flat_map(|package| PACKAGE_EXECUTABLES.map(|relative| package.join(relative)))
    .find(|candidate| candidate.is_file())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn touch(path: &Path) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, "").unwrap();
    }

    #[test]
    fn resolves_npm_launchers_and_ignores_relative_entries() {
        let unique = uuid::Uuid::new_v4();
        let root = std::env::temp_dir().join(format!("limitloom Çağrı {unique}"));
        let npm = root.join("npm");
        touch(&npm.join("codex.cmd"));
        assert_eq!(Discovery::new([npm.clone()]).find(), None);

        let native = npm
            .join("node_modules/@openai/codex/node_modules/@openai/codex-win32-x64")
            .join(PACKAGE_EXECUTABLES[0]);
        touch(&native);
        let relative = PathBuf::from(".");
        assert_eq!(Discovery::new([relative, npm.clone()]).find(), Some(native));

        let standalone = root.join("bin/codex.exe");
        touch(&standalone);
        let both = Discovery::new([root.join("bin"), npm]);
        assert_eq!(both.find(), Some(standalone));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn the_newest_editor_extension_is_used() {
        let home = std::env::temp_dir().join(format!("limitloom {}", uuid::Uuid::new_v4()));
        let extension = |editor: &str, name: &str| {
            let directory = home.join(editor).join("extensions").join(name);
            let executable = directory.join("bin/windows-x86_64/codex.exe");
            touch(&executable);
            executable
        };
        extension(".vscode", "openai.chatgpt-26.99.1-win32-x64");
        let newest = extension(".cursor", "openai.chatgpt-26.1218.5-win32-x64");
        extension(".vscode", "someone.chatgpt-99.0.0");
        assert_eq!(Discovery::new(in_editors(&home)).find(), Some(newest));
        fs::remove_dir_all(home).unwrap();
    }
}
