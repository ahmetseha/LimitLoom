//! Deterministic state machine. It receives events with explicit times and returns
//! effects. It never sleeps, spawns or writes by itself.

use std::collections::{HashMap, HashSet};
use std::time::Duration;

use jiff::{SignedDuration, Timestamp, tz::TimeZone};

use super::contract::*;
use super::locale;
use super::ports::{AlertItem, ConnectionRecord, Moment, SourceEvent, SourceFailure, StoredData};
use super::schedule::*;
use crate::domain::alerts::{AlertLedger, AlertPeriod, Observed};
use crate::domain::measurement::{Incomparable, Measurement, Row};
use crate::domain::preferences::Preferences;
use crate::domain::quota::{Bucket, MAX_BUCKETS, QuotaWindow, Risk, WindowKey, WindowState};

#[derive(Debug, Clone, PartialEq)]
pub enum Effect {
    Connect {
        provider_id: String,
        run: u64,
        generation: u64,
    },
    RequestReading {
        provider_id: String,
    },
    Disconnect {
        provider_id: String,
    },
    SaveConnection(ConnectionRecord),
    SaveAlerts,
    Notify(Vec<AlertItem>),
}

struct Pending {
    since: Duration,
    /// Groups that changed after the request was sent. The answer may predate them.
    newer: HashSet<String>,
}

struct Slot {
    descriptor: ProviderDescriptor,
    connection: ConnectionRecord,
    installed: bool,
    run: Option<u64>,
    pending: Option<Pending>,
    buckets: Vec<Bucket>,
    /// Monotonic arrival per window. Protects freshness against clock changes.
    arrivals: HashMap<WindowKey, Duration>,
    failure: Option<SourceFailure>,
    failures: u32,
    retry_at: Option<Duration>,
    blocked_until: Option<Duration>,
    last_attempt: Option<Moment>,
    last_success: Option<Timestamp>,
    needs_full_reading: bool,
    signing_in: bool,
    /// Resets that already triggered their one extra reading.
    handled_resets: HashSet<(WindowKey, Timestamp)>,
}

impl Slot {
    fn new(descriptor: ProviderDescriptor, connection: ConnectionRecord, installed: bool) -> Self {
        Self {
            descriptor,
            connection,
            installed,
            run: None,
            pending: None,
            buckets: Vec::new(),
            arrivals: HashMap::new(),
            failure: None,
            failures: 0,
            retry_at: None,
            blocked_until: None,
            last_attempt: None,
            last_success: None,
            needs_full_reading: false,
            signing_in: false,
            handled_resets: HashSet::new(),
        }
    }

    fn clear_reading(&mut self) {
        self.buckets.clear();
        self.arrivals.clear();
        self.handled_resets.clear();
        self.last_success = None;
        self.needs_full_reading = false;
    }

    fn is_pull(&self) -> bool {
        self.descriptor.kind == SourceKind::Pull
    }

    fn is_stale(&self, key: &WindowKey, window: &QuotaWindow, now: Moment) -> bool {
        let limit = SignedDuration::try_from(STALE_AFTER).unwrap_or(SignedDuration::MAX);
        let by_clock = now.utc.duration_since(window.observed_at) > limit;
        let by_arrival = self
            .arrivals
            .get(key)
            .is_some_and(|arrived| now.mono.saturating_sub(*arrived) > STALE_AFTER);
        self.failure.is_some() || by_clock || by_arrival
    }

    fn windows(&self) -> impl Iterator<Item = (&Bucket, &QuotaWindow, WindowKey)> {
        self.buckets.iter().flat_map(|bucket| {
            bucket
                .windows
                .iter()
                .map(move |window| (bucket, window, window.key(&bucket.id)))
        })
    }

    fn state_of(&self, key: &WindowKey, window: &QuotaWindow, now: Moment) -> WindowState {
        window.state(now.utc, self.is_stale(key, window, now))
    }

    /// Next automatic reading, or `None` while the user has to act first.
    fn next_reading(&self, now: Moment, panel_visible: bool) -> Option<Duration> {
        if !self.connection.enabled || self.pending.is_some() {
            return None;
        }
        let due = if let Some(failure) = &self.failure {
            if needs_user(failure.code) {
                return None;
            }
            self.retry_at
        } else if !self.is_pull() {
            self.run.is_none().then_some(now.mono)
        } else if let Some(last) = self.last_attempt {
            let interval = if panel_visible {
                VISIBLE_INTERVAL
            } else {
                HIDDEN_INTERVAL
            };
            let interval = if self.descriptor.slow {
                interval.max(SLOW_INTERVAL)
            } else {
                interval
            };
            let earliest = last.mono + COOLDOWN;
            let mut due = last.mono + interval;
            if self.needs_full_reading {
                due = due.min(earliest);
            }
            for (_, window, key) in self.windows() {
                let Some(reset) = window.reset_at else {
                    continue;
                };
                if !self.handled_resets.contains(&(key, reset)) {
                    due = due.min(until(reset + RESET_GRACE, now).max(earliest));
                }
            }
            Some(due)
        } else {
            Some(now.mono)
        };
        due.map(|due| self.blocked_until.map_or(due, |blocked| due.max(blocked)))
    }

    /// When the running request is given up.
    fn read_deadline(&self) -> Option<Duration> {
        let limit = if self.descriptor.slow {
            SLOW_READ_TIMEOUT
        } else {
            READ_TIMEOUT
        };
        self.pending.as_ref().map(|pending| pending.since + limit)
    }

    fn cooldown_ends(&self) -> Option<Duration> {
        let cooldown = self.last_attempt.map(|last| last.mono + COOLDOWN);
        cooldown.max(self.blocked_until)
    }

    fn can_refresh(&self, now: Moment) -> bool {
        self.connection.enabled
            && self.pending.is_none()
            && !self.signing_in
            && self.cooldown_ends().is_none_or(|end| end <= now.mono)
    }

    fn status(&self) -> ConnectionStatus {
        if !self.connection.enabled {
            return ConnectionStatus::Disabled;
        }
        match self.failure.as_ref().map(|failure| failure.code) {
            Some(IssueCode::CliNotFound) => ConnectionStatus::Missing,
            Some(IssueCode::SignInRequired | IssueCode::SignInFailed) => {
                ConnectionStatus::NeedsSignIn
            }
            Some(IssueCode::CliIncompatible | IssueCode::UnsupportedAccount) => {
                ConnectionStatus::Unsupported
            }
            Some(_) => ConnectionStatus::Error,
            None if !self.is_pull() && self.buckets.is_empty() => ConnectionStatus::SetupRequired,
            None => ConnectionStatus::Ready,
        }
    }
}

/// Automatic retries cannot fix these.
fn needs_user(code: IssueCode) -> bool {
    matches!(
        code,
        IssueCode::CliNotFound
            | IssueCode::CliStartFailed
            | IssueCode::CliIncompatible
            | IssueCode::SignInRequired
            | IssueCode::SignInFailed
            | IssueCode::UnsupportedAccount
    )
}

/// Monotonic time at which the wall clock reaches `target`.
fn until(target: Timestamp, now: Moment) -> Duration {
    let distance = target.duration_since(now.utc);
    now.mono + Duration::try_from(distance).unwrap_or(Duration::ZERO)
}

pub struct Engine {
    slots: Vec<Slot>,
    preferences: Preferences,
    preferences_version: u64,
    system_locale: String,
    storage: StorageHealth,
    panel_visible: bool,
    next_run: u64,
    ledger: AlertLedger,
    grouped_alerts: Vec<AlertItem>,
    alerts_due: Option<Duration>,
    measurement: Option<Measurement>,
    jitter: Box<dyn FnMut() -> f64 + Send>,
}

impl Engine {
    pub fn new(
        descriptors: Vec<(ProviderDescriptor, bool)>,
        stored: StoredData,
        storage: StorageHealth,
        system_locale: String,
        jitter: Box<dyn FnMut() -> f64 + Send>,
    ) -> Self {
        let slots = descriptors
            .into_iter()
            .map(|(descriptor, installed)| {
                let connection = stored
                    .connections
                    .iter()
                    .find(|record| record.provider_id == descriptor.id)
                    .cloned()
                    .unwrap_or_else(|| new_connection(&descriptor.id));
                Slot::new(descriptor, connection, installed)
            })
            .collect();
        Self {
            slots,
            preferences: stored.preferences,
            preferences_version: stored.preferences_version,
            system_locale,
            storage,
            panel_visible: false,
            next_run: 1,
            ledger: AlertLedger::restore(stored.alerts),
            grouped_alerts: Vec::new(),
            alerts_due: None,
            measurement: None,
            jitter,
        }
    }

    pub fn preferences(&self) -> &Preferences {
        &self.preferences
    }

    pub fn preferences_version(&self) -> u64 {
        self.preferences_version
    }

    pub fn locale(&self) -> EffectiveLocale {
        locale::resolve(self.preferences.language, &self.system_locale)
    }

    pub fn persistent_alerts(&self) -> Vec<(AlertPeriod, Risk)> {
        self.ledger
            .persistent()
            .map(|(period, risk)| (period.clone(), risk))
            .collect()
    }

    pub fn active_generations(&self) -> Vec<(String, u64)> {
        self.slots
            .iter()
            .filter(|slot| slot.connection.enabled)
            .map(|slot| (slot.descriptor.id.clone(), slot.connection.generation))
            .collect()
    }

    // Commands ------------------------------------------------------------------

    /// The record to persist before `apply_connection`. Every change starts a new
    /// generation, so nothing from before can be attributed to the new consent.
    pub fn plan_connection(&self, provider_id: &str, enabled: bool) -> Option<ConnectionRecord> {
        let current = &self.slot(provider_id)?.connection;
        Some(ConnectionRecord {
            generation: current.generation + u64::from(current.enabled != enabled),
            enabled,
            ..current.clone()
        })
    }

    pub fn apply_connection(&mut self, record: ConnectionRecord, now: Moment) -> Vec<Effect> {
        let mut effects = Vec::new();
        let Some(slot) = self
            .slots
            .iter_mut()
            .find(|slot| slot.descriptor.id == record.provider_id)
        else {
            return effects;
        };
        if slot.connection == record {
            return effects;
        }
        if slot.run.is_some() {
            effects.push(Effect::Disconnect {
                provider_id: record.provider_id.clone(),
            });
        }
        *slot = Slot::new(slot.descriptor.clone(), record.clone(), slot.installed);
        self.forget_alerts(&record.provider_id, &record.connection_id);
        effects.push(Effect::SaveAlerts);
        effects.extend(self.tick(now));
        effects
    }

    pub fn is_enabled(&self, provider_id: &str) -> bool {
        self.slot(provider_id)
            .is_some_and(|slot| slot.connection.enabled)
    }

    pub fn begin_sign_in(&mut self, provider_id: &str) -> Result<(), AppErrorCode> {
        let slot = self
            .slot_mut(provider_id)
            .ok_or(AppErrorCode::UnknownProvider)?;
        let allowed = slot.descriptor.can_sign_in
            && !slot.signing_in
            && slot.status() == ConnectionStatus::NeedsSignIn;
        if !allowed {
            return Err(AppErrorCode::NotAllowed);
        }
        slot.signing_in = true;
        Ok(())
    }

    /// The connection still needs a sign-in. `failed` is false if the user gave up.
    pub fn end_sign_in(&mut self, provider_id: &str, failed: bool) {
        if let Some(slot) = self.slot_mut(provider_id)
            && slot.signing_in
        {
            slot.signing_in = false;
            slot.failure = Some(SourceFailure::fatal(if failed {
                IssueCode::SignInFailed
            } else {
                IssueCode::SignInRequired
            }));
        }
    }

    /// Forgets preferences, connections, readings and alerts. Runs keep counting, so
    /// events of sources from before are still recognized as outdated.
    pub fn reset(&mut self) {
        for slot in &mut self.slots {
            let connection = new_connection(&slot.descriptor.id);
            *slot = Slot::new(slot.descriptor.clone(), connection, slot.installed);
        }
        self.preferences = Preferences::default();
        self.preferences_version += 1;
        self.storage = StorageHealth::Ok;
        self.ledger = AlertLedger::default();
        self.grouped_alerts.clear();
        self.alerts_due = None;
        self.measurement = None;
    }

    pub fn set_installed(&mut self, provider_id: &str, installed: bool) {
        if let Some(slot) = self.slot_mut(provider_id) {
            slot.installed = installed;
        }
    }

    pub fn set_panel_visible(&mut self, visible: bool, now: Moment) -> Vec<Effect> {
        self.panel_visible = visible;
        if visible {
            // Opening the panel may resolve a finished sign-in, but not more often
            // than a regular visible refresh.
            for slot in &mut self.slots {
                let waited = slot
                    .last_attempt
                    .is_none_or(|last| now.mono.saturating_sub(last.mono) >= VISIBLE_INTERVAL);
                let blocked = slot.failure.as_ref().is_some_and(|f| needs_user(f.code));
                if slot.connection.enabled && blocked && waited {
                    slot.failure = None;
                    slot.last_attempt = None;
                }
            }
        }
        self.tick(now)
    }

    pub fn refresh(&mut self, provider_id: &str, now: Moment) -> Result<Vec<Effect>, AppErrorCode> {
        let index = self
            .slots
            .iter()
            .position(|slot| slot.descriptor.id == provider_id)
            .ok_or(AppErrorCode::UnknownProvider)?;
        let slot = &self.slots[index];
        if slot.pending.is_some() {
            return Ok(Vec::new());
        }
        if !slot.connection.enabled {
            return Err(AppErrorCode::NotAllowed);
        }
        if !slot.can_refresh(now) {
            return Err(AppErrorCode::RefreshTooSoon);
        }
        Ok(self.read(index, now))
    }

    pub fn apply_preferences(&mut self, preferences: Preferences, version: u64, now: Moment) {
        if preferences.thresholds != self.preferences.thresholds {
            self.ledger.rebaseline();
            self.grouped_alerts.clear();
        }
        self.preferences = preferences;
        self.preferences_version = version;
        for index in 0..self.slots.len() {
            self.observe_risks(index, now, false);
        }
    }

    pub fn start_measurement(&mut self, now: Moment) -> Result<(), AppErrorCode> {
        let rows = self.measurable(now);
        if rows.is_empty() {
            return Err(AppErrorCode::NothingToMeasure);
        }
        self.measurement = Some(Measurement {
            started_at: now.utc,
            started_mono: now.mono,
            finished_after: None,
            rows,
        });
        Ok(())
    }

    pub fn finish_measurement(&mut self, now: Moment) {
        self.update_measurement(now);
        if let Some(measurement) = self.measurement.as_mut().filter(|m| m.is_running()) {
            measurement.finished_after = Some(measurement.elapsed(now.mono));
        }
    }

    pub fn dismiss_measurement(&mut self) {
        self.measurement = None;
    }

    // Events --------------------------------------------------------------------

    pub fn handle(
        &mut self,
        provider_id: &str,
        run: u64,
        event: SourceEvent,
        now: Moment,
        zone: &TimeZone,
    ) -> Vec<Effect> {
        let Some(index) = self
            .slots
            .iter()
            .position(|slot| slot.descriptor.id == provider_id && slot.run == Some(run))
        else {
            return Vec::new();
        };
        let mut effects = Vec::new();
        match event {
            SourceEvent::Reading(buckets) => {
                self.accept_reading(index, buckets, now);
                self.observe_risks(index, now, true);
                effects.push(Effect::SaveAlerts);
            }
            SourceEvent::Partial(bucket) => {
                self.accept_partial(index, bucket, now);
                self.observe_risks(index, now, true);
                effects.push(Effect::SaveAlerts);
            }
            SourceEvent::Outdated => self.slots[index].needs_full_reading = true,
            SourceEvent::Waiting => {
                let slot = &mut self.slots[index];
                slot.pending = None;
                slot.failure = None;
                slot.clear_reading();
            }
            SourceEvent::IdentityChanged => {
                effects.extend(self.disconnect(index));
                effects.extend(self.start_new_generation(index));
                // Reconnect soon, but never in a tight loop.
                self.slots[index].needs_full_reading = true;
            }
            SourceEvent::Failed(failure) => effects.extend(self.fail(index, failure, now)),
        }
        effects.extend(self.tick(now));
        effects.extend(self.flush_alerts(now, zone));
        effects
    }

    /// Applies everything that is due. Missed intervals collapse into one reading.
    pub fn tick(&mut self, now: Moment) -> Vec<Effect> {
        let mut effects = Vec::new();
        for index in 0..self.slots.len() {
            let slot = &self.slots[index];
            let timed_out = slot
                .read_deadline()
                .is_some_and(|deadline| now.mono >= deadline);
            if timed_out {
                effects.extend(self.fail(index, SourceFailure::fatal(IssueCode::Timeout), now));
            }
            if self.slots[index]
                .next_reading(now, self.panel_visible)
                .is_some_and(|due| due <= now.mono)
            {
                effects.extend(self.read(index, now));
            }
        }
        self.ledger.forget_finished(now.utc);
        self.update_measurement(now);
        effects
    }

    pub fn flush_alerts(&mut self, now: Moment, zone: &TimeZone) -> Vec<Effect> {
        if self.alerts_due.is_none_or(|due| due > now.mono) {
            return Vec::new();
        }
        self.alerts_due = None;
        let items = std::mem::take(&mut self.grouped_alerts);
        let local = zone.to_datetime(now.utc).time();
        let muted =
            !self.preferences.alerts_enabled || self.preferences.quiet_hours.contains(local);
        if muted || items.is_empty() {
            return Vec::new();
        }
        vec![Effect::Notify(items)]
    }

    /// Monotonic time of the next change that happens without an external event.
    pub fn next_wakeup(&self, now: Moment) -> Option<Duration> {
        let mut due: Vec<Duration> = self.alerts_due.into_iter().collect();
        for slot in &self.slots {
            due.extend(slot.next_reading(now, self.panel_visible));
            due.extend(slot.read_deadline());
            // The refresh button becomes available again.
            due.extend(slot.cooldown_ends().filter(|end| *end > now.mono));
            for (_, window, key) in slot.windows() {
                match slot.state_of(&key, window, now) {
                    WindowState::Observed => {
                        let observed = until(window.observed_at, now);
                        let age = Duration::try_from(now.utc.duration_since(window.observed_at));
                        let left = STALE_AFTER.saturating_sub(age.unwrap_or_default());
                        due.push(observed.max(now.mono) + left + Duration::from_millis(5));
                        due.extend(window.reset_at.map(|reset| until(reset, now)));
                    }
                    WindowState::ResetPending => {}
                    _ => due.extend(window.reset_at.map(|reset| until(reset, now))),
                }
            }
        }
        due.into_iter().min()
    }

    // Internals -----------------------------------------------------------------

    fn slot(&self, provider_id: &str) -> Option<&Slot> {
        self.slots
            .iter()
            .find(|slot| slot.descriptor.id == provider_id)
    }

    fn slot_mut(&mut self, provider_id: &str) -> Option<&mut Slot> {
        self.slots
            .iter_mut()
            .find(|slot| slot.descriptor.id == provider_id)
    }

    fn read(&mut self, index: usize, now: Moment) -> Vec<Effect> {
        let slot = &mut self.slots[index];
        let provider_id = slot.descriptor.id.clone();
        let mut effects = Vec::new();
        slot.last_attempt = Some(now);
        slot.retry_at = None;
        slot.needs_full_reading = false;
        let passed: Vec<_> = slot
            .windows()
            .filter_map(|(_, window, key)| Some((key, window.reset_at?)))
            .filter(|(_, reset)| *reset <= now.utc)
            .collect();
        slot.handled_resets.extend(passed);
        if slot.run.is_none() {
            let run = self.next_run;
            self.next_run += 1;
            slot.run = Some(run);
            effects.push(Effect::Connect {
                provider_id: provider_id.clone(),
                run,
                generation: slot.connection.generation,
            });
        }
        slot.pending = Some(Pending {
            since: now.mono,
            newer: HashSet::new(),
        });
        effects.push(Effect::RequestReading { provider_id });
        effects
    }

    fn disconnect(&mut self, index: usize) -> Option<Effect> {
        let slot = &mut self.slots[index];
        slot.pending = None;
        slot.run.take().map(|_| Effect::Disconnect {
            provider_id: slot.descriptor.id.clone(),
        })
    }

    /// Cuts the link between old numbers, alerts and measurements and what follows.
    fn start_new_generation(&mut self, index: usize) -> Vec<Effect> {
        let slot = &mut self.slots[index];
        slot.connection.generation += 1;
        slot.clear_reading();
        let record = slot.connection.clone();
        self.forget_alerts(&record.provider_id, &record.connection_id);
        vec![Effect::SaveConnection(record), Effect::SaveAlerts]
    }

    fn forget_alerts(&mut self, provider_id: &str, connection_id: &str) {
        self.ledger.forget_connection(connection_id);
        self.grouped_alerts
            .retain(|item| item.provider_id != provider_id);
    }

    fn fail(&mut self, index: usize, failure: SourceFailure, now: Moment) -> Vec<Effect> {
        let mut effects = Vec::new();
        if !failure.alive {
            effects.extend(self.disconnect(index));
        }
        let jitter = (self.jitter)();
        let slot = &mut self.slots[index];
        slot.pending = None;
        slot.failures += 1;
        slot.blocked_until = failure.retry_after.map(|pause| now.mono + pause);
        slot.retry_at = Some(now.mono + backoff(slot.failures, jitter));
        let lost_session = matches!(
            failure.code,
            IssueCode::SignInRequired | IssueCode::UnsupportedAccount
        );
        slot.failure = Some(failure);
        if lost_session && !slot.buckets.is_empty() {
            effects.extend(self.start_new_generation(index));
        }
        effects
    }

    fn succeed(&mut self, index: usize, observed_at: Timestamp) {
        let slot = &mut self.slots[index];
        slot.failure = None;
        slot.failures = 0;
        slot.retry_at = None;
        slot.blocked_until = None;
        slot.last_success = Some(observed_at);
    }

    fn accept_reading(&mut self, index: usize, mut buckets: Vec<Bucket>, now: Moment) {
        let slot = &mut self.slots[index];
        buckets.truncate(MAX_BUCKETS);
        let pending = slot.pending.take();
        let mut conflicts = Vec::new();

        if slot.is_pull() {
            let newer = pending.map(|pending| pending.newer).unwrap_or_default();
            if !newer.is_empty() {
                buckets.retain(|bucket| !newer.contains(&bucket.id));
                buckets.extend(
                    slot.buckets
                        .iter()
                        .filter(|bucket| newer.contains(&bucket.id))
                        .cloned(),
                );
                slot.needs_full_reading = true;
            }
        } else {
            // Several local sessions can report the same period. Usage cannot shrink
            // within a period, so a lower number is an older one.
            for bucket in &mut buckets {
                for window in &mut bucket.windows {
                    let key = window.key(&bucket.id);
                    let known = slot.windows().find(|(_, _, other)| *other == key);
                    let Some((_, known, _)) = known else { continue };
                    let same_period = known.reset_at.is_some() && known.reset_at == window.reset_at;
                    let shrinks = matches!(
                        (window.percent.used(), known.percent.used()),
                        (Some(new), Some(old)) if new < old
                    );
                    if same_period && shrinks {
                        *window = known.clone();
                        conflicts.push(key);
                    }
                }
            }
        }

        let slot = &mut self.slots[index];
        let known: HashMap<WindowKey, QuotaWindow> = slot
            .windows()
            .map(|(_, window, key)| (key, window.clone()))
            .collect();
        let mut arrivals = HashMap::new();
        for bucket in &buckets {
            for window in &bucket.windows {
                let key = window.key(&bucket.id);
                let arrived = match (known.get(&key), slot.arrivals.get(&key)) {
                    (Some(same), Some(arrived)) if same == window => *arrived,
                    _ => now.mono,
                };
                arrivals.insert(key, arrived);
            }
        }
        slot.arrivals = arrivals;
        let main = slot.descriptor.main_bucket_id.clone();
        buckets.sort_by(|a, b| {
            let rank = |bucket: &Bucket| main.as_deref() != Some(bucket.id.as_str());
            rank(a).cmp(&rank(b)).then_with(|| a.id.cmp(&b.id))
        });
        slot.buckets = buckets;
        let current: HashSet<_> = slot
            .windows()
            .filter_map(|(_, window, key)| Some((key, window.reset_at?)))
            .collect();
        slot.handled_resets.retain(|entry| current.contains(entry));

        // An event source is only as fresh as the reading itself.
        let observed_at = slot
            .windows()
            .map(|(_, window, _)| window.observed_at)
            .max()
            .unwrap_or(now.utc);
        let provider_id = slot.descriptor.id.clone();
        self.succeed(index, observed_at);
        for key in conflicts {
            self.invalidate_measurement(&provider_id, &key);
        }
    }

    fn accept_partial(&mut self, index: usize, update: Bucket, now: Moment) {
        let slot = &mut self.slots[index];
        if let Some(pending) = &mut slot.pending {
            pending.newer.insert(update.id.clone());
        }
        let Some(bucket) = slot
            .buckets
            .iter_mut()
            .find(|bucket| bucket.id == update.id)
        else {
            // An unknown group needs its complete definition first.
            slot.needs_full_reading = true;
            return;
        };
        if update.windows.len() != bucket.windows.len() {
            slot.needs_full_reading = true;
        }
        let mut observed_at = None;
        for window in update.windows {
            let key = window.key(&update.id);
            observed_at = observed_at.max(Some(window.observed_at));
            match bucket
                .windows
                .iter_mut()
                .find(|known| known.slot == window.slot)
            {
                Some(known) => *known = window,
                None => bucket.windows.push(window),
            }
            slot.arrivals.insert(key, now.mono);
        }
        if let Some(observed_at) = observed_at {
            slot.last_success = Some(observed_at);
        }
    }

    fn observe_risks(&mut self, index: usize, now: Moment, announce: bool) {
        let thresholds = self.preferences.thresholds;
        let slot = &self.slots[index];
        let observed: Vec<_> = slot
            .windows()
            .filter(|(_, window, key)| slot.state_of(key, window, now) == WindowState::Observed)
            .filter_map(|(bucket, window, key)| {
                let risk = Risk::assess(window.percent.used()?, thresholds);
                let period = AlertPeriod {
                    connection_id: slot.connection.connection_id.clone(),
                    generation: slot.connection.generation,
                    window: key,
                    reset_at: window.reset_at,
                };
                let item = AlertItem {
                    provider_id: slot.descriptor.id.clone(),
                    bucket_title: bucket.title.clone(),
                    slot: window.slot,
                    duration_seconds: window.duration_seconds,
                    risk,
                };
                Some((period, item))
            })
            .collect();
        let continuous = slot.is_pull();
        for (period, item) in observed {
            if continuous {
                self.ledger.keep_only_current(&period);
            }
            let worsened = self.ledger.observe(period, item.risk) == Observed::Worsened;
            if worsened && announce {
                self.grouped_alerts.push(item);
                self.alerts_due.get_or_insert(now.mono + ALERT_GROUPING);
            }
        }
    }

    fn measurable(&self, now: Moment) -> Vec<Row> {
        self.slots
            .iter()
            .flat_map(|slot| {
                slot.windows().filter_map(move |(bucket, window, key)| {
                    Row::capture(
                        &slot.descriptor.id,
                        slot.connection.generation,
                        &bucket.id,
                        bucket.title.as_deref(),
                        window,
                        slot.state_of(&key, window, now),
                    )
                })
            })
            .collect()
    }

    fn update_measurement(&mut self, now: Moment) {
        let Some(measurement) = self.measurement.as_mut().filter(|m| m.is_running()) else {
            return;
        };
        for row in &mut measurement.rows {
            let slot = self
                .slots
                .iter()
                .find(|slot| slot.descriptor.id == row.provider_id)
                .filter(|slot| slot.connection.enabled)
                .filter(|slot| slot.connection.generation == row.generation);
            let Some(slot) = slot else {
                row.invalidate(Incomparable::ConnectionChanged);
                continue;
            };
            let current = slot
                .windows()
                .find(|(_, _, key)| *key == row.window)
                .map(|(_, window, key)| (window, slot.state_of(&key, window, now)));
            row.update(current, now.utc);
        }
    }

    fn invalidate_measurement(&mut self, provider_id: &str, key: &WindowKey) {
        if let Some(measurement) = self.measurement.as_mut().filter(|m| m.is_running()) {
            for row in &mut measurement.rows {
                if row.provider_id == provider_id && row.window == *key {
                    row.invalidate(Incomparable::WentBackwards);
                }
            }
        }
    }

    // View ----------------------------------------------------------------------

    /// `revision` is assigned by the runtime when the view is published.
    pub fn view(&self, now: Moment) -> ViewState {
        let order = &self.preferences.provider_order;
        let mut slots: Vec<_> = self.slots.iter().collect();
        slots.sort_by_key(|slot| {
            order
                .iter()
                .position(|id| *id == slot.descriptor.id)
                .unwrap_or(usize::MAX)
        });
        ViewState {
            contract_version: CONTRACT_VERSION,
            revision: 0,
            preferences: self.preferences.clone(),
            preferences_version: self.preferences_version,
            locale: self.locale(),
            storage: self.storage,
            providers: slots
                .into_iter()
                .map(|slot| self.provider_view(slot, now))
                .collect(),
            measurement: self.measurement_view(now),
        }
    }

    fn provider_view(&self, slot: &Slot, now: Moment) -> ProviderView {
        let next_attempt = slot
            .next_reading(now, self.panel_visible)
            .map(|due| now.utc + due.saturating_sub(now.mono));
        ProviderView {
            descriptor: slot.descriptor.clone(),
            enabled: slot.connection.enabled,
            installed: slot.installed,
            status: slot.status(),
            operation: match (&slot.pending, slot.buckets.is_empty()) {
                _ if slot.signing_in => Operation::SigningIn,
                (None, _) => Operation::Idle,
                (Some(_), true) => Operation::Loading,
                (Some(_), false) => Operation::Refreshing,
            },
            issue: slot.failure.as_ref().map(|failure| Issue {
                code: failure.code,
                retries_automatically: !needs_user(failure.code),
                next_attempt_at: next_attempt
                    .and_then(|at| Timestamp::from_second(at.as_second()).ok()),
            }),
            buckets: slot
                .buckets
                .iter()
                .map(|bucket| BucketView {
                    id: bucket.id.clone(),
                    title: bucket.title.clone(),
                    plan: bucket.plan.clone(),
                    windows: bucket
                        .windows
                        .iter()
                        .map(|window| self.window_view(slot, bucket, window, now))
                        .collect(),
                })
                .collect(),
            last_attempt_at: slot.last_attempt.map(|moment| moment.utc),
            last_success_at: slot.last_success,
            can_refresh: slot.can_refresh(now),
        }
    }

    fn window_view(
        &self,
        slot: &Slot,
        bucket: &Bucket,
        window: &QuotaWindow,
        now: Moment,
    ) -> WindowView {
        let state = slot.state_of(&window.key(&bucket.id), window, now);
        let used = window
            .percent
            .used()
            .filter(|_| matches!(state, WindowState::Observed | WindowState::Stale));
        WindowView {
            slot: window.slot,
            duration_seconds: window.duration_seconds,
            state,
            used_percent: used,
            remaining_percent: used.map(|used| 100.0 - used),
            risk: used
                .filter(|_| state == WindowState::Observed)
                .map(|used| Risk::assess(used, self.preferences.thresholds)),
            reset_at: window.reset_at,
            observed_at: window.observed_at,
        }
    }

    fn measurement_view(&self, now: Moment) -> MeasurementView {
        let Some(measurement) = &self.measurement else {
            return MeasurementView {
                phase: MeasurementPhase::Idle,
                can_start: !self.measurable(now).is_empty(),
                started_at: None,
                elapsed_ms: 0,
                rows: Vec::new(),
            };
        };
        MeasurementView {
            phase: if measurement.is_running() {
                MeasurementPhase::Running
            } else {
                MeasurementPhase::Finished
            },
            can_start: !measurement.is_running() && !self.measurable(now).is_empty(),
            started_at: Some(measurement.started_at),
            elapsed_ms: measurement.elapsed(now.mono).as_millis() as u64,
            rows: measurement
                .rows
                .iter()
                .map(|row| {
                    let delta_points = row.delta();
                    MeasurementRowView {
                        provider_id: row.provider_id.clone(),
                        bucket_id: row.window.bucket_id.clone(),
                        bucket_title: row.bucket_title.clone(),
                        slot: row.window.slot,
                        duration_seconds: row.window.duration_seconds,
                        start_used_percent: row.start.used,
                        start_observed_at: row.start.observed_at,
                        end_used_percent: row.end.map(|end| end.used),
                        end_observed_at: row.end.map(|end| end.observed_at),
                        delta_points,
                        problem: row.problem,
                        local_stream: self
                            .slot(&row.provider_id)
                            .is_some_and(|slot| !slot.is_pull()),
                    }
                })
                .collect(),
        }
    }
}

pub fn new_connection(provider_id: &str) -> ConnectionRecord {
    ConnectionRecord {
        provider_id: provider_id.to_owned(),
        connection_id: uuid::Uuid::new_v4().to_string(),
        generation: 1,
        enabled: false,
    }
}
