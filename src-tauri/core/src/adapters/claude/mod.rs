//! Claude subscription limits through the installed Claude Code. It keeps the credentials
//! and answers the usage request of Anthropic's published Agent SDK. That request reads
//! the limits only: no prompt is sent. Checked signed out against 2.1.347 and 2.1.358.

mod cleanup;
mod usage;

use std::path::{Path, PathBuf};

use jiff::Timestamp;

use super::cli::{Cli, Interrupted, Reading, Session};
use super::editors::extension_directories;
use crate::application::contract::{IssueCode, ProviderDescriptor, SourceKind};
use crate::application::ports::{
    Provider, SignIn, SignInSink, Source, SourceContext, SourceEvent, SourceFailure,
};
use usage::Usage;

pub const ID: &str = "claude-code";

/// Hooks, plugins and servers of the user do not start for a reading.
const USAGE: &[&str] = &[
    "-p",
    "--input-format",
    "stream-json",
    "--output-format",
    "stream-json",
    "--verbose",
    "--no-session-persistence",
    "--setting-sources",
    "",
    "--strict-mcp-config",
    "--tools",
    "",
];
const ENVIRONMENT: &[(&str, &str)] = &[("DISABLE_AUTOUPDATER", "1")];
/// With these the tool would leave the subscription and use an API account.
const HIDDEN: &[&str] = &[
    "ANTHROPIC_API_KEY",
    "ANTHROPIC_AUTH_TOKEN",
    "ANTHROPIC_BASE_URL",
];

pub struct ClaudeProvider {
    /// Installation directories in order of preference.
    directories: Vec<PathBuf>,
    app_data: PathBuf,
    /// Claude Code's own configuration.
    configuration: Option<PathBuf>,
}

impl ClaudeProvider {
    pub fn for_current_user(app_data: &Path) -> Self {
        let home = std::env::var_os("USERPROFILE").map(PathBuf::from);
        let npm = std::env::var_os("APPDATA").map(|root| PathBuf::from(root).join("npm"));
        let path = std::env::var_os("PATH").unwrap_or_default();
        let current = std::env::current_dir().ok();
        let extensions = home.iter().flat_map(|home| {
            extension_directories(home, "anthropic.claude-code", "resources/native-binary")
        });
        let directories: Vec<_> = home
            .iter()
            .map(|home| home.join(".local/bin"))
            .chain(npm)
            .chain(std::env::split_paths(&path))
            .chain(extensions)
            .filter(|directory| Some(directory) != current.as_ref())
            .collect();
        let configuration = std::env::var_os("CLAUDE_CONFIG_DIR")
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
            .or_else(|| home.map(|home| home.join(".claude")));
        Self::new(directories, app_data, configuration)
    }

    pub fn new(
        directories: impl IntoIterator<Item = PathBuf>,
        app_data: &Path,
        configuration: Option<PathBuf>,
    ) -> Self {
        let absolute = |directory: &PathBuf| directory.is_absolute();
        Self {
            directories: directories.into_iter().filter(absolute).collect(),
            app_data: app_data.to_owned(),
            configuration: configuration.filter(absolute),
        }
    }

    fn find(&self) -> Option<PathBuf> {
        self.directories.iter().find_map(|directory| {
            [
                "claude.exe",
                // npm launchers are never executed. This is what they start.
                "node_modules/@anthropic-ai/claude-code/bin/claude.exe",
            ]
            .iter()
            .map(|file| directory.join(file))
            .find(|file| file.is_file())
        })
    }

    fn cli(&self) -> Result<Cli, SourceFailure> {
        let directory = self.app_data.join("claude-session");
        Cli::new(self.find(), directory, ENVIRONMENT, HIDDEN)
    }
}

impl Provider for ClaudeProvider {
    fn descriptor(&self) -> ProviderDescriptor {
        ProviderDescriptor {
            id: ID.into(),
            kind: SourceKind::Pull,
            can_sign_in: true,
            main_bucket_id: Some(usage::MAIN_BUCKET.into()),
            slow: true,
        }
    }

    fn is_installed(&self) -> bool {
        self.find().is_some()
    }

    fn connect(&self, context: SourceContext) -> Result<Box<dyn Source>, SourceFailure> {
        cleanup::remove_status_line(&self.app_data, self.configuration.as_deref());
        self.cli()?
            .into_source("claude-client", context.events, read)
    }

    fn sign_in(&self, events: SignInSink) -> Result<Box<dyn SignIn>, SourceFailure> {
        let arguments = &["auth", "login", "--claudeai"];
        self.cli()?.into_sign_in("claude-login", arguments, events)
    }
}

fn read(session: &Session) -> Reading {
    let answer = session.ask_with_input(USAGE, usage::REQUEST)?;
    match usage::parse(&answer.output, Timestamp::now()) {
        Some(Usage::Limits(buckets)) => Ok(SourceEvent::Reading(buckets)),
        Some(Usage::Unavailable) => Err(Interrupted::unavailable()),
        Some(Usage::Unsupported) => Err(Interrupted::fatal(IssueCode::CliIncompatible)),
        Some(Usage::NoSubscription) => {
            let signed_in = session.ask(&["auth", "status"])?.status.success();
            Err(Interrupted::fatal(if signed_in {
                IssueCode::UnsupportedAccount
            } else {
                IssueCode::SignInRequired
            }))
        }
        // Versions without the request format end with an error instead of an answer.
        None if !answer.status.success() => Err(Interrupted::fatal(IssueCode::CliIncompatible)),
        None => Err(Interrupted::fatal(IssueCode::InvalidResponse)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn finds_the_program_behind_the_npm_launcher() {
        let root = std::env::temp_dir().join(format!("limitloom {}", uuid::Uuid::new_v4()));
        let npm = root.join("npm");
        let native = npm.join("node_modules/@anthropic-ai/claude-code/bin/claude.exe");
        fs::create_dir_all(native.parent().unwrap()).unwrap();
        fs::write(npm.join("claude.cmd"), "").unwrap();
        let provider = ClaudeProvider::new([PathBuf::from("."), npm], &root, None);
        assert!(!provider.is_installed());
        fs::write(&native, "").unwrap();
        assert_eq!(provider.find(), Some(native));
        fs::remove_dir_all(root).unwrap();
    }
}
