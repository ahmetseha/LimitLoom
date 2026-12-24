//! Claude Code status line readings, delivered through the helper's observation file.
//! There is no way to query limits, so this source only reports what was last seen.

mod setup;

use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use claude_bridge::{Bridge, BridgeConfig, BridgeWindow, Observation, SCHEMA_VERSION};
use jiff::{SignedDuration, Timestamp};
use notify::{RecursiveMode, Watcher};

pub use claude_bridge::LineTemplates;
pub use claude_bridge::integration::HELPER;
pub use claude_bridge::settings::Settings;

use crate::application::contract::{
    AppErrorCode, ConnectionMethod, IssueCode, Language, ProviderDescriptor, SourceKind,
    StatusLineSetup,
};
use crate::application::ports::{
    EventSink, Provider, Source, SourceContext, SourceEvent, SourceFailure,
};
use crate::domain::quota::{Bucket, Percent, QuotaWindow, WindowSlot, reset_from_unix_seconds};

pub const ID: &str = "claude-code";

/// Localized terminal texts, supplied by the native catalog.
pub type LineCatalog = fn(Language) -> LineTemplates;

/// One write causes several file events. They become one reading.
const SETTLE: Duration = Duration::from_millis(120);
/// Tolerated clock difference before a reading from the future is ignored.
const FUTURE_TOLERANCE: SignedDuration = SignedDuration::from_mins(2);

const FIVE_HOURS: i64 = 5 * 60 * 60;
const SEVEN_DAYS: i64 = 7 * 24 * 60 * 60;

pub struct ClaudeProvider {
    bridge: Bridge,
    helper: PathBuf,
    lines: LineCatalog,
    settings: Settings,
}

impl ClaudeProvider {
    pub fn new(app_data: &Path, helper: PathBuf, lines: LineCatalog, settings: Settings) -> Self {
        Self {
            bridge: Bridge::in_app_data(app_data),
            helper,
            lines,
            settings,
        }
    }

    fn configure(&self, generation: u64, language: Language) -> bool {
        let config = BridgeConfig {
            schema_version: SCHEMA_VERSION,
            generation,
            enabled: true,
            line: (self.lines)(language),
        };
        self.bridge.configure(&config).is_ok()
    }
}

impl Provider for ClaudeProvider {
    fn descriptor(&self) -> ProviderDescriptor {
        ProviderDescriptor {
            id: ID.into(),
            kind: SourceKind::Event,
            method: ConnectionMethod::StatusLine,
            can_sign_in: false,
            main_bucket_id: None,
            slow: false,
        }
    }

    /// Claude Code itself is not required to be found. Without it nothing arrives.
    fn is_installed(&self) -> bool {
        let home = std::env::var_os("USERPROFILE").map(PathBuf::from);
        let path = std::env::var_os("PATH").unwrap_or_default();
        home.map(|home| home.join(".local/bin"))
            .into_iter()
            .chain(std::env::split_paths(&path).filter(|entry| entry.is_absolute()))
            .any(|directory| {
                ["claude.exe", "claude.cmd"]
                    .iter()
                    .any(|name| directory.join(name).is_file())
            })
    }

    fn connect(&self, context: SourceContext) -> Result<Box<dyn Source>, SourceFailure> {
        let unavailable = || SourceFailure::fatal(IssueCode::BridgeUnavailable);
        if !self.configure(context.generation, context.language) {
            return Err(unavailable());
        }
        let (queue, inbox) = mpsc::channel();
        let changes = queue.clone();
        let mut watcher = notify::recommended_watcher(move |_| {
            let _ = changes.send(Input::Check);
        })
        .map_err(|_| unavailable())?;
        watcher
            .watch(self.bridge.directory(), RecursiveMode::NonRecursive)
            .map_err(|_| unavailable())?;
        let reader = Reader {
            bridge: self.bridge.clone(),
            generation: context.generation,
            events: context.events,
        };
        let worker = thread::Builder::new()
            .name("claude-bridge".into())
            .spawn(move || {
                let _watcher = watcher;
                reader.run(&inbox);
            })
            .map_err(|_| unavailable())?;
        Ok(Box::new(ClaudeSource { queue, worker }))
    }

    fn install(&self) -> Result<(), AppErrorCode> {
        // The settings page shows the reason together with the manual way.
        if self.helper.is_file() {
            let _ = self.settings.install(&self.helper);
        }
        Ok(())
    }

    fn uninstall(&self) -> Result<(), AppErrorCode> {
        self.settings
            .uninstall()
            .map_err(|_| AppErrorCode::ToolSettingsUnchanged)
    }

    fn revoke(&self) -> Result<(), AppErrorCode> {
        self.bridge
            .clear()
            .map_err(|_| AppErrorCode::BridgeUnavailable)
    }

    fn localize(&self, generation: u64, language: Language) {
        // The next connection writes the texts again if the file is busy now.
        self.configure(generation, language);
    }

    fn status_line_setup(&self) -> Option<StatusLineSetup> {
        Some(setup::describe(&self.helper, &self.settings))
    }
}

enum Input {
    Check,
    Stop,
}

struct ClaudeSource {
    queue: Sender<Input>,
    worker: JoinHandle<()>,
}

impl Source for ClaudeSource {
    fn request_reading(&self) {
        let _ = self.queue.send(Input::Check);
    }

    fn stop(self: Box<Self>) -> Option<JoinHandle<()>> {
        let _ = self.queue.send(Input::Stop);
        Some(self.worker)
    }
}

struct Reader {
    bridge: Bridge,
    generation: u64,
    events: EventSink,
}

impl Reader {
    fn run(&self, inbox: &Receiver<Input>) {
        while let Ok(Input::Check) = inbox.recv() {
            loop {
                match inbox.recv_timeout(SETTLE) {
                    Ok(Input::Check) => {}
                    Err(RecvTimeoutError::Timeout) => break,
                    Ok(Input::Stop) | Err(RecvTimeoutError::Disconnected) => return,
                }
            }
            let observation = self.bridge.observation(self.generation);
            (self.events)(to_event(observation, Timestamp::now()));
        }
    }
}

fn to_event(observation: Option<Observation>, now: Timestamp) -> SourceEvent {
    let windows: Vec<_> = observation
        .filter(|found| found.observed_at.duration_since(now) <= FUTURE_TOLERANCE)
        .map(|found| {
            let at = found.observed_at;
            [
                to_window(WindowSlot::Primary, FIVE_HOURS, found.five_hour, at),
                to_window(WindowSlot::Secondary, SEVEN_DAYS, found.seven_day, at),
            ]
        })
        .into_iter()
        .flatten()
        .flatten()
        .collect();
    if windows.is_empty() {
        return SourceEvent::Waiting;
    }
    SourceEvent::Reading(vec![Bucket {
        id: "subscription".into(),
        title: None,
        plan: None,
        windows,
    }])
}

/// The file is untrusted input, so the domain checks apply again.
fn to_window(
    slot: WindowSlot,
    duration_seconds: i64,
    window: Option<BridgeWindow>,
    observed_at: Timestamp,
) -> Option<QuotaWindow> {
    let window = window?;
    let percent = match Percent::from_used(window.used_percent) {
        // The helper marks a value that Claude Code sent but that cannot be right.
        Percent::Missing => Percent::Invalid,
        percent => percent,
    };
    Some(QuotaWindow {
        slot,
        duration_seconds: Some(duration_seconds),
        percent,
        reset_at: reset_from_unix_seconds(window.resets_at),
        observed_at,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn observations_become_two_documented_windows() {
        let now = Timestamp::from_second(1_893_456_000).unwrap();
        let window = |used, resets_at| {
            Some(BridgeWindow {
                used_percent: used,
                resets_at: Some(resets_at),
            })
        };
        let mut observation = Observation {
            schema_version: SCHEMA_VERSION,
            generation: 1,
            observed_at: now,
            five_hour: window(Some(88.0), 1_893_458_160),
            seven_day: window(Some(58.0), 1_893_888_000),
        };
        let SourceEvent::Reading(buckets) = to_event(Some(observation.clone()), now) else {
            panic!("reading expected")
        };
        let summary: Vec<_> = buckets[0]
            .windows
            .iter()
            .map(|window| {
                let left = window.reset_at.unwrap().duration_since(now).as_mins();
                (100.0 - window.percent.used().unwrap(), left)
            })
            .collect();
        assert_eq!(summary, [(12.0, 36), (42.0, 5 * 24 * 60)]);

        observation.five_hour = window(None, 1_893_458_160);
        let SourceEvent::Reading(buckets) = to_event(Some(observation.clone()), now) else {
            panic!("reading expected")
        };
        assert_eq!(buckets[0].windows[0].percent, Percent::Invalid);

        observation.observed_at = now + SignedDuration::from_hours(1);
        assert_eq!(to_event(Some(observation), now), SourceEvent::Waiting);
        assert_eq!(to_event(None, now), SourceEvent::Waiting);
    }
}
