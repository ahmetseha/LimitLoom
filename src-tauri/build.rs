use std::fs;

/// Commands become part of the permission system. A window can only call what its
/// capability file lists.
const COMMANDS: &[&str] = &[
    "get_state",
    "surface_ready",
    "refresh_all",
    "refresh_provider",
    "start_measurement",
    "finish_measurement",
    "dismiss_measurement",
    "resize_panel",
    "hide_panel",
    "open_settings",
    "save_preferences",
    "reset_preferences",
    "set_connection_enabled",
    "restart_connection",
    "sign_in",
    "cancel_sign_in",
    "detect_installations",
    "get_status_line_setup",
    "clear_local_data",
    "replace_storage",
    "get_autostart",
    "set_autostart",
    "get_app_info",
    "check_for_update",
    "install_update",
    "open_link",
    "show_panel",
];

fn main() {
    println!("cargo:rerun-if-changed=../src/brand.json");
    let brand = fs::read_to_string("../src/brand.json").expect("src/brand.json is readable");
    let brand: serde_json::Value = serde_json::from_str(&brand).expect("brand.json is valid");
    for (variable, pointer) in [
        ("BRAND_NAME", "/name"),
        ("BRAND_LINK_CODEX", "/links/codexDocs"),
        ("BRAND_LINK_CLAUDE", "/links/claudeStatusLineDocs"),
        ("BRAND_LINK_ANTIGRAVITY", "/links/antigravityCli"),
    ] {
        let value = brand.pointer(pointer).and_then(|value| value.as_str());
        println!("cargo:rustc-env={variable}={}", value.expect(pointer));
    }
    for variable in ["LIMITLOOM_UPDATE_ENDPOINT", "LIMITLOOM_UPDATE_PUBLIC_KEY"] {
        println!("cargo:rerun-if-env-changed={variable}");
    }
    let attributes = tauri_build::Attributes::new()
        .app_manifest(tauri_build::AppManifest::new().commands(COMMANDS));
    tauri_build::try_build(attributes).expect("Tauri build configuration is valid");
}
