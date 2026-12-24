//! Composition root of the desktop app.

mod ipc;
mod native_text;
mod platform;
mod state;

use std::sync::Arc;

use limitloom_core::adapters::claude;
use limitloom_core::adapters::clock::SystemClock;
use limitloom_core::adapters::providers;
use limitloom_core::adapters::storage::SqliteStorage;
use limitloom_core::application::ports::Storage;
use limitloom_core::application::runtime::{Runtime, Setup};
use platform::host::{DesktopHost, Shown};
use platform::settings_window::Section;
use platform::{autostart, panel, settings_window, tray, updates};
use state::AppState;
use tauri::{AppHandle, Manager, RunEvent, WindowEvent};

pub fn run() {
    // Must stay the first plugin: a second start only wakes up the first one.
    let builder = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            open_main_surface(app);
        }))
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(
            tauri_plugin_autostart::Builder::new()
                .arg(autostart::ARGUMENT)
                .app_name(env!("CARGO_PKG_NAME"))
                .build(),
        );
    let app = updates::register(builder)
        .manage(Shown::default())
        .invoke_handler(tauri::generate_handler![
            ipc::get_state,
            ipc::surface_ready,
            ipc::refresh_all,
            ipc::refresh_provider,
            ipc::start_measurement,
            ipc::finish_measurement,
            ipc::dismiss_measurement,
            ipc::resize_panel,
            ipc::hide_panel,
            ipc::open_settings,
            ipc::save_preferences,
            ipc::reset_preferences,
            ipc::set_connection_enabled,
            ipc::restart_connection,
            ipc::sign_in,
            ipc::cancel_sign_in,
            ipc::detect_installations,
            ipc::get_status_line_setup,
            ipc::clear_local_data,
            ipc::replace_storage,
            ipc::get_autostart,
            ipc::set_autostart,
            ipc::get_app_info,
            ipc::check_for_update,
            ipc::install_update,
            ipc::open_link,
            ipc::show_panel,
        ])
        .setup(|app| {
            setup(app.handle())?;
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("the app starts");

    app.run(|app, event| match event {
        // Closing the last window does not end a tray app.
        RunEvent::ExitRequested {
            api, code: None, ..
        } => api.prevent_exit(),
        RunEvent::WindowEvent {
            event: WindowEvent::ThemeChanged(_),
            ..
        } => {
            let state = app.state::<AppState>().runtime.state();
            platform::host::refresh_tray(app, &state);
        }
        RunEvent::Exit => app.state::<AppState>().runtime.shutdown(),
        _ => {}
    });
}

fn setup(app: &AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    let app_data = app.path().app_local_data_dir()?;
    let helper = std::env::current_exe()?.with_file_name(claude::HELPER);
    let runtime = Runtime::start(Setup {
        providers: providers(&app_data, helper, native_text::terminal_lines),
        storage: SqliteStorage::open(&app_data)
            .map(|storage| Box::new(storage) as Box<dyn Storage>),
        clock: Arc::new(SystemClock::default()),
        host: Box::new(DesktopHost(app.clone())),
        system_locale: sys_locale::get_locale().unwrap_or_default(),
    });
    app.manage(AppState {
        runtime,
        surfaces: Default::default(),
        panel: Default::default(),
        app_data,
    });
    let appearance = tray::create(app)?;
    *app.state::<Shown>()
        .tray
        .lock()
        .unwrap_or_else(|error| error.into_inner()) = Some(appearance);
    panel::create(app)?;

    let started_at_login = std::env::args().any(|argument| argument == autostart::ARGUMENT);
    if !started_at_login {
        open_main_surface(app);
    }
    Ok(())
}

/// Problems and the first run need a window that explains them. Otherwise the panel.
fn open_main_surface(app: &AppHandle) {
    let state = app.state::<AppState>().runtime.state();
    if state.preferences.onboarding_completed {
        panel::open(app);
    } else {
        settings_window::open_later(app, Section::General);
    }
}
