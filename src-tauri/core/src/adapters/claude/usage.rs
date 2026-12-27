//! The usage request of the Agent SDK (`SDKControlGetUsageResponse`). It is marked as
//! experimental there, so every field is optional here.

use jiff::Timestamp;
use serde::Deserialize;

use crate::domain::quota::{
    Bucket, Percent, QuotaWindow, WindowSlot, reset_from_unix_seconds, safe_label,
};

pub const MAIN_BUCKET: &str = "subscription";
pub const REQUEST: &str = concat!(
    r#"{"type":"control_request","request_id":"usage","request":{"subtype":"get_usage","skip_behaviors":true}}"#,
    "\n"
);

const FIVE_HOURS: i64 = 5 * 60 * 60;
const SEVEN_DAYS: i64 = 7 * 24 * 60 * 60;

#[derive(Debug, PartialEq)]
pub enum Usage {
    Limits(Vec<Bucket>),
    /// There is a subscription, but its limits could not be asked for right now.
    Unavailable,
    /// Signed out, or signed in with something that has no subscription limits.
    NoSubscription,
    /// This version does not know the request.
    Unsupported,
}

#[derive(Deserialize)]
struct Line {
    response: Response,
}

#[derive(Deserialize)]
struct Response {
    subtype: String,
    request_id: String,
    response: Option<Report>,
}

#[derive(Deserialize)]
struct Report {
    subscription_type: Option<String>,
    #[serde(default)]
    rate_limits_available: bool,
    rate_limits: Option<Limits>,
}

#[derive(Deserialize)]
struct Limits {
    five_hour: Option<Window>,
    seven_day: Option<Window>,
    #[serde(default)]
    model_scoped: Option<Vec<ModelWindow>>,
}

#[derive(Deserialize)]
struct Window {
    utilization: Option<f64>,
    resets_at: Option<String>,
}

#[derive(Deserialize)]
struct ModelWindow {
    display_name: String,
    #[serde(flatten)]
    window: Window,
}

/// Other lines of the stream do not have this shape and are skipped.
pub fn parse(output: &[u8], observed_at: Timestamp) -> Option<Usage> {
    let response = output
        .split(|byte| *byte == b'\n')
        .filter_map(|line| serde_json::from_slice::<Line>(line).ok())
        .map(|line| line.response)
        .find(|response| response.request_id == "usage")?;
    if response.subtype != "success" {
        return Some(Usage::Unsupported);
    }
    let report = response.response?;
    let Some(limits) = report.rate_limits else {
        return Some(if report.rate_limits_available {
            Usage::Unavailable
        } else {
            Usage::NoSubscription
        });
    };
    let plan = report.subscription_type.as_deref().and_then(plan_name);
    let windows: Vec<_> = [
        (WindowSlot::Primary, FIVE_HOURS, limits.five_hour),
        (WindowSlot::Secondary, SEVEN_DAYS, limits.seven_day),
    ]
    .into_iter()
    .filter_map(|(slot, duration, window)| Some(to_window(slot, duration, window?, observed_at)))
    .collect();
    let main = (!windows.is_empty()).then(|| Bucket {
        id: MAIN_BUCKET.into(),
        title: None,
        plan: plan.clone(),
        windows,
    });
    let mut buckets: Vec<Bucket> = main.into_iter().collect();
    for model in limits.model_scoped.into_iter().flatten() {
        let Some(title) = safe_label(&model.display_name) else {
            continue;
        };
        let id = format!("model-{}", title.to_lowercase());
        if buckets.iter().any(|bucket| bucket.id == id) {
            continue;
        }
        buckets.push(Bucket {
            id,
            title: Some(title),
            plan: plan.clone(),
            windows: vec![to_window(
                WindowSlot::Secondary,
                SEVEN_DAYS,
                model.window,
                observed_at,
            )],
        });
    }
    Some(Usage::Limits(buckets))
}

fn to_window(
    slot: WindowSlot,
    duration_seconds: i64,
    window: Window,
    observed_at: Timestamp,
) -> QuotaWindow {
    let reset = window.resets_at.and_then(|time| time.parse().ok());
    QuotaWindow {
        slot,
        duration_seconds: Some(duration_seconds),
        percent: Percent::from_used(window.utilization),
        reset_at: reset_from_unix_seconds(reset.map(|time: Timestamp| time.as_second())),
        observed_at,
    }
}

/// `max` becomes `Max`.
fn plan_name(subscription: &str) -> Option<String> {
    let label = safe_label(subscription)?;
    let mut letters = label.chars();
    let first = letters.next()?;
    Some(first.to_uppercase().chain(letters).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn now() -> Timestamp {
        "2026-12-27T12:00:00Z".parse().unwrap()
    }

    fn answer(report: &str) -> Option<Usage> {
        let line = format!(
            r#"{{"type":"control_response","response":{{"subtype":"success","request_id":"usage","response":{report}}}}}"#
        );
        parse(
            format!("{{\"type\":\"system\"}}\n{line}\n").as_bytes(),
            now(),
        )
    }

    #[test]
    fn limits_and_model_limits_become_groups() {
        let usage = answer(
            r#"{"subscription_type":"max","rate_limits_available":true,"rate_limits":{
                "five_hour":{"utilization":23,"resets_at":"2026-12-27T15:00:00.5+00:00"},
                "seven_day":{"utilization":41.5,"resets_at":null},
                "seven_day_opus":null,
                "model_scoped":[{"display_name":"Fable","utilization":7,"resets_at":"2026-12-30T00:00:00Z"}]}}"#
                .replace('\n', " ")
                .as_str(),
        );
        let Some(Usage::Limits(buckets)) = usage else {
            panic!("limits expected")
        };
        assert_eq!(buckets.len(), 2);
        assert_eq!(buckets[0].plan.as_deref(), Some("Max"));
        let [first, second] = &buckets[0].windows[..] else {
            panic!("two windows expected")
        };
        assert_eq!(first.percent.used(), Some(23.0));
        assert_eq!(first.reset_at.unwrap().duration_since(now()).as_hours(), 3);
        assert_eq!((second.percent.used(), second.reset_at), (Some(41.5), None));
        assert_eq!(buckets[1].title.as_deref(), Some("Fable"));
        assert_eq!(buckets[1].windows[0].percent.used(), Some(7.0));
    }

    #[test]
    fn missing_limits_say_why() {
        let report = |available: bool| {
            answer(&format!(
                r#"{{"subscription_type":null,"rate_limits_available":{available},"rate_limits":null}}"#
            ))
        };
        assert_eq!(report(true), Some(Usage::Unavailable));
        assert_eq!(report(false), Some(Usage::NoSubscription));
        // The form in which version 2.1.347 refuses a request it does not know.
        let refused = br#"{"type":"control_response","response":{"subtype":"error","request_id":"usage","error":"Unsupported control request subtype: get_usage","error_code":"unsupported_request"}}"#;
        assert_eq!(parse(refused, now()), Some(Usage::Unsupported));
        assert_eq!(parse(b"plain text", now()), None);
    }
}
