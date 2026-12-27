import type {
  AppErrorCode,
  AppInfo,
  Preferences,
  UpdateStatus,
  ViewState,
} from "./contract";

export type Surface = "panel" | "settings";
export type SectionLink = "general" | "connections";
export type HelpLink = "codex" | "claudeCode" | "antigravityCli";
export type Unsubscribe = () => void;

/** Everything the user interface can ask from the application. */
export interface Gateway {
  readonly surface: Surface;
  readonly initialSection: SectionLink;

  getState(): Promise<ViewState>;
  onState(listener: (state: ViewState) => void): Promise<Unsubscribe>;
  onPanelVisibility(listener: (visible: boolean) => void): Promise<Unsubscribe>;
  onOpenSection(listener: (section: SectionLink) => void): Promise<Unsubscribe>;
  /** The first translated and themed frame exists. */
  surfaceReady(): Promise<void>;

  refreshAll(): Promise<void>;
  refreshProvider(providerId: string): Promise<void>;
  startMeasurement(): Promise<void>;
  finishMeasurement(): Promise<void>;
  dismissMeasurement(): Promise<void>;
  resizePanel(height: number): Promise<void>;
  hidePanel(): Promise<void>;
  openSettings(section: SectionLink): Promise<void>;

  savePreferences(preferences: Preferences, expectedVersion: number): Promise<void>;
  resetPreferences(): Promise<void>;
  /** Connecting continues with the tool's sign-in in the browser if that is needed. */
  setConnectionEnabled(providerId: string, enabled: boolean): Promise<void>;
  restartConnection(providerId: string): Promise<void>;
  /** Starts the tool's official sign-in in the browser. */
  signIn(providerId: string): Promise<void>;
  cancelSignIn(providerId: string): Promise<void>;
  detectInstallations(): Promise<void>;
  clearLocalData(): Promise<void>;
  replaceStorage(): Promise<void>;
  getAutostart(): Promise<boolean>;
  /** Resolves with the state that the system reports afterwards. */
  setAutostart(enabled: boolean): Promise<boolean>;
  getAppInfo(): Promise<AppInfo>;
  checkForUpdate(): Promise<UpdateStatus>;
  installUpdate(): Promise<void>;
  openLink(link: HelpLink): Promise<void>;
  showPanel(): Promise<void>;
}

/** Rejections carry an `AppError`. Anything else is a failed connection to the core. */
export function errorCode(error: unknown): AppErrorCode {
  if (typeof error === "object" && error !== null && "code" in error) {
    return error.code as AppErrorCode;
  }
  return "shuttingDown";
}
