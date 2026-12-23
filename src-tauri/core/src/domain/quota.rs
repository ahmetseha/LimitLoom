use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::preferences::Thresholds;

/// Unit of the raw reset time. Adapters state it instead of guessing from magnitude.
const EARLIEST_RESET: i64 = 1_577_836_800; // 2020-01-01
const LATEST_RESET: i64 = 4_102_444_800; // 2100-01-01
const LONGEST_WINDOW_SECONDS: i64 = 400 * 24 * 60 * 60;

pub const MAX_BUCKETS: usize = 32;
const MAX_LABEL_CHARS: usize = 80;

/// Technical position reported by a source. It says nothing about the duration.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum WindowSlot {
    Primary,
    Secondary,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Percent {
    /// The source did not send a number.
    Missing,
    /// The source sent something outside 0–100. It is never clamped.
    Invalid,
    Used(f64),
}

impl Percent {
    pub fn from_used(value: Option<f64>) -> Self {
        match value {
            None => Self::Missing,
            Some(used) if (0.0..=100.0).contains(&used) => Self::Used(used),
            Some(_) => Self::Invalid,
        }
    }

    pub fn used(&self) -> Option<f64> {
        match self {
            Self::Used(value) => Some(*value),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct QuotaWindow {
    pub slot: WindowSlot,
    pub duration_seconds: Option<i64>,
    pub percent: Percent,
    pub reset_at: Option<Timestamp>,
    pub observed_at: Timestamp,
}

/// A limit group. `id` is stable for the lifetime of a connection generation.
#[derive(Debug, Clone, PartialEq)]
pub struct Bucket {
    pub id: String,
    pub title: Option<String>,
    pub plan: Option<String>,
    pub windows: Vec<QuotaWindow>,
}

/// Identifies one period of one window. Equal keys mean continuous usage numbers.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct WindowKey {
    pub bucket_id: String,
    pub slot: WindowSlot,
    pub duration_seconds: Option<i64>,
}

impl QuotaWindow {
    pub fn key(&self, bucket_id: &str) -> WindowKey {
        WindowKey {
            bucket_id: bucket_id.to_owned(),
            slot: self.slot,
            duration_seconds: self.duration_seconds,
        }
    }

    pub fn state(&self, now: Timestamp, stale: bool) -> WindowState {
        if self.reset_at.is_some_and(|reset| reset <= now) {
            return WindowState::ResetPending;
        }
        match self.percent {
            Percent::Missing => WindowState::Unknown,
            Percent::Invalid => WindowState::Invalid,
            Percent::Used(_) if stale => WindowState::Stale,
            Percent::Used(_) => WindowState::Observed,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum WindowState {
    Unknown,
    Observed,
    Stale,
    ResetPending,
    Invalid,
}

/// Ordered by severity. Always derived from the unrounded remaining share.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum Risk {
    Normal,
    Low,
    Critical,
    Exhausted,
}

impl Risk {
    pub fn assess(used: f64, thresholds: Thresholds) -> Self {
        let remaining = 100.0 - used;
        if remaining <= 0.0 {
            Self::Exhausted
        } else if remaining <= thresholds.critical {
            Self::Critical
        } else if remaining <= thresholds.low {
            Self::Low
        } else {
            Self::Normal
        }
    }
}

pub fn reset_from_unix_seconds(seconds: Option<i64>) -> Option<Timestamp> {
    seconds
        .filter(|value| (EARLIEST_RESET..=LATEST_RESET).contains(value))
        .and_then(|value| Timestamp::from_second(value).ok())
}

pub fn duration_from_minutes(minutes: Option<i64>) -> Option<i64> {
    minutes
        .filter(|value| *value > 0)
        .and_then(|value| value.checked_mul(60))
        .filter(|seconds| *seconds <= LONGEST_WINDOW_SECONDS)
}

/// Provider text is shown as plain text only, bounded and without control characters.
pub fn safe_label(raw: &str) -> Option<String> {
    let label: String = raw
        .chars()
        .filter(|character| !character.is_control() && !is_bidi_control(*character))
        .take(MAX_LABEL_CHARS)
        .collect();
    let label = label.trim();
    (!label.is_empty()).then(|| label.to_owned())
}

fn is_bidi_control(character: char) -> bool {
    matches!(character, '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn risk_includes_the_threshold_and_ignores_rounding() {
        let thresholds = Thresholds::default();
        let cases = [
            (0.0, Risk::Normal),
            (79.9, Risk::Normal),
            (80.0, Risk::Low),
            (94.96, Risk::Low),
            (95.0, Risk::Critical),
            (99.99, Risk::Critical),
            (100.0, Risk::Exhausted),
        ];
        for (used, expected) in cases {
            assert_eq!(Risk::assess(used, thresholds), expected, "used {used}");
        }
    }

    #[test]
    fn missing_zero_and_invalid_are_different() {
        assert_eq!(Percent::from_used(None), Percent::Missing);
        assert_eq!(Percent::from_used(Some(0.0)), Percent::Used(0.0));
        for value in [-1.0, 100.01, f64::NAN, f64::INFINITY] {
            assert_eq!(Percent::from_used(Some(value)), Percent::Invalid);
        }
    }

    #[test]
    fn reset_times_in_the_wrong_unit_are_dropped() {
        assert!(reset_from_unix_seconds(Some(1_893_464_040)).is_some());
        assert_eq!(reset_from_unix_seconds(Some(1_893_464_040_000)), None);
        assert_eq!(reset_from_unix_seconds(Some(0)), None);
        assert_eq!(duration_from_minutes(Some(-5)), None);
        assert_eq!(duration_from_minutes(Some(i64::MAX)), None);
        assert_eq!(duration_from_minutes(Some(300)), Some(18_000));
    }

    #[test]
    fn passed_reset_wins_over_staleness() {
        let now = Timestamp::from_second(1_893_456_000).unwrap();
        let window = QuotaWindow {
            slot: WindowSlot::Primary,
            duration_seconds: None,
            percent: Percent::Used(10.0),
            reset_at: Some(now),
            observed_at: now,
        };
        assert_eq!(window.state(now, true), WindowState::ResetPending);
    }

    #[test]
    fn labels_lose_control_and_direction_characters() {
        assert_eq!(safe_label("a\u{202e}b\n"), Some("ab".into()));
        assert_eq!(safe_label(" \t "), None);
        assert_eq!(safe_label(&"x".repeat(500)).unwrap().len(), 80);
    }
}
