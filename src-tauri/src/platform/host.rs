//! Forwards application output to windows, tray and notifications. Called on the core
//! thread, so it must never wait for the main thread.

use std::sync::Mutex;

use limitloom_core::application::contract::{EffectiveLocale, Language, ViewState};
use limitloom_core::application::ports::{AlertItem, Host};
use limitloom_core::domain::preferences::ThemePreference;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_notification::NotificationExt;
use tauri_plugin_opener::OpenerExt;

use super::settings_window;
use super::surface::{self, PANEL, SETTINGS};
use super::tray::{self, Appearance};
use crate::native_text;

const STATE_EVENT: &str = "state-changed";
const MAX_ALERT_LINES: usize = 4;

/// What the native parts showed last. Only touched on the main thread.
#[derive(Default)]
pub struct Shown {
    pub tray: Mutex<Option<Appearance>>,
    window: Mutex<Option<(ThemePreference, EffectiveLocale)>>,
}

pub struct DesktopHost(pub AppHandle);

impl Host for DesktopHost {
    fn publish(&self, state: &ViewState) {
        let _ = self.0.emit(STATE_EVENT, state);
        let (app, state) = (self.0.clone(), state.clone());
        let _ = self.0.run_on_main_thread(move || {
            refresh_tray(&app, &state);
            refresh_windows(&app, &state);
        });
    }

    fn notify(&self, alerts: &[AlertItem], language: Language) {
        let body: Vec<_> = alerts
            .iter()
            .take(MAX_ALERT_LINES)
            .map(|alert| native_text::alert(language, alert))
            .collect();
        // Windows may refuse notifications. The panel shows the same facts.
        let _ = self
            .0
            .notification()
            .builder()
            .title(env!("BRAND_NAME"))
            .body(body.join("\n"))
            .show();
    }

    fn open_browser(&self, url: &str) -> bool {
        self.0.opener().open_url(url, None::<&str>).is_ok()
    }
}

pub fn refresh_tray(app: &AppHandle, state: &ViewState) {
    let shown = app.state::<Shown>();
    let mut tray = shown.tray.lock().unwrap_or_else(|error| error.into_inner());
    let new = Appearance::of(state);
    if let Some(old) = *tray
        && old != new
        && tray::update(app, old, new).is_ok()
    {
        *tray = Some(new);
    }
}

fn refresh_windows(app: &AppHandle, state: &ViewState) {
    let shown = app.state::<Shown>();
    let mut window = shown
        .window
        .lock()
        .unwrap_or_else(|error| error.into_inner());
    let new = (state.preferences.theme, state.locale.clone());
    if window.as_ref() == Some(&new) {
        return;
    }
    for label in [PANEL, SETTINGS] {
        if let Some(window) = app.get_webview_window(label) {
            surface::apply_theme(&window, new.0);
        }
    }
    if let Some(settings) = app.get_webview_window(SETTINGS) {
        let _ = settings.set_title(&settings_window::title(app));
    }
    *window = Some(new);
}
