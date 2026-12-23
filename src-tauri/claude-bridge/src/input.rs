use std::io::Read;

use serde::Deserialize;
use serde_json::Value;

use crate::BridgeWindow;

/// Status line payloads are a few KiB. Anything larger is ignored as a whole.
pub const MAX_INPUT_BYTES: u64 = 256 * 1024;

const EARLIEST_RESET: i64 = 1_577_836_800; // 2020-01-01
const LATEST_RESET: i64 = 4_102_444_800; // 2100-01-01

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Reading {
    pub five_hour: Option<BridgeWindow>,
    pub seven_day: Option<BridgeWindow>,
}

impl Reading {
    pub fn is_empty(&self) -> bool {
        self.five_hour.is_none() && self.seven_day.is_none()
    }
}

#[derive(Deserialize)]
struct Payload {
    rate_limits: Option<RateLimits>,
}

/// `spend_limit` is intentionally absent: a spend budget is not a subscription quota.
#[derive(Deserialize)]
struct RateLimits {
    five_hour: Option<Value>,
    seven_day: Option<Value>,
}

/// Returns `None` for oversized or malformed input, and an empty reading when the
/// session has not reported limits yet.
pub fn read_reading(source: impl Read) -> Option<Reading> {
    let mut bytes = Vec::new();
    source
        .take(MAX_INPUT_BYTES + 1)
        .read_to_end(&mut bytes)
        .ok()?;
    if bytes.len() as u64 > MAX_INPUT_BYTES {
        return None;
    }
    // Windows PowerShell may prepend a byte order mark when it re-pipes the payload.
    let json = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&bytes);
    let payload: Payload = serde_json::from_slice(json).ok()?;
    let Some(limits) = payload.rate_limits else {
        return Some(Reading::default());
    };
    Some(Reading {
        five_hour: limits.five_hour.as_ref().and_then(window),
        seven_day: limits.seven_day.as_ref().and_then(window),
    })
}

fn window(value: &Value) -> Option<BridgeWindow> {
    if value.is_null() {
        return None;
    }
    Some(BridgeWindow {
        used_percent: value
            .get("used_percentage")
            .and_then(Value::as_f64)
            .filter(|percent| (0.0..=100.0).contains(percent)),
        resets_at: value
            .get("resets_at")
            .and_then(Value::as_i64)
            .filter(|seconds| (EARLIEST_RESET..=LATEST_RESET).contains(seconds)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(json: &str) -> Option<Reading> {
        read_reading(json.as_bytes())
    }

    #[test]
    fn keeps_only_the_documented_windows() {
        let reading = read(
            r#"{"rate_limits":{"five_hour":{"used_percentage":88,"resets_at":1893458160},
                "seven_day":{"used_percentage":58,"resets_at":1893888000}},
                "unrelated":"MUST_NOT_SURVIVE"}"#,
        )
        .unwrap();
        assert_eq!(reading.five_hour.as_ref().unwrap().used_percent, Some(88.0));
        assert_eq!(
            reading.seven_day.as_ref().unwrap().resets_at,
            Some(1893888000)
        );
        assert!(!format!("{reading:?}").contains("MUST_NOT_SURVIVE"));
    }

    #[test]
    fn missing_partial_and_spend_only_payloads() {
        assert!(read("{}").unwrap().is_empty());
        assert!(read(r#"{"rate_limits":null}"#).unwrap().is_empty());
        assert!(
            read(r#"{"rate_limits":{"spend_limit":{"used_percentage":62.8}}}"#)
                .unwrap()
                .is_empty()
        );
        let weekly =
            read(r#"{"rate_limits":{"seven_day":{"used_percentage":100,"resets_at":1893888000}}}"#)
                .unwrap();
        assert!(weekly.five_hour.is_none());
        assert_eq!(weekly.seven_day.unwrap().used_percent, Some(100.0));
    }

    #[test]
    fn one_bad_window_does_not_hide_the_other() {
        let reading = read(
            r#"{"rate_limits":{"five_hour":{"used_percentage":140,"resets_at":7},
                "seven_day":{"used_percentage":12.5,"resets_at":1893888000}}}"#,
        )
        .unwrap();
        let broken = reading.five_hour.unwrap();
        assert_eq!((broken.used_percent, broken.resets_at), (None, None));
        assert_eq!(reading.seven_day.unwrap().used_percent, Some(12.5));
    }

    #[test]
    fn rejects_malformed_and_oversized_input_and_accepts_a_bom() {
        assert!(read("{not json").is_none());
        let huge = format!(r#"{{"pad":"{}"}}"#, "x".repeat(MAX_INPUT_BYTES as usize));
        assert!(read(&huge).is_none());
        assert!(read("\u{feff}{}").is_some());
    }
}
