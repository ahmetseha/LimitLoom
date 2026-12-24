//! Shared contract between the Claude Code status line helper and the desktop app.
//!
//! The helper keeps only the four documented rate limit fields. Everything else in the
//! status line payload is dropped before it reaches any owned data structure.

mod input;
pub mod integration;
pub mod settings;
mod store;

pub use input::{MAX_INPUT_BYTES, Reading, read_reading};
pub use store::{Bridge, StoreError, StoreOutcome};

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

/// Permanent technical identity. It must equal `identifier` in `tauri.conf.json`.
pub const APP_IDENTIFIER: &str = "studio.seha.limitloom";
pub const SCHEMA_VERSION: u32 = 1;

/// Written by the app only. The helper stays inert unless `enabled` is true.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BridgeConfig {
    pub schema_version: u32,
    pub generation: u64,
    pub enabled: bool,
    pub line: LineTemplates,
}

/// Localized terminal texts with a single `{value}` placeholder.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LineTemplates {
    pub five_hour: String,
    pub seven_day: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BridgeWindow {
    /// `None` when Claude Code sent the window with an unusable percentage.
    pub used_percent: Option<f64>,
    /// Unix seconds, as documented for `resets_at`.
    pub resets_at: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Observation {
    pub schema_version: u32,
    pub generation: u64,
    pub observed_at: Timestamp,
    pub five_hour: Option<BridgeWindow>,
    pub seven_day: Option<BridgeWindow>,
}

/// Renders the standalone status line. Remaining quota is rounded down so that the
/// terminal never promises more than what is left.
pub fn render_line(templates: &LineTemplates, reading: &Reading) -> String {
    [
        (&templates.five_hour, &reading.five_hour),
        (&templates.seven_day, &reading.seven_day),
    ]
    .into_iter()
    .filter_map(|(template, window)| {
        let remaining = 100.0 - window.as_ref()?.used_percent?;
        let value = if remaining > 0.0 && remaining < 1.0 {
            "<1".to_owned()
        } else {
            format!("{}", remaining.floor())
        };
        Some(template.replace("{value}", &value))
    })
    .collect::<Vec<_>>()
    .join(" · ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn line_skips_missing_windows_and_never_rounds_up() {
        let templates = LineTemplates {
            five_hour: "5h {value}% left".into(),
            seven_day: "7d {value}% left".into(),
        };
        let window = |used| {
            Some(BridgeWindow {
                used_percent: Some(used),
                resets_at: None,
            })
        };
        let both = Reading {
            five_hour: window(23.5),
            seven_day: window(99.6),
        };
        assert_eq!(render_line(&templates, &both), "5h 76% left · 7d <1% left");
        let weekly = Reading {
            five_hour: None,
            seven_day: window(100.0),
        };
        assert_eq!(render_line(&templates, &weekly), "7d 0% left");
    }
}
