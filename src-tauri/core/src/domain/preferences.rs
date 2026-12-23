use jiff::civil::Time;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum ThemePreference {
    #[default]
    System,
    Black,
    Light,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum LanguagePreference {
    #[default]
    System,
    Tr,
    En,
    De,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum ValueMode {
    #[default]
    Remaining,
    Used,
}

/// Remaining percentages. `0 < critical < low < 100`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Thresholds {
    pub low: f64,
    pub critical: f64,
}

impl Default for Thresholds {
    fn default() -> Self {
        Self {
            low: 20.0,
            critical: 5.0,
        }
    }
}

/// Minutes since local midnight. The range may cross midnight.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct QuietHours {
    pub enabled: bool,
    pub start_minute: u16,
    pub end_minute: u16,
}

impl Default for QuietHours {
    fn default() -> Self {
        Self {
            enabled: false,
            start_minute: 22 * 60,
            end_minute: 8 * 60,
        }
    }
}

impl QuietHours {
    /// Uses the wall clock, so daylight saving changes need no special handling.
    pub fn contains(&self, local: Time) -> bool {
        let minute = local.hour() as u16 * 60 + local.minute() as u16;
        self.enabled
            && if self.start_minute <= self.end_minute {
                (self.start_minute..self.end_minute).contains(&minute)
            } else {
                minute >= self.start_minute || minute < self.end_minute
            }
    }
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
pub struct Preferences {
    pub theme: ThemePreference,
    pub language: LanguagePreference,
    pub value_mode: ValueMode,
    pub alerts_enabled: bool,
    pub thresholds: Thresholds,
    pub quiet_hours: QuietHours,
    /// Provider ids in display order. Unlisted providers follow in registry order.
    pub provider_order: Vec<String>,
    pub onboarding_completed: bool,
}

impl Preferences {
    pub fn is_valid(&self) -> bool {
        let Thresholds { low, critical } = self.thresholds;
        let minutes = [self.quiet_hours.start_minute, self.quiet_hours.end_minute];
        // NaN fails every comparison and is rejected as well.
        0.0 < critical
            && critical < low
            && low < 100.0
            && minutes.iter().all(|minute| *minute < 24 * 60)
            && self.provider_order.len() <= 64
            && self.provider_order.iter().all(|id| id.len() <= 64)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::{Timestamp, tz::TimeZone};

    #[test]
    fn threshold_order_is_enforced() {
        let with = |low, critical| {
            Preferences {
                thresholds: Thresholds { low, critical },
                ..Preferences::default()
            }
            .is_valid()
        };
        assert!(with(20.0, 5.0));
        assert!(!with(5.0, 5.0));
        assert!(!with(100.0, 5.0));
        assert!(!with(20.0, 0.0));
        assert!(!with(f64::NAN, 5.0));
    }

    #[test]
    fn quiet_hours_cross_midnight_and_daylight_saving() {
        let quiet = QuietHours {
            enabled: true,
            start_minute: 22 * 60,
            end_minute: 3 * 60 + 30,
        };
        let berlin = TimeZone::get("Europe/Berlin").unwrap();
        let at = |utc: &str| {
            let instant: Timestamp = utc.parse().unwrap();
            quiet.contains(berlin.to_datetime(instant).time())
        };
        // 2030-03-31 01:00Z jumps from 02:00 to 03:00 local time.
        assert!(at("2030-03-31T00:59:00Z")); // 01:59
        assert!(at("2030-03-31T01:29:00Z")); // 03:29
        assert!(!at("2030-03-31T01:30:00Z")); // 03:30
        assert!(at("2030-03-31T20:00:00Z")); // 22:00
        assert!(!at("2030-03-31T19:59:00Z")); // 21:59
        let off = QuietHours {
            enabled: false,
            ..quiet
        };
        assert!(!off.contains(Time::midnight()));
    }
}
