//! Windows stay hidden until their first themed and translated frame is ready.

use std::collections::HashSet;
use std::sync::Mutex;
use std::thread;
use std::time::Duration;

use tauri::utils::config::Color;
use tauri::{AppHandle, Manager, Theme, WebviewWindow, WebviewWindowBuilder};

use crate::state::AppState;
use limitloom_core::domain::preferences::ThemePreference;

pub const PANEL: &str = "panel";
pub const SETTINGS: &str = "settings";

/// If the page never reports back, the window opens anyway and shows its built-in
/// error text instead of staying invisible forever.
const READY_TIMEOUT: Duration = Duration::from_secs(5);

/// Must equal `--color-canvas` in tokens.css (`npm run check`).
const BLACK_CANVAS: Color = Color(0x08, 0x09, 0x0A, 0xFF);
const LIGHT_CANVAS: Color = Color(0xF3, 0xF5, 0xF5, 0xFF);

#[derive(Default)]
pub struct Surfaces {
    ready: Mutex<HashSet<String>>,
    requested: Mutex<HashSet<String>>,
}

impl Surfaces {
    fn set(list: &Mutex<HashSet<String>>, label: &str, present: bool) -> bool {
        let mut list = list.lock().unwrap_or_else(|error| error.into_inner());
        if present {
            list.insert(label.to_owned())
        } else {
            list.remove(label)
        }
    }

    pub fn is_ready(&self, label: &str) -> bool {
        self.ready
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .contains(label)
    }

    /// Returns true if the window was waiting to be shown.
    pub fn mark_ready(&self, label: &str) -> bool {
        Self::set(&self.ready, label, true);
        Self::set(&self.requested, label, false)
    }

    pub fn forget(&self, label: &str) {
        Self::set(&self.ready, label, false);
        Self::set(&self.requested, label, false);
    }

    pub fn request(&self, label: &str) {
        Self::set(&self.requested, label, true);
    }

    fn is_requested(&self, label: &str) -> bool {
        self.requested
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .contains(label)
    }
}

/// Runs `show` now if the page is ready, otherwise as soon as it is.
pub fn show_when_ready(app: &AppHandle, label: &'static str, show: fn(&AppHandle)) {
    let surfaces = &app.state::<AppState>().surfaces;
    if surfaces.is_ready(label) {
        show(app);
        return;
    }
    surfaces.request(label);
    let app = app.clone();
    thread::spawn(move || {
        thread::sleep(READY_TIMEOUT);
        let surfaces = &app.state::<AppState>().surfaces;
        if surfaces.is_requested(label) {
            surfaces.mark_ready(label);
            show(&app);
        }
    });
}

/// Debug builds can expose the pages to a local test driver. Release builds cannot.
pub fn testable<'a>(
    builder: WebviewWindowBuilder<'a, tauri::Wry, AppHandle>,
) -> WebviewWindowBuilder<'a, tauri::Wry, AppHandle> {
    #[cfg(debug_assertions)]
    if let Ok(port) = std::env::var("LIMITLOOM_TEST_PORT") {
        return builder.additional_browser_args(&format!("--remote-debugging-port={port}"));
    }
    builder
}

/// Title bar and the color behind the page follow the preference, not only the page.
pub fn apply_theme(window: &WebviewWindow, preference: ThemePreference) {
    let theme = match preference {
        ThemePreference::System => None,
        ThemePreference::Black => Some(Theme::Dark),
        ThemePreference::Light => Some(Theme::Light),
    };
    let _ = window.set_theme(theme);
    let effective = theme.or_else(|| window.theme().ok());
    let color = if effective == Some(Theme::Light) {
        LIGHT_CANVAS
    } else {
        BLACK_CANVAS
    };
    let _ = window.set_background_color(Some(color));
}

/// Windows 11 rounds the window and gives it the shadow of a menu. Windows 10 keeps
/// square corners.
pub fn round_corners(window: &WebviewWindow) {
    #[cfg(windows)]
    if let Ok(handle) = window.hwnd() {
        use windows::Win32::Foundation::HWND;
        use windows::Win32::Graphics::Dwm::{
            DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND, DwmSetWindowAttribute,
        };
        let corners = DWMWCP_ROUND;
        // SAFETY: the window exists, and the pointer refers to a live value of the size
        // that is passed along.
        let _ = unsafe {
            DwmSetWindowAttribute(
                HWND(handle.0),
                DWMWA_WINDOW_CORNER_PREFERENCE,
                (&raw const corners).cast(),
                size_of_val(&corners) as u32,
            )
        };
    }
    #[cfg(not(windows))]
    let _ = window;
}
