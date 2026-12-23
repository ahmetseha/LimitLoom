use limitloom_core::application::contract::{Language, ViewState};
use limitloom_core::application::placement::Rect;
use limitloom_core::domain::quota::Risk;
use tauri::image::Image;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, Wry};

use super::panel;
use super::settings_window::{self, Section};
use crate::native_text::text;
use crate::state::AppState;

const ID: &str = "main";

macro_rules! icon {
    ($name:literal) => {
        [
            (
                16,
                include_bytes!(concat!("../../icons/tray/", $name, "-16.png")).as_slice(),
            ),
            (
                20,
                include_bytes!(concat!("../../icons/tray/", $name, "-20.png")).as_slice(),
            ),
            (
                24,
                include_bytes!(concat!("../../icons/tray/", $name, "-24.png")).as_slice(),
            ),
            (
                32,
                include_bytes!(concat!("../../icons/tray/", $name, "-32.png")).as_slice(),
            ),
            (
                48,
                include_bytes!(concat!("../../icons/tray/", $name, "-48.png")).as_slice(),
            ),
        ]
    };
}

/// Everything that is visible in the tray. Equal values need no update.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Appearance {
    language: Language,
    level: Level,
    light_taskbar: bool,
    can_refresh: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Level {
    Normal,
    Low,
    Critical,
}

impl Appearance {
    pub fn of(state: &ViewState) -> Self {
        let worst = state
            .providers
            .iter()
            .flat_map(|provider| &provider.buckets)
            .flat_map(|bucket| &bucket.windows)
            .filter_map(|window| window.risk)
            .max();
        Self {
            language: state.locale.language,
            level: match worst {
                Some(Risk::Critical | Risk::Exhausted) => Level::Critical,
                Some(Risk::Low) => Level::Low,
                _ => Level::Normal,
            },
            light_taskbar: taskbar_is_light(),
            can_refresh: state.providers.iter().any(|provider| provider.can_refresh),
        }
    }
}

pub fn create(app: &AppHandle) -> tauri::Result<Appearance> {
    let appearance = Appearance::of(&app.state::<AppState>().runtime.state());
    TrayIconBuilder::with_id(ID)
        .icon(image(app, appearance)?)
        .tooltip(env!("BRAND_NAME"))
        .menu(&menu(app, appearance)?)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "open" => panel::open(app),
            "refresh" => app
                .state::<AppState>()
                .runtime
                .post(|application| application.refresh_all()),
            "settings" => settings_window::open_later(app, Section::General),
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state,
                rect,
                ..
            } = event
            else {
                return;
            };
            match button_state {
                MouseButtonState::Down => panel::tray_pressed(tray.app_handle()),
                MouseButtonState::Up => {
                    panel::tray_released(tray.app_handle(), physical(rect));
                }
            }
        })
        .build(app)?;
    Ok(appearance)
}

/// Where Windows currently shows the icon, if it knows.
pub fn icon_area(app: &AppHandle) -> Option<Rect> {
    app.tray_by_id(ID)?.rect().ok().flatten().map(physical)
}

fn physical(rect: tauri::Rect) -> Rect {
    let position = rect.position.to_physical::<f64>(1.0);
    let size = rect.size.to_physical::<f64>(1.0);
    Rect {
        x: position.x,
        y: position.y,
        width: size.width,
        height: size.height,
    }
}

/// Runs on the main thread. Rebuilds only what changed.
pub fn update(app: &AppHandle, old: Appearance, new: Appearance) -> tauri::Result<()> {
    let Some(tray) = app.tray_by_id(ID) else {
        return Ok(());
    };
    if (old.level, old.light_taskbar) != (new.level, new.light_taskbar) {
        tray.set_icon(Some(image(app, new)?))?;
    }
    if (old.language, old.can_refresh) != (new.language, new.can_refresh) {
        tray.set_menu(Some(menu(app, new)?))?;
    }
    Ok(())
}

fn menu(app: &AppHandle, appearance: Appearance) -> tauri::Result<Menu<Wry>> {
    let language = appearance.language;
    let item = |id: &str, key: &str, enabled: bool| {
        MenuItem::with_id(app, id, text(language, key), enabled, None::<&str>)
    };
    let refresh = if appearance.can_refresh {
        "tray.refresh"
    } else {
        "tray.refreshUnavailable"
    };
    Menu::with_items(
        app,
        &[
            &item("open", "tray.open", true)?,
            &item("refresh", refresh, appearance.can_refresh)?,
            &item("settings", "tray.settings", true)?,
            &PredefinedMenuItem::separator(app)?,
            &item("quit", "tray.quit", true)?,
        ],
    )
}

fn image(app: &AppHandle, appearance: Appearance) -> tauri::Result<Image<'static>> {
    let variants = match (appearance.level, appearance.light_taskbar) {
        (Level::Normal, false) => icon!("normal-dark"),
        (Level::Normal, true) => icon!("normal-light"),
        (Level::Low, false) => icon!("low-dark"),
        (Level::Low, true) => icon!("low-light"),
        (Level::Critical, false) => icon!("critical-dark"),
        (Level::Critical, true) => icon!("critical-light"),
    };
    let scale = app
        .primary_monitor()
        .ok()
        .flatten()
        .map_or(1.0, |monitor| monitor.scale_factor());
    let wanted = (16.0 * scale).round() as u32;
    let (_, bytes) = variants
        .iter()
        .find(|(size, _)| *size >= wanted)
        .unwrap_or(&variants[variants.len() - 1]);
    Image::from_bytes(bytes)
}

/// The taskbar has its own light and dark mode, independent of the app mode.
#[cfg(windows)]
fn taskbar_is_light() -> bool {
    use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};
    use windows::core::w;

    let mut value = 0u32;
    let mut size = size_of::<u32>() as u32;
    // SAFETY: the buffer and its size describe one live u32.
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize"),
            w!("SystemUsesLightTheme"),
            RRF_RT_REG_DWORD,
            None,
            Some((&raw mut value).cast()),
            Some(&raw mut size),
        )
    };
    status.is_ok() && value == 1
}

#[cfg(not(windows))]
fn taskbar_is_light() -> bool {
    false
}
