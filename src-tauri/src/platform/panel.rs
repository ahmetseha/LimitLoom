//! The tray panel: one long-lived window that is only shown and hidden.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use limitloom_core::application::placement::{Rect, place_panel};
use tauri::{
    AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindowBuilder,
    WindowEvent,
};

use super::surface::{self, PANEL, show_when_ready};
use crate::state::AppState;

const WIDTH: f64 = 384.0;
const INITIAL_HEIGHT: f64 = 320.0;
const VISIBILITY_EVENT: &str = "panel-visibility";
/// Pressing the tray icon takes focus from the panel, which hides it before the click
/// arrives. A press this soon after hiding therefore means "close".
const CLOSING_PRESS: Duration = Duration::from_millis(250);

pub struct PanelState {
    inner: Mutex<Inner>,
}

struct Inner {
    anchor: Option<Rect>,
    height: f64,
    visible: bool,
    hidden_at: Option<Instant>,
    press_closes: bool,
}

impl Default for PanelState {
    fn default() -> Self {
        Self {
            inner: Mutex::new(Inner {
                anchor: None,
                height: INITIAL_HEIGHT,
                visible: false,
                hidden_at: None,
                press_closes: false,
            }),
        }
    }
}

impl PanelState {
    fn with<R>(&self, change: impl FnOnce(&mut Inner) -> R) -> R {
        change(&mut self.inner.lock().unwrap_or_else(|error| error.into_inner()))
    }
}

pub fn create(app: &AppHandle) -> tauri::Result<()> {
    let window = surface::testable(WebviewWindowBuilder::new(
        app,
        PANEL,
        WebviewUrl::App("index.html?surface=panel".into()),
    ))
    .title(env!("BRAND_NAME"))
    .inner_size(WIDTH, INITIAL_HEIGHT)
    .decorations(false)
    // The system shadow of a fixed-size window comes with a visible light frame.
    .shadow(false)
    .resizable(false)
    .maximizable(false)
    .minimizable(false)
    .skip_taskbar(true)
    .always_on_top(true)
    .visible(false)
    .build()?;
    surface::apply_theme(
        &window,
        app.state::<AppState>().runtime.state().preferences.theme,
    );
    surface::round_corners(&window);
    let app = app.clone();
    window.on_window_event(move |event| match event {
        WindowEvent::Focused(false) => hide(&app),
        WindowEvent::CloseRequested { api, .. } => {
            api.prevent_close();
            hide(&app);
        }
        WindowEvent::ScaleFactorChanged { .. } => arrange(&app),
        _ => {}
    });
    Ok(())
}

pub fn tray_pressed(app: &AppHandle) {
    app.state::<AppState>().panel.with(|panel| {
        panel.press_closes = panel.visible
            || panel
                .hidden_at
                .is_some_and(|hidden| hidden.elapsed() < CLOSING_PRESS);
    });
}

pub fn tray_released(app: &AppHandle, icon: Rect) {
    let closes = app.state::<AppState>().panel.with(|panel| {
        panel.anchor = Some(icon);
        std::mem::take(&mut panel.press_closes)
    });
    if closes {
        hide(app);
    } else {
        open(app);
    }
}

pub fn open(app: &AppHandle) {
    show_when_ready(app, PANEL, show);
}

fn show(app: &AppHandle) {
    let Some(window) = app.get_webview_window(PANEL) else {
        return;
    };
    let state = app.state::<AppState>();
    let was_visible = state
        .panel
        .with(|panel| std::mem::replace(&mut panel.visible, true));
    arrange(app);
    let _ = window.show();
    let _ = window.set_focus();
    if !was_visible {
        announce(app, true);
    }
}

pub fn hide(app: &AppHandle) {
    let state = app.state::<AppState>();
    let was_visible = state.panel.with(|panel| {
        if panel.visible {
            panel.hidden_at = Some(Instant::now());
        }
        std::mem::replace(&mut panel.visible, false)
    });
    if !was_visible {
        return;
    }
    if let Some(window) = app.get_webview_window(PANEL) {
        let _ = window.hide();
    }
    announce(app, false);
}

/// The page stops its timers and the scheduler slows down while the panel is hidden.
fn announce(app: &AppHandle, visible: bool) {
    let _ = app.emit_to(PANEL, VISIBILITY_EVENT, visible);
    let runtime = &app.state::<AppState>().runtime;
    runtime.post(move |application| application.set_panel_visible(visible));
}

/// `height` is the natural height of the content in logical pixels.
pub fn resize(app: &AppHandle, height: f64) {
    if height.is_finite() && height > 0.0 {
        app.state::<AppState>()
            .panel
            .with(|panel| panel.height = height);
        arrange(app);
    }
}

fn arrange(app: &AppHandle) {
    let Some(window) = app.get_webview_window(PANEL) else {
        return;
    };
    let (anchor, height) = app
        .state::<AppState>()
        .panel
        .with(|panel| (panel.anchor, panel.height));
    let anchor = anchor.or_else(|| super::tray::icon_area(app));
    let monitors = app.available_monitors().unwrap_or_default();
    let on = |rect: Rect| {
        let (x, y) = (rect.x + rect.width / 2.0, rect.y + rect.height / 2.0);
        monitors.iter().find(|monitor| {
            let (position, size) = (monitor.position(), monitor.size());
            let (left, top) = (f64::from(position.x), f64::from(position.y));
            (left..left + f64::from(size.width)).contains(&x)
                && (top..top + f64::from(size.height)).contains(&y)
        })
    };
    // The remembered icon position may belong to a monitor that is gone.
    let primary = app.primary_monitor().ok().flatten();
    let Some(monitor) = anchor.and_then(on).or(primary.as_ref()) else {
        return;
    };
    let rect = |position: &PhysicalPosition<i32>, size: &PhysicalSize<u32>| Rect {
        x: f64::from(position.x),
        y: f64::from(position.y),
        width: f64::from(size.width),
        height: f64::from(size.height),
    };
    let area = monitor.work_area();
    let area = rect(&area.position, &area.size);
    let corner = Rect {
        x: area.right(),
        y: area.bottom(),
        width: 0.0,
        height: 0.0,
    };
    let place = place_panel(
        anchor.unwrap_or(corner),
        rect(monitor.position(), monitor.size()),
        area,
        monitor.scale_factor(),
        WIDTH,
        height,
    );
    let _ = window.set_size(PhysicalSize::new(place.width as u32, place.height as u32));
    // Windows adds an invisible border around the content of a window with a shadow.
    let border = match (window.inner_position(), window.outer_position()) {
        (Ok(inner), Ok(outer)) => (inner.x - outer.x, inner.y - outer.y),
        _ => (0, 0),
    };
    let _ = window.set_position(PhysicalPosition::new(
        place.x as i32 - border.0,
        place.y as i32 - border.1,
    ));
}
