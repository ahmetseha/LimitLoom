//! Runs the engine on one thread. All commands and source events pass through a single
//! queue, so there is one writer and no locking around application state.

use std::collections::HashMap;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use super::contract::*;
use super::engine::{Effect, Engine};
use super::ports::*;
use crate::domain::alerts::AlertPeriod;
use crate::domain::preferences::Preferences;
use crate::domain::quota::Risk;

/// Upper bound for sleeping. Lets the loop notice wall clock changes and resume from
/// standby without a dedicated system hook.
const LONGEST_SLEEP: Duration = Duration::from_secs(30);

type Task = Box<dyn FnOnce(&mut Application) + Send>;

enum Message {
    Run(Task),
    Source {
        provider_id: String,
        run: u64,
        event: SourceEvent,
    },
    Shutdown,
}

pub struct Setup {
    pub providers: Vec<Arc<dyn Provider>>,
    /// `Err` starts the app with defaults in read-only recovery.
    pub storage: Result<Box<dyn Storage>, StorageHealth>,
    pub clock: Arc<dyn Clock>,
    pub host: Box<dyn Host>,
    pub system_locale: String,
}

pub struct Runtime {
    queue: Sender<Message>,
    latest: Arc<Mutex<ViewState>>,
    thread: Mutex<Option<JoinHandle<()>>>,
}

impl Runtime {
    pub fn start(setup: Setup) -> Self {
        let (queue, inbox) = mpsc::channel();
        let application = Application::new(setup, queue.clone());
        let latest = application.latest.clone();
        let thread = thread::Builder::new()
            .name("limitloom-core".into())
            .spawn(move || application.run(&inbox))
            .expect("the core thread can be created at startup");
        Self {
            queue,
            latest,
            thread: Mutex::new(Some(thread)),
        }
    }

    pub fn state(&self) -> ViewState {
        self.latest
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// Runs a use case on the core thread and waits for its answer.
    pub fn call<R: Send + 'static>(
        &self,
        task: impl FnOnce(&mut Application) -> Result<R, AppErrorCode> + Send + 'static,
    ) -> Result<R, AppErrorCode> {
        let (answer, result) = mpsc::sync_channel(1);
        self.post(move |application| {
            let _ = answer.send(task(application));
        });
        result.recv().unwrap_or(Err(AppErrorCode::ShuttingDown))
    }

    pub fn post(&self, task: impl FnOnce(&mut Application) + Send + 'static) {
        let _ = self.queue.send(Message::Run(Box::new(task)));
    }

    /// Stops every source, waits for child processes and closes the database.
    pub fn shutdown(&self) {
        let _ = self.queue.send(Message::Shutdown);
        let thread = self
            .thread
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        if let Some(thread) = thread {
            let _ = thread.join();
        }
    }
}

pub struct Application {
    engine: Engine,
    providers: HashMap<String, Arc<dyn Provider>>,
    sources: HashMap<String, Box<dyn Source>>,
    sign_ins: HashMap<String, (u64, Box<dyn SignIn>)>,
    next_sign_in: u64,
    stopping: Vec<JoinHandle<()>>,
    storage: Option<Box<dyn Storage>>,
    saved_alerts: Vec<(AlertPeriod, Risk)>,
    clock: Arc<dyn Clock>,
    host: Box<dyn Host>,
    queue: Sender<Message>,
    latest: Arc<Mutex<ViewState>>,
}

impl Application {
    fn new(setup: Setup, queue: Sender<Message>) -> Self {
        let (storage, stored, health) = match setup.storage {
            Ok(mut storage) => match storage.load() {
                Ok(stored) => (Some(storage), stored, StorageHealth::Ok),
                Err(StorageFailed) => (None, StoredData::default(), StorageHealth::Damaged),
            },
            Err(health) => (None, StoredData::default(), health),
        };
        let descriptors = setup
            .providers
            .iter()
            .map(|provider| (provider.descriptor(), provider.is_installed()))
            .collect();
        let jitter = || f64::from(uuid::Uuid::new_v4().as_fields().0) / f64::from(u32::MAX);
        let engine = Engine::new(
            descriptors,
            stored,
            health,
            setup.system_locale,
            Box::new(jitter),
        );
        let mut view = engine.view(setup.clock.now());
        view.revision = 1;
        Self {
            saved_alerts: engine.persistent_alerts(),
            engine,
            providers: setup
                .providers
                .into_iter()
                .map(|provider| (provider.descriptor().id, provider))
                .collect(),
            sources: HashMap::new(),
            sign_ins: HashMap::new(),
            next_sign_in: 1,
            stopping: Vec::new(),
            storage,
            clock: setup.clock,
            host: setup.host,
            queue,
            latest: Arc::new(Mutex::new(view)),
        }
    }

    fn run(mut self, inbox: &Receiver<Message>) {
        loop {
            self.advance();
            let now = self.clock.now();
            let pause = self
                .engine
                .next_wakeup(now)
                .map_or(LONGEST_SLEEP, |due| due.saturating_sub(now.mono))
                .clamp(Duration::from_millis(1), LONGEST_SLEEP);
            match inbox.recv_timeout(pause) {
                Ok(Message::Run(task)) => task(&mut self),
                Ok(Message::Source {
                    provider_id,
                    run,
                    event,
                }) => {
                    let (now, zone) = (self.clock.now(), self.clock.time_zone());
                    let effects = self.engine.handle(&provider_id, run, event, now, &zone);
                    self.perform(effects);
                }
                Ok(Message::Shutdown) | Err(RecvTimeoutError::Disconnected) => break,
                Err(RecvTimeoutError::Timeout) => {}
            }
        }
        let running: Vec<_> = self.sources.drain().map(|(_, source)| source).collect();
        for source in running {
            self.stopping.extend(source.stop());
        }
        for (_, (_, sign_in)) in self.sign_ins.drain() {
            self.stopping.extend(sign_in.stop());
        }
        for handle in self.stopping.drain(..) {
            let _ = handle.join();
        }
    }

    fn advance(&mut self) {
        let now = self.clock.now();
        let mut effects = self.engine.tick(now);
        effects.extend(self.engine.flush_alerts(now, &self.clock.time_zone()));
        self.perform(effects);
        self.stopping.retain(|handle| !handle.is_finished());
        self.publish();
    }

    fn publish(&mut self) {
        let mut view = self.engine.view(self.clock.now());
        let mut latest = self.latest.lock().unwrap_or_else(PoisonError::into_inner);
        let elapsed = view.measurement.elapsed_ms;
        view.revision = latest.revision;
        view.measurement.elapsed_ms = latest.measurement.elapsed_ms;
        if *latest == view {
            return;
        }
        view.revision += 1;
        view.measurement.elapsed_ms = elapsed;
        *latest = view.clone();
        drop(latest);
        self.host.publish(&view);
    }

    fn perform(&mut self, effects: Vec<Effect>) {
        for effect in effects {
            match effect {
                Effect::Connect {
                    provider_id,
                    run,
                    generation,
                } => self.connect(&provider_id, run, generation),
                Effect::RequestReading { provider_id } => {
                    if let Some(source) = self.sources.get(&provider_id) {
                        source.request_reading();
                    }
                }
                Effect::Disconnect { provider_id } => self.disconnect(&provider_id),
                Effect::SaveConnection(record) => {
                    if let Some(storage) = &mut self.storage {
                        let _ = storage.save_connection(&record);
                    }
                }
                Effect::SaveAlerts => self.save_alerts(),
                Effect::Notify(items) => {
                    self.host.notify(&items, self.engine.locale().language);
                }
            }
        }
    }

    fn connect(&mut self, provider_id: &str, run: u64, generation: u64) {
        let Some(provider) = self.providers.get(provider_id) else {
            return;
        };
        let queue = self.queue.clone();
        let id = provider_id.to_owned();
        let events: EventSink = Arc::new(move |event| {
            let _ = queue.send(Message::Source {
                provider_id: id.clone(),
                run,
                event,
            });
        });
        let context = SourceContext {
            generation,
            language: self.engine.locale().language,
            events: events.clone(),
        };
        match provider.connect(context) {
            Ok(source) => {
                self.sources.insert(provider_id.to_owned(), source);
            }
            Err(failure) => events(SourceEvent::Failed(failure)),
        }
        self.engine
            .set_installed(provider_id, provider.is_installed());
    }

    fn disconnect(&mut self, provider_id: &str) {
        if let Some(source) = self.sources.remove(provider_id) {
            self.stopping.extend(source.stop());
        }
    }

    fn save_alerts(&mut self) {
        let alerts = self.engine.persistent_alerts();
        let unchanged = alerts.len() == self.saved_alerts.len()
            && alerts.iter().all(|entry| self.saved_alerts.contains(entry));
        if unchanged {
            return;
        }
        if let Some(storage) = &mut self.storage
            && storage.save_alerts(&alerts).is_ok()
        {
            self.saved_alerts = alerts;
        }
    }

    fn storage(&mut self) -> Result<&mut Box<dyn Storage>, AppErrorCode> {
        self.storage
            .as_mut()
            .ok_or(AppErrorCode::StorageUnavailable)
    }

    // Use cases -----------------------------------------------------------------

    pub fn save_preferences(
        &mut self,
        preferences: Preferences,
        expected_version: u64,
    ) -> Result<(), AppErrorCode> {
        if !preferences.is_valid() {
            return Err(AppErrorCode::InvalidInput);
        }
        if expected_version != self.engine.preferences_version() {
            return Err(AppErrorCode::Conflict);
        }
        let version = expected_version + 1;
        self.storage()?
            .save_preferences(&preferences, version)
            .map_err(|StorageFailed| AppErrorCode::SaveFailed)?;
        let language = self.engine.locale().language;
        self.engine
            .apply_preferences(preferences, version, self.clock.now());
        self.save_alerts();
        if self.engine.locale().language != language {
            self.localize_sources();
        }
        self.publish();
        Ok(())
    }

    /// Connections and the completed setup stay as they are.
    pub fn reset_preferences(&mut self) -> Result<(), AppErrorCode> {
        let defaults = Preferences {
            onboarding_completed: self.engine.preferences().onboarding_completed,
            ..Preferences::default()
        };
        self.save_preferences(defaults, self.engine.preferences_version())
    }

    fn localize_sources(&self) {
        let language = self.engine.locale().language;
        for (provider_id, generation) in self.engine.active_generations() {
            if let Some(provider) = self.providers.get(&provider_id) {
                provider.localize(generation, language);
            }
        }
    }

    pub fn set_connection_enabled(
        &mut self,
        provider_id: &str,
        enabled: bool,
    ) -> Result<(), AppErrorCode> {
        let record = self
            .engine
            .plan_connection(provider_id, enabled)
            .ok_or(AppErrorCode::UnknownProvider)?;
        let provider = self.providers.get(provider_id).cloned();
        if enabled {
            if !self.engine.is_enabled(provider_id) {
                self.replace_connection(record)?;
            }
            provider.map_or(Ok(()), |provider| provider.install())
        } else {
            // Consent ends first. A leftover entry then does nothing.
            self.replace_connection(record)?;
            provider.map_or(Ok(()), |provider| provider.uninstall())
        }
    }

    /// Runs the tool's own sign-in. Success starts the connection again.
    pub fn sign_in(&mut self, provider_id: &str) -> Result<(), AppErrorCode> {
        let provider = self
            .providers
            .get(provider_id)
            .cloned()
            .ok_or(AppErrorCode::UnknownProvider)?;
        self.engine.begin_sign_in(provider_id)?;
        let attempt = self.next_sign_in;
        self.next_sign_in += 1;
        let (queue, id) = (self.queue.clone(), provider_id.to_owned());
        let events: SignInSink = Arc::new(move |event| {
            let id = id.clone();
            let task: Task = Box::new(move |app| app.signed_in(&id, attempt, event));
            let _ = queue.send(Message::Run(task));
        });
        match provider.sign_in(events) {
            Ok(sign_in) => {
                self.sign_ins
                    .insert(provider_id.to_owned(), (attempt, sign_in));
            }
            Err(_) => self.engine.end_sign_in(provider_id, true),
        }
        self.publish();
        Ok(())
    }

    pub fn cancel_sign_in(&mut self, provider_id: &str) {
        self.stop_sign_in(provider_id);
        self.engine.end_sign_in(provider_id, false);
        self.publish();
    }

    fn stop_sign_in(&mut self, provider_id: &str) {
        if let Some((_, sign_in)) = self.sign_ins.remove(provider_id) {
            self.stopping.extend(sign_in.stop());
        }
    }

    fn signed_in(&mut self, provider_id: &str, attempt: u64, event: SignInEvent) {
        let current = self.sign_ins.get(provider_id).map(|(id, _)| *id);
        if current != Some(attempt) {
            return;
        }
        let failed = match event {
            SignInEvent::OpenBrowser(url) => !self.host.open_browser(&url),
            SignInEvent::Finished { success } => {
                !success || self.restart_connection(provider_id).is_err()
            }
        };
        if failed {
            self.stop_sign_in(provider_id);
            self.engine.end_sign_in(provider_id, true);
        }
    }

    /// Starts over without the previous reading, for example after a profile switch.
    pub fn restart_connection(&mut self, provider_id: &str) -> Result<(), AppErrorCode> {
        let mut record = self
            .engine
            .plan_connection(provider_id, true)
            .ok_or(AppErrorCode::UnknownProvider)?;
        record.generation += 1;
        self.replace_connection(record)
    }

    fn replace_connection(&mut self, record: ConnectionRecord) -> Result<(), AppErrorCode> {
        self.stop_sign_in(&record.provider_id);
        self.engine.end_sign_in(&record.provider_id, false);
        if let Some(provider) = self.providers.get(&record.provider_id) {
            provider.revoke()?;
        }
        self.storage()?
            .save_connection(&record)
            .map_err(|StorageFailed| AppErrorCode::SaveFailed)?;
        let effects = self.engine.apply_connection(record, self.clock.now());
        self.perform(effects);
        self.publish();
        Ok(())
    }

    pub fn refresh(&mut self, provider_id: &str) -> Result<(), AppErrorCode> {
        let effects = self.engine.refresh(provider_id, self.clock.now())?;
        self.perform(effects);
        self.publish();
        Ok(())
    }

    /// Refreshes whatever is currently allowed to refresh.
    pub fn refresh_all(&mut self) {
        for (provider_id, _) in self.engine.active_generations() {
            let _ = self.refresh(&provider_id);
        }
    }

    pub fn set_panel_visible(&mut self, visible: bool) {
        let effects = self.engine.set_panel_visible(visible, self.clock.now());
        self.perform(effects);
    }

    pub fn detect_installations(&mut self) {
        for (id, provider) in &self.providers {
            self.engine.set_installed(id, provider.is_installed());
        }
        self.publish();
    }

    pub fn status_line_setup(&self, provider_id: &str) -> Result<StatusLineSetup, AppErrorCode> {
        self.providers
            .get(provider_id)
            .and_then(|provider| provider.status_line_setup())
            .ok_or(AppErrorCode::UnknownProvider)
    }

    pub fn start_measurement(&mut self) -> Result<(), AppErrorCode> {
        self.engine.start_measurement(self.clock.now())?;
        self.publish();
        Ok(())
    }

    pub fn finish_measurement(&mut self) {
        self.engine.finish_measurement(self.clock.now());
        self.publish();
    }

    pub fn dismiss_measurement(&mut self) {
        self.engine.dismiss_measurement();
        self.publish();
    }

    /// Removes everything the app stored and returns to the first-run state. Sources are
    /// stopped first and later events are discarded, so nothing can be written back.
    pub fn clear_local_data(&mut self) -> Result<(), AppErrorCode> {
        self.storage()?;
        for provider in self.providers.values() {
            provider.revoke()?;
        }
        let running: Vec<_> = self.sources.keys().cloned().collect();
        for provider_id in running {
            self.disconnect(&provider_id);
        }
        let signing_in: Vec<_> = self.sign_ins.keys().cloned().collect();
        for provider_id in signing_in {
            self.stop_sign_in(&provider_id);
        }
        self.storage()?
            .clear()
            .map_err(|StorageFailed| AppErrorCode::SaveFailed)?;
        self.start_over();
        for provider in self.providers.values() {
            provider.uninstall()?;
        }
        Ok(())
    }

    /// Continues with an empty database after the user confirmed the recovery reset.
    pub fn adopt_storage(&mut self, storage: Box<dyn Storage>) -> Result<(), AppErrorCode> {
        if self.storage.is_some() {
            return Err(AppErrorCode::NotAllowed);
        }
        self.storage = Some(storage);
        self.start_over();
        Ok(())
    }

    fn start_over(&mut self) {
        self.engine.reset();
        self.saved_alerts.clear();
        self.publish();
    }
}
