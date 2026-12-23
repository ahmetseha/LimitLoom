use limitloom_core::application::contract::AppErrorCode;
use tauri::AppHandle;
use tauri_plugin_autostart::ManagerExt;

/// Passed by the login entry. Such a start stays in the tray.
pub const ARGUMENT: &str = "--autostart";

pub fn is_enabled(app: &AppHandle) -> Result<bool, AppErrorCode> {
    app.autolaunch()
        .is_enabled()
        .map_err(|_| AppErrorCode::SystemRefused)
}

/// Returns what the system really stored, not what was asked for.
pub fn set_enabled(app: &AppHandle, enabled: bool) -> Result<bool, AppErrorCode> {
    let manager = app.autolaunch();
    if is_enabled(app)? != enabled {
        let changed = if enabled {
            manager.enable()
        } else {
            manager.disable()
        };
        changed.map_err(|_| AppErrorCode::SystemRefused)?;
    }
    is_enabled(app)
}
