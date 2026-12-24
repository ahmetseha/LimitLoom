//! The answer of `agy usage --json`.

use jiff::Timestamp;
use serde::Deserialize;

use crate::domain::quota::{
    Bucket, Percent, QuotaWindow, WindowSlot, reset_from_unix_seconds, safe_label,
};

pub const MAIN_BUCKET: &str = "gemini";

const HOUR: i64 = 60 * 60;

#[derive(Deserialize)]
struct Answer {
    status: String,
    command: Usage,
}

#[derive(Deserialize)]
struct Usage {
    data: Data,
}

#[derive(Deserialize)]
struct Data {
    groups: Vec<Group>,
}

#[derive(Deserialize)]
struct Group {
    name: Option<String>,
    #[serde(default)]
    buckets: Vec<Limit>,
}

#[derive(Deserialize)]
struct Limit {
    id: String,
    window: Option<String>,
    remaining_fraction: Option<f64>,
    reset_time: Option<String>,
    #[serde(default)]
    disabled: bool,
}

pub fn parse(output: &[u8], observed_at: Timestamp) -> Option<Vec<Bucket>> {
    let answer: Answer = serde_json::from_slice(output).ok()?;
    if answer.status != "SUCCESS" {
        return None;
    }
    let mut buckets: Vec<Bucket> = Vec::new();
    for group in answer.command.data.groups {
        let title = group.name.as_deref().and_then(safe_label);
        for limit in group.buckets.into_iter().filter(|limit| !limit.disabled) {
            let (slot, duration_seconds) = match limit.window.as_deref() {
                Some("5h") => (WindowSlot::Primary, Some(5 * HOUR)),
                Some("weekly") => (WindowSlot::Secondary, Some(7 * 24 * HOUR)),
                _ => (WindowSlot::Primary, None),
            };
            let id = group_id(&limit.id);
            let window = QuotaWindow {
                slot,
                duration_seconds,
                percent: Percent::from_used(limit.remaining_fraction.map(used_percent)),
                reset_at: limit.reset_time.as_deref().and_then(reset),
                observed_at,
            };
            match buckets.iter_mut().find(|bucket| bucket.id == id) {
                Some(bucket) if bucket.windows.iter().all(|known| known.slot != slot) => {
                    bucket.windows.push(window);
                }
                // The same limit twice. The first one counts.
                Some(_) => {}
                None => buckets.push(Bucket {
                    title: title.clone().filter(|_| id != MAIN_BUCKET),
                    id: id.to_owned(),
                    plan: None,
                    windows: vec![window],
                }),
            }
        }
    }
    for bucket in &mut buckets {
        bucket.windows.sort_by_key(|window| window.slot);
    }
    Some(buckets)
}

/// `gemini-5h` and `gemini-weekly` are two windows of the same group.
fn group_id(limit: &str) -> &str {
    ["-5h", "-weekly"]
        .iter()
        .find_map(|suffix| limit.strip_suffix(suffix))
        .unwrap_or(limit)
}

/// Fractions have no exact binary form. Six digits hide that without hiding usage.
fn used_percent(remaining: f64) -> f64 {
    ((1.0 - remaining) * 100.0 * 1e6).round() / 1e6
}

/// An unused limit reports the epoch, which the domain check turns into "unknown".
fn reset(time: &str) -> Option<Timestamp> {
    let time: Timestamp = time.parse().ok()?;
    reset_from_unix_seconds(Some(time.as_second()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    fn answer(groups: Value) -> Vec<u8> {
        let command = json!({ "name": "usage", "data": { "groups": groups } });
        json!({ "status": "SUCCESS", "command": command })
            .to_string()
            .into_bytes()
    }

    fn read(groups: Value) -> Vec<Bucket> {
        let now = Timestamp::from_second(1_893_456_000).unwrap();
        parse(&answer(groups), now).unwrap()
    }

    #[test]
    fn windows_of_one_group_belong_together() {
        let buckets = read(json!([
            { "name": "Gemini Models", "buckets": [
                { "id": "gemini-weekly", "window": "weekly", "remaining_fraction": 0.7, "reset_time": "2030-01-04T00:00:00Z" },
                { "id": "gemini-5h", "window": "5h", "remaining_fraction": 0.25, "reset_time": "2030-01-01T02:00:00Z" },
                { "id": "gemini-5h", "window": "5h", "remaining_fraction": 0.9 }
            ]},
            { "name": "Claude and GPT models", "buckets": [
                { "id": "3p-5h", "window": "5h", "remaining_fraction": 1, "reset_time": "1970-01-01T00:00:00Z" },
                { "id": "3p-weekly", "window": "weekly", "disabled": true }
            ]}
        ]));
        let ids: Vec<_> = buckets.iter().map(|bucket| bucket.id.as_str()).collect();
        assert_eq!(ids, ["gemini", "3p"]);
        let used: Vec<_> = buckets[0]
            .windows
            .iter()
            .map(|w| (w.duration_seconds, w.percent.used()))
            .collect();
        assert_eq!(
            used,
            [(Some(18_000), Some(75.0)), (Some(604_800), Some(30.0)),]
        );
        assert_eq!(buckets[0].title, None);
        assert_eq!(buckets[1].title.as_deref(), Some("Claude and GPT models"));
        assert_eq!(buckets[1].windows.len(), 1);
        assert_eq!(buckets[1].windows[0].reset_at, None);
    }

    #[test]
    fn unknown_answers_are_not_guessed() {
        let now = Timestamp::UNIX_EPOCH;
        assert!(parse(b"", now).is_none());
        assert!(
            parse(
                br#"{"status":"ERROR","command":{"data":{"groups":[]}}}"#,
                now
            )
            .is_none()
        );
        let buckets = read(json!([{ "name": null, "buckets": [
            { "id": "future", "window": "monthly", "remaining_fraction": 7 }
        ]}]));
        assert_eq!(buckets[0].windows[0].duration_seconds, None);
        assert_eq!(buckets[0].windows[0].percent, Percent::Invalid);
    }
}
