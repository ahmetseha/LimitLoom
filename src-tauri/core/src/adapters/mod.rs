//! Implementations of the application ports.

pub mod antigravity;
pub mod claude;
mod cli;
pub mod clock;
pub mod codex;
mod editors;
mod process;
pub mod storage;

use std::path::Path;
use std::sync::Arc;

use crate::application::ports::Provider;

/// The only place that lists providers.
pub fn providers(app_data: &Path) -> Vec<Arc<dyn Provider>> {
    vec![
        Arc::new(codex::CodexProvider::for_current_user(app_data)),
        Arc::new(claude::ClaudeProvider::for_current_user(app_data)),
        Arc::new(antigravity::AntigravityProvider::for_current_user(app_data)),
    ]
}
