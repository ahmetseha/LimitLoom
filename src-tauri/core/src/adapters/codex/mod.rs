//! Codex App Server over stdio. Contract verified against codex-cli 0.180.0.

mod client;
mod discovery;
mod login;
pub mod wire;

use std::path::{Path, PathBuf};

pub use discovery::Discovery;

use crate::application::contract::{ConnectionMethod, IssueCode, ProviderDescriptor, SourceKind};
use crate::application::ports::{
    Provider, SignIn, SignInSink, Source, SourceContext, SourceFailure,
};

pub const ID: &str = "codex";

pub struct CodexProvider {
    discovery: Discovery,
    working_directory: PathBuf,
}

impl CodexProvider {
    pub fn for_current_user(app_data: &Path) -> Self {
        Self::new(Discovery::from_environment(), app_data)
    }

    pub fn new(discovery: Discovery, app_data: &Path) -> Self {
        Self {
            discovery,
            working_directory: app_data.join("codex-session"),
        }
    }

    fn prepare(&self) -> Result<PathBuf, SourceFailure> {
        let executable = self
            .discovery
            .find()
            .ok_or(SourceFailure::fatal(IssueCode::CliNotFound))?;
        // An empty directory of our own: no project configuration is picked up.
        std::fs::create_dir_all(&self.working_directory)
            .map_err(|_| SourceFailure::fatal(IssueCode::CliStartFailed))?;
        Ok(executable)
    }
}

impl Provider for CodexProvider {
    fn descriptor(&self) -> ProviderDescriptor {
        ProviderDescriptor {
            id: ID.into(),
            kind: SourceKind::Pull,
            method: ConnectionMethod::LocalCli,
            can_sign_in: true,
            main_bucket_id: Some("codex".into()),
            slow: false,
        }
    }

    fn is_installed(&self) -> bool {
        self.discovery.find().is_some()
    }

    fn connect(&self, context: SourceContext) -> Result<Box<dyn Source>, SourceFailure> {
        let executable = self.prepare()?;
        let source = client::start(&executable, &self.working_directory, context.events)
            .map_err(|_| SourceFailure::fatal(IssueCode::CliStartFailed))?;
        Ok(Box::new(source))
    }

    fn sign_in(&self, events: SignInSink) -> Result<Box<dyn SignIn>, SourceFailure> {
        let executable = self.prepare()?;
        let sign_in = login::start(&executable, &self.working_directory, events)
            .map_err(|_| SourceFailure::fatal(IssueCode::CliStartFailed))?;
        Ok(Box::new(sign_in))
    }
}
