//! Everything that crosses the IPC boundary. TypeScript types are generated from here
//! (`npm run types`). Raw provider messages never appear in these types.

use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::domain::measurement::Incomparable;
use crate::domain::preferences::{LanguagePreference, Preferences, ThemePreference, ValueMode};
use crate::domain::quota::{Risk, WindowSlot, WindowState};

/// Increment on every incompatible change of a type in this file.
pub const CONTRACT_VERSION: u32 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum SourceKind {
    /// Can be asked for a new reading at any time.
    Pull,
    /// Only reports when the tool itself is used.
    Event,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum ConnectionMethod {
    LocalCli,
    StatusLine,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ProviderDescriptor {
    pub id: String,
    pub kind: SourceKind,
    pub method: ConnectionMethod,
    /// The app can start the official sign-in of the tool.
    pub can_sign_in: bool,
    /// Limit group shown in the summary. Other groups stay in the detail view.
    pub main_bucket_id: Option<String>,
    /// Every reading starts a program and asks a server. It gets more time, less often.
    #[serde(skip)]
    #[ts(skip)]
    pub slow: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum ConnectionStatus {
    Disabled,
    Missing,
    SetupRequired,
    NeedsSignIn,
    Ready,
    Unsupported,
    Error,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum Operation {
    Idle,
    Loading,
    Refreshing,
    /// The browser is open and the user has to finish there.
    SigningIn,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum IssueCode {
    CliNotFound,
    CliStartFailed,
    CliIncompatible,
    SignInRequired,
    SignInFailed,
    UnsupportedAccount,
    ProviderUnavailable,
    Timeout,
    ConnectionLost,
    InvalidResponse,
    BridgeUnavailable,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Issue {
    pub code: IssueCode,
    /// The app retries on its own. Otherwise the user has to act first.
    pub retries_automatically: bool,
    #[ts(type = "string | null")]
    pub next_attempt_at: Option<Timestamp>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct WindowView {
    pub slot: WindowSlot,
    #[ts(type = "number | null")]
    pub duration_seconds: Option<i64>,
    pub state: WindowState,
    /// Present for `observed` and `stale` only.
    pub used_percent: Option<f64>,
    pub remaining_percent: Option<f64>,
    /// Present for `observed` only. Old numbers are never used for warnings.
    pub risk: Option<Risk>,
    #[ts(type = "string | null")]
    pub reset_at: Option<Timestamp>,
    #[ts(type = "string")]
    pub observed_at: Timestamp,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct BucketView {
    pub id: String,
    pub title: Option<String>,
    pub plan: Option<String>,
    pub windows: Vec<WindowView>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ProviderView {
    pub descriptor: ProviderDescriptor,
    pub enabled: bool,
    /// Result of a file lookup. The tool is not started to find out.
    pub installed: bool,
    pub status: ConnectionStatus,
    pub operation: Operation,
    pub issue: Option<Issue>,
    /// Main group first, then by id.
    pub buckets: Vec<BucketView>,
    #[ts(type = "string | null")]
    pub last_attempt_at: Option<Timestamp>,
    #[ts(type = "string | null")]
    pub last_success_at: Option<Timestamp>,
    pub can_refresh: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum MeasurementPhase {
    Idle,
    Running,
    Finished,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct MeasurementRowView {
    pub provider_id: String,
    pub bucket_id: String,
    pub bucket_title: Option<String>,
    pub slot: WindowSlot,
    #[ts(type = "number | null")]
    pub duration_seconds: Option<i64>,
    pub start_used_percent: f64,
    #[ts(type = "string")]
    pub start_observed_at: Timestamp,
    pub end_used_percent: Option<f64>,
    #[ts(type = "string | null")]
    pub end_observed_at: Option<Timestamp>,
    /// Percentage points. Present only if both readings are comparable.
    pub delta_points: Option<f64>,
    pub problem: Option<Incomparable>,
    /// The numbers come from a local stream that cannot prove account continuity.
    pub local_stream: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct MeasurementView {
    pub phase: MeasurementPhase,
    pub can_start: bool,
    #[ts(type = "string | null")]
    pub started_at: Option<Timestamp>,
    /// Monotonic duration at the time of publishing.
    #[ts(type = "number")]
    pub elapsed_ms: u64,
    pub rows: Vec<MeasurementRowView>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum StorageHealth {
    Ok,
    Damaged,
    /// Written by a newer app version.
    Newer,
    Unavailable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum Language {
    Tr,
    En,
    De,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct EffectiveLocale {
    pub language: Language,
    /// BCP 47 tag for `Intl`. Keeps the system region when the language matches.
    pub locale: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ViewState {
    pub contract_version: u32,
    #[ts(type = "number")]
    pub revision: u64,
    pub preferences: Preferences,
    #[ts(type = "number")]
    pub preferences_version: u64,
    pub locale: EffectiveLocale,
    pub storage: StorageHealth,
    /// In the order chosen by the user.
    pub providers: Vec<ProviderView>,
    pub measurement: MeasurementView,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum AppErrorCode {
    InvalidInput,
    /// Another window changed the preferences first.
    Conflict,
    StorageUnavailable,
    SaveFailed,
    NotAllowed,
    UnknownProvider,
    RefreshTooSoon,
    NothingToMeasure,
    BridgeUnavailable,
    /// The change was made, but the entry in the tool's own settings is still there.
    ToolSettingsUnchanged,
    SystemRefused,
    UpdatesNotConfigured,
    UpdateFailed,
    ShuttingDown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AppError {
    pub code: AppErrorCode,
}

impl From<AppErrorCode> for AppError {
    fn from(code: AppErrorCode) -> Self {
        Self { code }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum Shell {
    /// The same text works in Git Bash and in PowerShell.
    Any,
    GitBash,
    PowerShell,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ShellSnippet {
    pub shell: Shell,
    pub code: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum StatusLineState {
    Installed,
    Missing,
    /// The user has a status line of their own. It is never replaced.
    Foreign,
    /// The settings file cannot be changed safely.
    Unreadable,
    HelperMissing,
}

/// The current entry in the user's configuration, and copyable texts for doing it by hand.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct StatusLineSetup {
    pub state: StatusLineState,
    pub settings_file: String,
    pub settings: Vec<ShellSnippet>,
    pub scripts: Vec<ShellSnippet>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum UpdateStatus {
    NotConfigured,
    UpToDate,
    Available,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub version: String,
    pub updates_configured: bool,
}

/// Renders every contract type as one TypeScript module.
pub fn typescript() -> String {
    let config = ts_rs::Config::default();
    let mut output = String::from(
        "// Generated from src-tauri/core/src/application/contract.rs. Run `npm run types`.\n\n",
    );
    macro_rules! emit {
        ($($name:ty),+ $(,)?) => {
            $(output.push_str(&format!("export {}\n", <$name as TS>::decl(&config)));)+
        };
    }
    emit!(
        WindowSlot,
        WindowState,
        Risk,
        Incomparable,
        ThemePreference,
        LanguagePreference,
        ValueMode,
        crate::domain::preferences::Thresholds,
        crate::domain::preferences::QuietHours,
        Preferences,
        SourceKind,
        ConnectionMethod,
        ProviderDescriptor,
        ConnectionStatus,
        Operation,
        IssueCode,
        Issue,
        WindowView,
        BucketView,
        ProviderView,
        MeasurementPhase,
        MeasurementRowView,
        MeasurementView,
        StorageHealth,
        Language,
        EffectiveLocale,
        ViewState,
        AppErrorCode,
        AppError,
        Shell,
        ShellSnippet,
        StatusLineState,
        StatusLineSetup,
        UpdateStatus,
        AppInfo,
    );
    output.push_str(&format!(
        "\nexport const CONTRACT_VERSION = {CONTRACT_VERSION};\n"
    ));
    output
}
