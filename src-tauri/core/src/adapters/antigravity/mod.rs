//! Gemini limits through Google's Antigravity CLI (`agy`). Checked signed out against
//! version 1.6.3. The CLI keeps the credentials and answers `usage --json`.

mod usage;

use std::path::{Path, PathBuf};

use jiff::Timestamp;

use super::cli::{Cli, Interrupted, Reading, Session};
use crate::application::contract::{IssueCode, ProviderDescriptor, SourceKind};
use crate::application::ports::{
    Provider, SignIn, SignInSink, Source, SourceContext, SourceEvent, SourceFailure,
};

pub const ID: &str = "antigravity";

const EXECUTABLE: &str = "agy.exe";
/// The first version with `usage --json`.
const OLDEST_VERSION: [u32; 3] = [1, 5, 22];
const ENVIRONMENT: &[(&str, &str)] = &[("AGY_CLI_DISABLE_AUTO_UPDATE", "true")];

pub struct AntigravityProvider {
    directories: Vec<PathBuf>,
    working_directory: PathBuf,
}

impl AntigravityProvider {
    pub fn for_current_user(app_data: &Path) -> Self {
        let installed =
            std::env::var_os("LOCALAPPDATA").map(|root| PathBuf::from(root).join("agy/bin"));
        let path = std::env::var_os("PATH").unwrap_or_default();
        let current = std::env::current_dir().ok();
        let directories = installed
            .into_iter()
            .chain(std::env::split_paths(&path))
            .filter(|directory| Some(directory) != current.as_ref());
        Self::new(directories, app_data)
    }

    pub fn new(directories: impl IntoIterator<Item = PathBuf>, app_data: &Path) -> Self {
        Self {
            directories: directories
                .into_iter()
                .filter(|directory| directory.is_absolute())
                .collect(),
            working_directory: app_data.join("antigravity-session"),
        }
    }

    fn find(&self) -> Option<PathBuf> {
        self.directories
            .iter()
            .map(|directory| directory.join(EXECUTABLE))
            .find(|file| file.is_file())
    }

    fn cli(&self) -> Result<Cli, SourceFailure> {
        let directory = self.working_directory.clone();
        Cli::new(self.find(), directory, ENVIRONMENT, &[])
    }
}

impl Provider for AntigravityProvider {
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
        let mut version_checked = false;
        self.cli()?
            .into_source("antigravity-client", context.events, move |session| {
                read(session, &mut version_checked)
            })
    }

    fn sign_in(&self, events: SignInSink) -> Result<Box<dyn SignIn>, SourceFailure> {
        self.cli()?
            .into_sign_in("antigravity-login", &["login"], events)
    }
}

fn read(session: &Session, version_checked: &mut bool) -> Reading {
    if !*version_checked {
        let answer = session.ask(&["--version"])?;
        if !answer.status.success() || !is_supported(&answer.output) {
            return Err(Interrupted::fatal(IssueCode::CliIncompatible));
        }
        *version_checked = true;
    }
    let answer = session.ask(&["usage", "--json"])?;
    if answer.status.success() {
        return usage::parse(&answer.output, Timestamp::now())
            .map(SourceEvent::Reading)
            .ok_or(Interrupted::fatal(IssueCode::InvalidResponse));
    }
    // The exit code does not say why. The status command does, without parsing prose.
    let signed_in = session.ask(&["login", "--status"])?.status.success();
    Err(if signed_in {
        Interrupted::unavailable()
    } else {
        Interrupted::fatal(IssueCode::SignInRequired)
    })
}

fn is_supported(output: &[u8]) -> bool {
    let text = String::from_utf8_lossy(output);
    let parts: Option<Vec<u32>> = text
        .trim()
        .split('.')
        .map(|part| part.parse().ok())
        .collect();
    parts.is_some_and(|version| version.len() == 3 && version[..] >= OLDEST_VERSION[..])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_are_compared_as_numbers() {
        for (version, expected) in [
            ("1.5.22\r\n", true),
            ("1.6.3", true),
            ("1.10.0", true),
            ("2.0.0", true),
            ("1.5.9", false),
            ("agy version ?", false),
            ("", false),
        ] {
            assert_eq!(is_supported(version.as_bytes()), expected, "{version}");
        }
    }
}
