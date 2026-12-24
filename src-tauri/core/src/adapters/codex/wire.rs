//! The subset of the App Server protocol that Limitloom reads and sends.

use std::collections::BTreeMap;

use jiff::Timestamp;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::domain::quota::{
    Bucket, Percent, QuotaWindow, WindowSlot, duration_from_minutes, reset_from_unix_seconds,
    safe_label,
};

/// Every method this client may ever send. Only the login methods change anything, and
/// they are sent after the user pressed the sign-in button.
pub mod method {
    pub const INITIALIZE: &str = "initialize";
    pub const INITIALIZED: &str = "initialized";
    pub const ACCOUNT_READ: &str = "account/read";
    pub const RATE_LIMITS_READ: &str = "account/rateLimits/read";
    pub const LOGIN_START: &str = "account/login/start";
    pub const LOGIN_CANCEL: &str = "account/login/cancel";
}

pub mod notification {
    pub const RATE_LIMITS_UPDATED: &str = "account/rateLimits/updated";
    pub const ACCOUNT_UPDATED: &str = "account/updated";
    pub const LOGIN_COMPLETED: &str = "account/login/completed";
}

const FALLBACK_BUCKET: &str = "codex";
const METHOD_NOT_FOUND: i64 = -32601;

#[derive(Debug, Deserialize)]
pub struct Incoming {
    pub id: Option<Value>,
    pub method: Option<String>,
    #[serde(default)]
    pub params: Value,
    pub result: Option<Value>,
    pub error: Option<RemoteError>,
}

/// The message text is dropped on purpose. It may contain account details.
#[derive(Debug, Deserialize)]
pub struct RemoteError {
    pub code: i64,
}

impl RemoteError {
    pub fn is_unknown_method(&self) -> bool {
        self.code == METHOD_NOT_FOUND
    }
}

pub fn request(id: u64, method: &str, params: Value) -> Value {
    json!({ "id": id, "method": method, "params": params })
}

pub fn initialize(id: u64) -> Value {
    let client = json!({
        "name": "limitloom",
        "title": "Limitloom",
        "version": env!("CARGO_PKG_VERSION"),
    });
    request(id, method::INITIALIZE, json!({ "clientInfo": client }))
}

/// Answer to anything the server asks the client to do.
pub fn refusal(id: &Value) -> Value {
    json!({ "id": id, "error": { "code": METHOD_NOT_FOUND, "message": "Not supported" } })
}

#[derive(Debug, PartialEq, Eq)]
pub enum AccountKind {
    SignedOut,
    Subscription,
    /// API keys and cloud providers have no subscription windows.
    Other,
}

pub fn account_kind(result: &Value) -> Option<AccountKind> {
    match result.get("account")? {
        Value::Null => Some(AccountKind::SignedOut),
        account => Some(match account.get("type")?.as_str()? {
            "chatgpt" => AccountKind::Subscription,
            _ => AccountKind::Other,
        }),
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Login {
    pub login_id: String,
    pub auth_url: String,
}

impl Login {
    /// Only the sign-in page of OpenAI is ever opened.
    pub fn parse(result: Value) -> Option<Self> {
        const PAGE: &str = "https://auth.openai.com/";
        let login: Self = serde_json::from_value(result).ok()?;
        let safe = login.auth_url.starts_with(PAGE)
            && login.auth_url.chars().all(|c| c.is_ascii_graphic());
        safe.then_some(login)
    }
}

/// `None` if the notification belongs to another attempt.
pub fn login_result(params: &Value, login_id: &str) -> Option<bool> {
    if params.get("loginId")?.as_str() != Some(login_id) {
        return None;
    }
    params.get("success")?.as_bool()
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RateLimits {
    /// Compared in memory only, to notice a changed account.
    pub account_id: Option<String>,
    rate_limits: Option<Snapshot>,
    rate_limits_by_limit_id: Option<BTreeMap<String, Snapshot>>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Snapshot {
    limit_id: Option<String>,
    limit_name: Option<String>,
    plan_type: Option<String>,
    primary: Option<Window>,
    secondary: Option<Window>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Window {
    used_percent: Option<f64>,
    window_duration_mins: Option<i64>,
    resets_at: Option<i64>,
}

impl RateLimits {
    pub fn parse(value: Value) -> Option<Self> {
        let parsed: Self = serde_json::from_value(value).ok()?;
        (parsed.rate_limits.is_some() || parsed.rate_limits_by_limit_id.is_some()).then_some(parsed)
    }

    /// The map is authoritative whenever it is present, even if it is empty. The single
    /// view mirrors one of its entries and would count the same quota twice.
    pub fn into_buckets(self, observed_at: Timestamp) -> Vec<Bucket> {
        match self.rate_limits_by_limit_id {
            Some(groups) => groups
                .into_iter()
                .map(|(id, snapshot)| snapshot.into_bucket(id, observed_at))
                .collect(),
            None => self
                .rate_limits
                .map(|snapshot| {
                    let id = snapshot.limit_id.clone();
                    snapshot.into_bucket(id.unwrap_or(FALLBACK_BUCKET.into()), observed_at)
                })
                .into_iter()
                .collect(),
        }
    }
}

/// A sparse update. `None` if it does not name its group.
pub fn parse_update(params: &Value, observed_at: Timestamp) -> Option<Bucket> {
    let snapshot: Snapshot = serde_json::from_value(params.get("rateLimits")?.clone()).ok()?;
    let id = snapshot.limit_id.clone()?;
    Some(snapshot.into_bucket(id, observed_at))
}

/// The same owner finished initial discovery. This is not an account change.
pub fn is_same_owner_update(params: &Value) -> bool {
    params.get("reason").is_some_and(|reason| !reason.is_null())
}

impl Snapshot {
    fn into_bucket(self, id: String, observed_at: Timestamp) -> Bucket {
        let windows = [
            (WindowSlot::Primary, self.primary),
            (WindowSlot::Secondary, self.secondary),
        ];
        Bucket {
            title: self.limit_name.as_deref().and_then(safe_label),
            plan: self.plan_type.as_deref().and_then(plan_name),
            windows: windows
                .into_iter()
                .filter_map(|(slot, window)| Some((slot, window?)))
                .map(|(slot, window)| QuotaWindow {
                    slot,
                    duration_seconds: duration_from_minutes(window.window_duration_mins),
                    percent: Percent::from_used(window.used_percent),
                    reset_at: reset_from_unix_seconds(window.resets_at),
                    observed_at,
                })
                .collect(),
            id,
        }
    }
}

/// Product names are not translated. Unknown plans are omitted rather than guessed.
fn plan_name(raw: &str) -> Option<String> {
    let name = match raw {
        "free" => "Free",
        "go" => "Go",
        "plus" => "Plus",
        "pro" => "Pro",
        "team" => "Team",
        "business" => "Business",
        "enterprise" => "Enterprise",
        "edu" => "Edu",
        _ => return None,
    };
    Some(name.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: i64 = 1_893_456_000;

    fn buckets(value: Value) -> Vec<Bucket> {
        let now = Timestamp::from_second(NOW).unwrap();
        RateLimits::parse(value).unwrap().into_buckets(now)
    }

    fn window(used: f64, minutes: i64, resets: i64) -> Value {
        json!({ "usedPercent": used, "windowDurationMins": minutes, "resetsAt": resets })
    }

    #[test]
    fn groups_are_not_counted_twice() {
        let result = buckets(json!({
            "rateLimits": { "limitId": "codex", "primary": window(24.0, 300, 1_893_464_040), "secondary": null },
            "rateLimitsByLimitId": {
                "codex": { "limitId": "codex", "primary": window(24.0, 300, 1_893_464_040),
                           "secondary": window(36.0, 10_080, 1_893_715_200) },
                "other": { "limitId": "other", "primary": window(0.0, 15, 1_893_456_900), "secondary": null }
            }
        }));
        let summary: Vec<_> = result
            .iter()
            .flat_map(|bucket| bucket.windows.iter().map(move |window| (bucket, window)))
            .map(|(bucket, window)| {
                (
                    bucket.id.as_str(),
                    100.0 - window.percent.used().unwrap(),
                    window.duration_seconds.unwrap(),
                    window.reset_at.unwrap().as_second() - NOW,
                )
            })
            .collect();
        assert_eq!(
            summary,
            [
                ("codex", 76.0, 18_000, 2 * 3600 + 14 * 60),
                ("codex", 64.0, 604_800, 3 * 86_400),
                ("other", 100.0, 900, 900),
            ]
        );
    }

    #[test]
    fn empty_map_and_missing_map_differ() {
        let single = json!({ "primary": window(10.0, 300, 1_893_464_040) });
        assert!(buckets(json!({ "rateLimits": single, "rateLimitsByLimitId": {} })).is_empty());
        let fallback = buckets(json!({ "rateLimits": single, "rateLimitsByLimitId": null }));
        assert_eq!((fallback.len(), fallback[0].id.as_str()), (1, "codex"));
        assert!(RateLimits::parse(json!({})).is_none());
    }

    #[test]
    fn unusable_numbers_stay_unusable() {
        let result = buckets(json!({ "rateLimits": {
            "primary": { "usedPercent": 180, "windowDurationMins": null, "resetsAt": 1_893_464_040_000_i64 },
            "secondary": { "futureField": true }
        }}));
        let [primary, secondary] = &result[0].windows[..] else {
            panic!("two windows expected")
        };
        assert_eq!(primary.percent, Percent::Invalid);
        assert_eq!((primary.duration_seconds, primary.reset_at), (None, None));
        assert_eq!(secondary.percent, Percent::Missing);
    }

    #[test]
    fn only_the_official_sign_in_page_is_accepted() {
        let login =
            |url: &str| Login::parse(json!({ "type": "chatgpt", "loginId": "a", "authUrl": url }));
        assert!(login("https://auth.openai.com/oauth/authorize?state=1").is_some());
        for url in [
            "http://auth.openai.com/",
            "https://auth.openai.com.example.invalid/",
            "https://auth.openai.com@example.invalid/",
            "https://auth.openai.com/ --flag",
            "file:///C:/Windows/System32/calc.exe",
        ] {
            assert!(login(url).is_none(), "{url}");
        }
        let done = json!({ "loginId": "a", "success": true, "error": null });
        assert_eq!(login_result(&done, "a"), Some(true));
        assert_eq!(login_result(&done, "b"), None);
    }

    #[test]
    fn account_kinds_do_not_confuse_requirements_with_sign_in() {
        let kind = |value| account_kind(&value);
        assert_eq!(
            kind(json!({ "account": null, "requiresOpenaiAuth": true })),
            Some(AccountKind::SignedOut)
        );
        assert_eq!(
            kind(json!({ "account": { "type": "apiKey" } })),
            Some(AccountKind::Other)
        );
        assert_eq!(
            kind(json!({ "account": { "type": "chatgpt", "email": "x@example.invalid" } })),
            Some(AccountKind::Subscription)
        );
        assert_eq!(kind(json!({})), None);
    }
}
