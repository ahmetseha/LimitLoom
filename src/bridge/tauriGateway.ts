import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { Gateway, SectionLink, Unsubscribe } from "./gateway";

function subscribe<T>(event: string, listener: (payload: T) => void): Promise<Unsubscribe> {
  return listen<T>(event, ({ payload }) => listener(payload));
}

export function createTauriGateway(query: URLSearchParams): Gateway {
  return {
    surface: query.get("surface") === "settings" ? "settings" : "panel",
    initialSection: query.get("section") === "connections" ? "connections" : "general",

    getState: () => invoke("get_state"),
    onState: (listener) => subscribe("state-changed", listener),
    onPanelVisibility: (listener) => subscribe("panel-visibility", listener),
    onOpenSection: (listener) => subscribe<SectionLink>("open-section", listener),
    surfaceReady: () => invoke("surface_ready"),

    refreshAll: () => invoke("refresh_all"),
    refreshProvider: (providerId) => invoke("refresh_provider", { providerId }),
    startMeasurement: () => invoke("start_measurement"),
    finishMeasurement: () => invoke("finish_measurement"),
    dismissMeasurement: () => invoke("dismiss_measurement"),
    resizePanel: (height) => invoke("resize_panel", { height }),
    hidePanel: () => invoke("hide_panel"),
    openSettings: (section) => invoke("open_settings", { section }),

    savePreferences: (preferences, expectedVersion) =>
      invoke("save_preferences", { preferences, expectedVersion }),
    resetPreferences: () => invoke("reset_preferences"),
    setConnectionEnabled: (providerId, enabled) =>
      invoke("set_connection_enabled", { providerId, enabled }),
    restartConnection: (providerId) => invoke("restart_connection", { providerId }),
    signIn: (providerId) => invoke("sign_in", { providerId }),
    cancelSignIn: (providerId) => invoke("cancel_sign_in", { providerId }),
    detectInstallations: () => invoke("detect_installations"),
    getStatusLineSetup: (providerId) => invoke("get_status_line_setup", { providerId }),
    clearLocalData: () => invoke("clear_local_data"),
    replaceStorage: () => invoke("replace_storage"),
    getAutostart: () => invoke("get_autostart"),
    setAutostart: (enabled) => invoke("set_autostart", { enabled }),
    getAppInfo: () => invoke("get_app_info"),
    checkForUpdate: () => invoke("check_for_update"),
    installUpdate: () => invoke("install_update"),
    openLink: (link) => invoke("open_link", { link }),
    showPanel: () => invoke("show_panel"),
  };
}
