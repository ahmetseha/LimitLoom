//! Commands for the two windows. Capabilities restrict them once, and every command
//! checks its caller again.

use limitloom_core::adapters::storage::SqliteStorage;
use limitloom_core::application::contract::*;
use limitloom_core::domain::preferences::Preferences;
use tauri::{AppHandle, State, WebviewWindow};
use tauri_plugin_opener::OpenerExt;

use crate::platform::settings_window::{self, Section};
use crate::platform::surface::{PANEL, SETTINGS};
use crate::platform::{autostart, panel, updates};
use crate::state::AppState;

type Answer<T = ()> = Result<T, AppError>;

fn only(window: &WebviewWindow, label: &str) -> Answer {
    if window.label() == label {
        Ok(())
    } else {
        Err(AppErrorCode::NotAllowed.into())
    }
}

// Both windows --------------------------------------------------------------------

#[tauri::command(async)]
pub fn get_state(state: State<AppState>) -> ViewState {
    state.runtime.state()
}

#[tauri::command(async)]
pub fn surface_ready(window: WebviewWindow, app: AppHandle, state: State<AppState>) {
    if state.surfaces.mark_ready(window.label()) {
        match window.label() {
            PANEL => panel::open(&app),
            _ => {
                let _ = window.show();
                let _ = window.set_focus();
            }
        }
    }
}

// Panel ---------------------------------------------------------------------------

#[tauri::command(async)]
pub fn refresh_all(window: WebviewWindow, state: State<AppState>) -> Answer {
    only(&window, PANEL)?;
    state.runtime.post(|app| app.refresh_all());
    Ok(())
}

#[tauri::command(async)]
pub fn refresh_provider(
    window: WebviewWindow,
    state: State<AppState>,
    provider_id: String,
) -> Answer {
    only(&window, PANEL)?;
    Ok(state.runtime.call(move |app| app.refresh(&provider_id))?)
}

#[tauri::command(async)]
pub fn start_measurement(window: WebviewWindow, state: State<AppState>) -> Answer {
    only(&window, PANEL)?;
    Ok(state.runtime.call(|app| app.start_measurement())?)
}

#[tauri::command(async)]
pub fn finish_measurement(window: WebviewWindow, state: State<AppState>) -> Answer {
    only(&window, PANEL)?;
    state.runtime.post(|app| app.finish_measurement());
    Ok(())
}

#[tauri::command(async)]
pub fn dismiss_measurement(window: WebviewWindow, state: State<AppState>) -> Answer {
    only(&window, PANEL)?;
    state.runtime.post(|app| app.dismiss_measurement());
    Ok(())
}

#[tauri::command(async)]
pub fn resize_panel(window: WebviewWindow, app: AppHandle, height: f64) -> Answer {
    only(&window, PANEL)?;
    panel::resize(&app, height);
    Ok(())
}

#[tauri::command(async)]
pub fn hide_panel(window: WebviewWindow, app: AppHandle) -> Answer {
    only(&window, PANEL)?;
    panel::hide(&app);
    Ok(())
}

#[tauri::command(async)]
pub fn open_settings(window: WebviewWindow, app: AppHandle, section: Section) -> Answer {
    only(&window, PANEL)?;
    panel::hide(&app);
    settings_window::open(&app, section);
    Ok(())
}

// Settings ------------------------------------------------------------------------

#[tauri::command(async)]
pub fn save_preferences(
    window: WebviewWindow,
    state: State<AppState>,
    preferences: Preferences,
    expected_version: u64,
) -> Answer {
    only(&window, SETTINGS)?;
    Ok(state
        .runtime
        .call(move |app| app.save_preferences(preferences, expected_version))?)
}

#[tauri::command(async)]
pub fn reset_preferences(window: WebviewWindow, state: State<AppState>) -> Answer {
    only(&window, SETTINGS)?;
    Ok(state.runtime.call(|app| app.reset_preferences())?)
}

#[tauri::command(async)]
pub fn set_connection_enabled(
    window: WebviewWindow,
    state: State<AppState>,
    provider_id: String,
    enabled: bool,
) -> Answer {
    only(&window, SETTINGS)?;
    Ok(state
        .runtime
        .call(move |app| app.set_connection_enabled(&provider_id, enabled))?)
}

#[tauri::command(async)]
pub fn restart_connection(
    window: WebviewWindow,
    state: State<AppState>,
    provider_id: String,
) -> Answer {
    only(&window, SETTINGS)?;
    Ok(state
        .runtime
        .call(move |app| app.restart_connection(&provider_id))?)
}

#[tauri::command(async)]
pub fn sign_in(window: WebviewWindow, state: State<AppState>, provider_id: String) -> Answer {
    only(&window, SETTINGS)?;
    Ok(state.runtime.call(move |app| app.sign_in(&provider_id))?)
}

#[tauri::command(async)]
pub fn cancel_sign_in(
    window: WebviewWindow,
    state: State<AppState>,
    provider_id: String,
) -> Answer {
    only(&window, SETTINGS)?;
    state
        .runtime
        .post(move |app| app.cancel_sign_in(&provider_id));
    Ok(())
}

#[tauri::command(async)]
pub fn detect_installations(window: WebviewWindow, state: State<AppState>) -> Answer {
    only(&window, SETTINGS)?;
    state.runtime.post(|app| app.detect_installations());
    Ok(())
}

#[tauri::command(async)]
pub fn get_status_line_setup(
    window: WebviewWindow,
    state: State<AppState>,
    provider_id: String,
) -> Answer<StatusLineSetup> {
    only(&window, SETTINGS)?;
    Ok(state
        .runtime
        .call(move |app| app.status_line_setup(&provider_id))?)
}

/// Preferences, connections, readings and databases that were set aside. The login entry
/// is a system setting and is switched off as well.
#[tauri::command(async)]
pub fn clear_local_data(window: WebviewWindow, app: AppHandle, state: State<AppState>) -> Answer {
    only(&window, SETTINGS)?;
    state.runtime.call(|app| app.clear_local_data())?;
    SqliteStorage::remove_unusable_copies(&state.app_data).map_err(|_| AppErrorCode::SaveFailed)?;
    autostart::set_enabled(&app, false)?;
    Ok(())
}

/// Recovery only: refused while the current database works.
#[tauri::command(async)]
pub fn replace_storage(window: WebviewWindow, state: State<AppState>) -> Answer {
    only(&window, SETTINGS)?;
    if state.runtime.state().storage == StorageHealth::Ok {
        return Err(AppErrorCode::NotAllowed.into());
    }
    let storage = SqliteStorage::replace_unusable(&state.app_data)
        .map_err(|_| AppErrorCode::StorageUnavailable)?;
    Ok(state
        .runtime
        .call(move |app| app.adopt_storage(Box::new(storage)))?)
}

#[tauri::command(async)]
pub fn get_autostart(window: WebviewWindow, app: AppHandle) -> Answer<bool> {
    only(&window, SETTINGS)?;
    Ok(autostart::is_enabled(&app)?)
}

#[tauri::command(async)]
pub fn set_autostart(window: WebviewWindow, app: AppHandle, enabled: bool) -> Answer<bool> {
    only(&window, SETTINGS)?;
    Ok(autostart::set_enabled(&app, enabled)?)
}

#[tauri::command(async)]
pub fn get_app_info(window: WebviewWindow, app: AppHandle) -> Answer<AppInfo> {
    only(&window, SETTINGS)?;
    Ok(AppInfo {
        version: app.package_info().version.to_string(),
        updates_configured: updates::is_configured(),
    })
}

#[tauri::command]
pub async fn check_for_update(window: WebviewWindow, app: AppHandle) -> Answer<UpdateStatus> {
    only(&window, SETTINGS)?;
    Ok(updates::check(&app).await?)
}

#[tauri::command]
pub async fn install_update(window: WebviewWindow, app: AppHandle) -> Answer {
    only(&window, SETTINGS)?;
    Ok(updates::install(&app).await?)
}

/// The page chooses a topic. It cannot supply an address.
#[derive(Debug, Clone, Copy, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Link {
    CodexDocs,
    ClaudeStatusLineDocs,
    AntigravityCli,
}

#[tauri::command(async)]
pub fn open_link(window: WebviewWindow, app: AppHandle, link: Link) -> Answer {
    only(&window, SETTINGS)?;
    let url = match link {
        Link::CodexDocs => env!("BRAND_LINK_CODEX"),
        Link::ClaudeStatusLineDocs => env!("BRAND_LINK_CLAUDE"),
        Link::AntigravityCli => env!("BRAND_LINK_ANTIGRAVITY"),
    };
    app.opener()
        .open_url(url, None::<&str>)
        .map_err(|_| AppErrorCode::SystemRefused)?;
    Ok(())
}

#[tauri::command(async)]
pub fn show_panel(window: WebviewWindow, app: AppHandle) -> Answer {
    only(&window, SETTINGS)?;
    panel::open(&app);
    Ok(())
}
