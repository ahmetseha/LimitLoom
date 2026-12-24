//! What the application layer needs from the outside world.

use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::Duration;

use jiff::{Timestamp, tz::TimeZone};

use super::contract::{
    AppErrorCode, IssueCode, Language, ProviderDescriptor, StatusLineSetup, ViewState,
};
use crate::domain::alerts::AlertPeriod;
use crate::domain::preferences::Preferences;
use crate::domain::quota::{Bucket, Risk, WindowSlot};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Moment {
    /// For display and for provider deadlines.
    pub utc: Timestamp,
    /// For intervals. Unaffected by clock changes.
    pub mono: Duration,
}

pub trait Clock: Send + Sync {
    fn now(&self) -> Moment;
    fn time_zone(&self) -> TimeZone;
}

#[derive(Debug, Clone, PartialEq)]
pub struct SourceFailure {
    pub code: IssueCode,
    /// The provider asked for a pause of at least this length.
    pub retry_after: Option<Duration>,
    /// The source can still answer. Otherwise it is stopped and connected again.
    pub alive: bool,
}

impl SourceFailure {
    pub fn fatal(code: IssueCode) -> Self {
        Self {
            code,
            retry_after: None,
            alive: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum SourceEvent {
    /// A complete reading. Groups that are absent no longer exist.
    Reading(Vec<Bucket>),
    /// Only the contained windows changed.
    Partial(Bucket),
    /// Something changed, but the event does not say what.
    Outdated,
    /// Connected, but the tool has not reported anything yet.
    Waiting,
    /// Numbers before and after this event may belong to different accounts.
    IdentityChanged,
    Failed(SourceFailure),
}

/// Delivers events of one source run. Events of earlier runs are discarded.
pub type EventSink = Arc<dyn Fn(SourceEvent) + Send + Sync>;

pub struct SourceContext {
    pub generation: u64,
    pub language: Language,
    pub events: EventSink,
}

/// A connected source. All methods return without waiting for the provider.
pub trait Source: Send {
    fn request_reading(&self);
    /// Ends the source. The handle finishes once child processes are gone.
    fn stop(self: Box<Self>) -> Option<JoinHandle<()>>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SignInEvent {
    /// The address was checked by the adapter and belongs to the provider.
    OpenBrowser(String),
    Finished {
        success: bool,
    },
}

pub type SignInSink = Arc<dyn Fn(SignInEvent) + Send + Sync>;

/// A running sign-in of the provider's own tool.
pub trait SignIn: Send {
    fn stop(self: Box<Self>) -> Option<JoinHandle<()>>;
}

pub trait Provider: Send + Sync {
    fn descriptor(&self) -> ProviderDescriptor;
    /// File lookup only. Must not start the tool.
    fn is_installed(&self) -> bool;
    fn connect(&self, context: SourceContext) -> Result<Box<dyn Source>, SourceFailure>;
    /// Starts the official sign-in. The tool keeps the credentials, not this app.
    fn sign_in(&self, _events: SignInSink) -> Result<Box<dyn SignIn>, SourceFailure> {
        Err(SourceFailure::fatal(IssueCode::SignInFailed))
    }
    /// Adds what the tool needs to report to this app. Only called when the user asks.
    fn install(&self) -> Result<(), AppErrorCode> {
        Ok(())
    }
    /// Removes exactly what `install` added.
    fn uninstall(&self) -> Result<(), AppErrorCode> {
        Ok(())
    }
    /// Withdraws consent and removes data the provider keeps outside the database.
    fn revoke(&self) -> Result<(), AppErrorCode> {
        Ok(())
    }
    /// Texts outside the app window follow the language without reconnecting.
    fn localize(&self, _generation: u64, _language: Language) {}
    fn status_line_setup(&self) -> Option<StatusLineSetup> {
        None
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConnectionRecord {
    pub provider_id: String,
    /// Random and local. It is not derived from an account.
    pub connection_id: String,
    pub generation: u64,
    pub enabled: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AlertItem {
    pub provider_id: String,
    pub bucket_title: Option<String>,
    pub slot: WindowSlot,
    pub duration_seconds: Option<i64>,
    pub risk: Risk,
}

#[derive(Debug, Default)]
pub struct StoredData {
    pub preferences: Preferences,
    pub preferences_version: u64,
    pub connections: Vec<ConnectionRecord>,
    pub alerts: Vec<(AlertPeriod, Risk)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StorageFailed;

pub trait Storage: Send {
    fn load(&mut self) -> Result<StoredData, StorageFailed>;
    fn save_preferences(
        &mut self,
        preferences: &Preferences,
        version: u64,
    ) -> Result<(), StorageFailed>;
    fn save_connection(&mut self, connection: &ConnectionRecord) -> Result<(), StorageFailed>;
    fn save_alerts(&mut self, alerts: &[(AlertPeriod, Risk)]) -> Result<(), StorageFailed>;
    fn clear(&mut self) -> Result<(), StorageFailed>;
}

/// The desktop shell around the application.
pub trait Host: Send {
    fn publish(&self, state: &ViewState);
    fn notify(&self, alerts: &[AlertItem], language: Language);
    /// Returns whether the system accepted the address.
    fn open_browser(&self, url: &str) -> bool;
}
