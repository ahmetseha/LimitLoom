//! Implementations of the application ports.

pub mod antigravity;
pub mod claude;
pub mod clock;
pub mod codex;
mod process;
pub mod storage;

use std::path::Path;
use std::sync::Arc;

use crate::application::ports::Provider;

/// The only place that lists providers.
pub fn providers(
    app_data: &Path,
    claude_helper: std::path::PathBuf,
    claude_lines: claude::LineCatalog,
) -> Vec<Arc<dyn Provider>> {
    vec![
        Arc::new(codex::CodexProvider::for_current_user(app_data)),
        Arc::new(claude::ClaudeProvider::new(
            app_data,
            claude_helper,
            claude_lines,
            claude::Settings::for_current_user(),
        )),
        Arc::new(antigravity::AntigravityProvider::for_current_user(app_data)),
    ]
}
