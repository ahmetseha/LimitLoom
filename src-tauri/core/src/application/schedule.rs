//! Product defaults for refreshing. None of these are guarantees of a provider.

use std::time::Duration;

pub const VISIBLE_INTERVAL: Duration = Duration::from_secs(60);
pub const HIDDEN_INTERVAL: Duration = Duration::from_secs(5 * 60);
/// For sources that start a program for every reading.
pub const SLOW_INTERVAL: Duration = Duration::from_secs(5 * 60);
pub const SLOW_READ_TIMEOUT: Duration = Duration::from_secs(40);
/// Minimum distance between two attempts of the same source.
pub const COOLDOWN: Duration = Duration::from_secs(15);
pub const READ_TIMEOUT: Duration = Duration::from_secs(15);
pub const STALE_AFTER: Duration = Duration::from_secs(10 * 60);
/// Wait briefly after a reset so that the provider has finished it as well.
pub const RESET_GRACE: Duration = Duration::from_secs(3);
/// Transitions within this time become one notification.
pub const ALERT_GROUPING: Duration = Duration::from_secs(2);

const BACKOFF_SECONDS: [u64; 5] = [30, 60, 120, 300, 900];
const JITTER_SHARE: f64 = 0.1;

/// `jitter` is a random number in `0.0..1.0`.
pub fn backoff(failures: u32, jitter: f64) -> Duration {
    let step = (failures.max(1) as usize - 1).min(BACKOFF_SECONDS.len() - 1);
    let base = Duration::from_secs(BACKOFF_SECONDS[step]);
    base + base.mul_f64(JITTER_SHARE * jitter)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backoff_grows_to_a_ceiling() {
        let seconds: Vec<_> = (1..=7).map(|n| backoff(n, 0.0).as_secs()).collect();
        assert_eq!(seconds, [30, 60, 120, 300, 900, 900, 900]);
        assert!(backoff(1, 0.99) < Duration::from_secs(34));
    }
}
