use std::time::Duration;

use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::quota::{QuotaWindow, WindowKey, WindowState};

/// Why two readings of a window cannot be subtracted from each other.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum Incomparable {
    /// No reading newer than the start has arrived yet.
    NoNewReading,
    PeriodChanged,
    ConnectionChanged,
    WentBackwards,
    Stale,
    Missing,
}

impl Incomparable {
    /// Continuity that was lost once cannot be recovered within the same measurement.
    fn is_final(self) -> bool {
        matches!(
            self,
            Self::PeriodChanged | Self::ConnectionChanged | Self::WentBackwards
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Reading {
    pub used: f64,
    pub observed_at: Timestamp,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    pub provider_id: String,
    pub generation: u64,
    pub window: WindowKey,
    pub bucket_title: Option<String>,
    pub reset_at: Timestamp,
    pub start: Reading,
    pub end: Option<Reading>,
    pub problem: Option<Incomparable>,
}

impl Row {
    /// Captures a baseline. Windows without a fixed end have no period identity and
    /// therefore never take part.
    pub fn capture(
        provider_id: &str,
        generation: u64,
        bucket_id: &str,
        bucket_title: Option<&str>,
        window: &QuotaWindow,
        state: WindowState,
    ) -> Option<Self> {
        if state != WindowState::Observed {
            return None;
        }
        Some(Self {
            provider_id: provider_id.to_owned(),
            generation,
            window: window.key(bucket_id),
            bucket_title: bucket_title.map(ToOwned::to_owned),
            reset_at: window.reset_at?,
            start: Reading {
                used: window.percent.used()?,
                observed_at: window.observed_at,
            },
            end: None,
            problem: Some(Incomparable::NoNewReading),
        })
    }

    pub fn delta(&self) -> Option<f64> {
        match self.problem {
            None => self.end.map(|end| end.used - self.start.used),
            Some(_) => None,
        }
    }

    pub fn invalidate(&mut self, reason: Incomparable) {
        if !self.problem.is_some_and(Incomparable::is_final) {
            self.problem = Some(reason);
        }
    }

    /// Compares with the current window, or with its absence.
    pub fn update(&mut self, current: Option<(&QuotaWindow, WindowState)>, now: Timestamp) {
        if self.reset_at <= now {
            return self.invalidate(Incomparable::PeriodChanged);
        }
        let Some((window, state)) = current else {
            return self.invalidate(Incomparable::Missing);
        };
        if window.reset_at != Some(self.reset_at) {
            return self.invalidate(Incomparable::PeriodChanged);
        }
        let Some(used) = window.percent.used() else {
            return self.invalidate(Incomparable::Missing);
        };
        let previous = self.end.unwrap_or(self.start);
        if used < previous.used {
            return self.invalidate(Incomparable::WentBackwards);
        }
        if window.observed_at > previous.observed_at {
            self.end = Some(Reading {
                used,
                observed_at: window.observed_at,
            });
        }
        if state == WindowState::Stale {
            return self.invalidate(Incomparable::Stale);
        }
        if self.problem.is_some_and(Incomparable::is_final) {
            return;
        }
        self.problem = self.end.is_none().then_some(Incomparable::NoNewReading);
    }
}

/// Kept in memory only. Elapsed time comes from the monotonic clock.
#[derive(Debug, Clone, PartialEq)]
pub struct Measurement {
    pub started_at: Timestamp,
    pub started_mono: Duration,
    pub finished_after: Option<Duration>,
    pub rows: Vec<Row>,
}

impl Measurement {
    pub fn is_running(&self) -> bool {
        self.finished_after.is_none()
    }

    pub fn elapsed(&self, mono: Duration) -> Duration {
        self.finished_after
            .unwrap_or_else(|| mono.saturating_sub(self.started_mono))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::quota::{Percent, WindowSlot};

    const T0: i64 = 1_893_456_000;

    fn at(seconds: i64) -> Timestamp {
        Timestamp::from_second(T0 + seconds).unwrap()
    }

    fn window(used: f64, observed: i64, reset: i64) -> QuotaWindow {
        QuotaWindow {
            slot: WindowSlot::Primary,
            duration_seconds: Some(18_000),
            percent: Percent::Used(used),
            reset_at: Some(at(reset)),
            observed_at: at(observed),
        }
    }

    fn row(used: f64) -> Row {
        let state = WindowState::Observed;
        Row::capture("p", 1, "b", None, &window(used, 0, 8_040), state).unwrap()
    }

    fn update(row: &mut Row, window: QuotaWindow, now: i64) {
        let state = window.state(at(now), false);
        row.update(Some((&window, state)), at(now));
    }

    #[test]
    fn difference_is_in_percentage_points() {
        let mut row = row(24.0);
        assert_eq!(
            (row.delta(), row.problem),
            (None, Some(Incomparable::NoNewReading))
        );
        update(&mut row, window(31.0, 60, 8_040), 60);
        assert_eq!(row.delta(), Some(7.0));
        update(&mut row, window(2.0, 8_100, 26_040), 8_100);
        assert_eq!(
            (row.delta(), row.problem),
            (None, Some(Incomparable::PeriodChanged))
        );
        // A later matching number cannot repair the lost continuity.
        update(&mut row, window(40.0, 8_160, 8_040), 100);
        assert_eq!(row.delta(), None);
    }

    #[test]
    fn zero_needs_a_newer_reading() {
        let mut row = row(24.0);
        update(&mut row, window(24.0, 0, 8_040), 60);
        assert_eq!(row.delta(), None);
        update(&mut row, window(24.0, 61, 8_040), 61);
        assert_eq!(row.delta(), Some(0.0));
    }

    #[test]
    fn stale_is_temporary_but_going_backwards_is_not() {
        let mut row = row(24.0);
        let current = window(30.0, 60, 8_040);
        row.update(Some((&current, WindowState::Stale)), at(900));
        assert_eq!(row.problem, Some(Incomparable::Stale));
        update(&mut row, window(31.0, 960, 8_040), 960);
        assert_eq!(row.delta(), Some(7.0));
        update(&mut row, window(20.0, 1_000, 8_040), 1_000);
        assert_eq!(row.problem, Some(Incomparable::WentBackwards));
        update(&mut row, window(32.0, 1_060, 8_040), 1_060);
        assert_eq!(row.delta(), None);
    }

    #[test]
    fn windows_without_a_fixed_period_are_not_captured() {
        let mut sliding = window(5.0, 0, 8_040);
        sliding.reset_at = None;
        assert!(Row::capture("p", 1, "b", None, &sliding, WindowState::Observed).is_none());
    }
}
