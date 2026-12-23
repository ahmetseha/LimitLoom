//! Created on demand and destroyed on close, so it costs nothing in the background.

use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder, WindowEvent};

use super::surface::{self, SETTINGS, show_when_ready};
use crate::native_text;
use crate::state::AppState;

const SECTION_EVENT: &str = "open-section";

/// Sections that other parts of the app may link to.
#[derive(Debug, Clone, Copy, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Section {
    General,
    Connections,
}

pub fn title(app: &AppHandle) -> String {
    let language = app.state::<AppState>().runtime.state().locale.language;
    let settings = native_text::text(language, "window.settings");
    format!("{} · {settings}", env!("BRAND_NAME"))
}

/// Must not run on the main thread: creating a web view there can block on Windows.
pub fn open(app: &AppHandle, section: Section) {
    if app.get_webview_window(SETTINGS).is_some() {
        let _ = app.emit_to(SETTINGS, SECTION_EVENT, section);
    } else if create(app, section).is_err() {
        return;
    }
    show_when_ready(app, SETTINGS, show);
}

pub fn open_later(app: &AppHandle, section: Section) {
    let app = app.clone();
    std::thread::spawn(move || open(&app, section));
}

fn create(app: &AppHandle, section: Section) -> tauri::Result<()> {
    let name = match section {
        Section::General => "general",
        Section::Connections => "connections",
    };
    let url = format!("index.html?surface=settings&section={name}");
    let window = surface::testable(WebviewWindowBuilder::new(
        app,
        SETTINGS,
        WebviewUrl::App(url.into()),
    ))
    .title(title(app))
    .inner_size(760.0, 600.0)
    .min_inner_size(400.0, 360.0)
    .center()
    .visible(false)
    .build()?;
    surface::apply_theme(
        &window,
        app.state::<AppState>().runtime.state().preferences.theme,
    );
    let app = app.clone();
    window.on_window_event(move |event| {
        if matches!(event, WindowEvent::Destroyed) {
            app.state::<AppState>().surfaces.forget(SETTINGS);
        }
    });
    Ok(())
}

fn show(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(SETTINGS) {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}
