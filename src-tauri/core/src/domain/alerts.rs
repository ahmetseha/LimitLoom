use std::collections::HashMap;

use jiff::Timestamp;

use super::quota::{Risk, WindowKey};

/// One confirmed period of one window of one connection generation.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct AlertPeriod {
    pub connection_id: String,
    pub generation: u64,
    pub window: WindowKey,
    /// `None` when the source does not say when the period ends. Such records are
    /// valid for this app session only and are never persisted.
    pub reset_at: Option<Timestamp>,
}

/// Remembers the worst risk that was already announced (or silently accepted) per period.
#[derive(Debug, Default)]
pub struct AlertLedger {
    reached: HashMap<AlertPeriod, Risk>,
}

impl AlertLedger {
    pub fn restore(records: impl IntoIterator<Item = (AlertPeriod, Risk)>) -> Self {
        Self {
            reached: records.into_iter().collect(),
        }
    }

    /// Returns true if this observation is a new, worse level within a known period.
    /// The first observation of a period only sets the baseline.
    pub fn observe(&mut self, period: AlertPeriod, risk: Risk) -> Observed {
        match self.reached.get_mut(&period) {
            None => {
                self.reached.insert(period, risk);
                Observed::Baseline
            }
            Some(reached) if risk > *reached => {
                *reached = risk;
                Observed::Worsened
            }
            Some(_) => Observed::Unchanged,
        }
    }

    /// Changed thresholds redefine the levels. Every period starts silently again.
    pub fn rebaseline(&mut self) {
        self.reached.clear();
    }

    pub fn forget_connection(&mut self, connection_id: &str) {
        self.reached
            .retain(|period, _| period.connection_id != connection_id);
    }

    /// Drops earlier periods of a window whose source reports one continuous sequence.
    pub fn keep_only_current(&mut self, current: &AlertPeriod) {
        self.reached.retain(|period, _| {
            period.connection_id != current.connection_id
                || period.window != current.window
                || period.reset_at == current.reset_at
        });
    }

    pub fn forget_finished(&mut self, now: Timestamp) {
        self.reached
            .retain(|period, _| period.reset_at.is_none_or(|reset| reset > now));
    }

    /// Only announced levels of identifiable periods need to outlive the app session.
    pub fn persistent(&self) -> impl Iterator<Item = (&AlertPeriod, Risk)> {
        self.reached
            .iter()
            .filter(|(period, risk)| period.reset_at.is_some() && **risk > Risk::Normal)
            .map(|(period, risk)| (period, *risk))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Observed {
    Baseline,
    Worsened,
    Unchanged,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{preferences::Thresholds, quota::WindowSlot};

    fn period(reset: Option<i64>) -> AlertPeriod {
        AlertPeriod {
            connection_id: "c".into(),
            generation: 1,
            window: WindowKey {
                bucket_id: "b".into(),
                slot: WindowSlot::Primary,
                duration_seconds: Some(18_000),
            },
            reset_at: reset.map(|seconds| Timestamp::from_second(seconds).unwrap()),
        }
    }

    fn announce(ledger: &mut AlertLedger, reset: i64, remaining: f64) -> bool {
        let risk = Risk::assess(100.0 - remaining, Thresholds::default());
        ledger.observe(period(Some(reset)), risk) == Observed::Worsened
    }

    #[test]
    fn a_jump_announces_only_the_worst_level_once() {
        let mut ledger = AlertLedger::default();
        let results: Vec<_> = [25.0, 4.0, 3.0, 6.0, 4.0, 0.0, 0.0]
            .map(|remaining| announce(&mut ledger, 2_000_000_000, remaining))
            .into();
        assert_eq!(results, [false, true, false, false, false, true, false]);
    }

    #[test]
    fn a_low_first_reading_and_a_new_period_are_silent() {
        let mut ledger = AlertLedger::default();
        assert!(!announce(&mut ledger, 2_000_000_000, 4.0));
        assert!(!announce(&mut ledger, 2_000_018_000, 4.0));
        assert!(announce(&mut ledger, 2_000_018_000, 0.0));
    }

    #[test]
    fn records_survive_a_restart_but_only_for_known_periods() {
        let mut ledger = AlertLedger::default();
        announce(&mut ledger, 2_000_000_000, 25.0);
        announce(&mut ledger, 2_000_000_000, 4.0);
        ledger.observe(period(None), Risk::Normal);
        let saved: Vec<_> = ledger
            .persistent()
            .map(|(period, risk)| (period.clone(), risk))
            .collect();
        assert_eq!(saved.len(), 1);
        let mut restored = AlertLedger::restore(saved);
        assert!(!announce(&mut restored, 2_000_000_000, 3.0));
        assert!(announce(&mut restored, 2_000_000_000, 0.0));
        restored.forget_finished(Timestamp::from_second(2_000_000_000).unwrap());
        assert_eq!(restored.persistent().count(), 0);
    }
}
