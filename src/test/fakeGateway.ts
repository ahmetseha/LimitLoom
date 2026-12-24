import type { AppErrorCode, Preferences, ProviderView, StatusLineState, ViewState } from "@/bridge/contract";
import type { Gateway, SectionLink, Surface } from "@/bridge/gateway";

interface FakeOptions {
  surface?: Surface;
  section?: SectionLink;
}

/** Every subscription is separate, even for the same function. */
function subscribe<T>(listeners: Set<(value: T) => void>, listener: (value: T) => void) {
  const entry = (value: T) => listener(value);
  listeners.add(entry);
  return () => void listeners.delete(entry);
}

/** In-memory core for tests. Records calls and rejects the next one on request. */
export class FakeGateway implements Gateway {
  readonly surface: Surface;
  readonly initialSection: SectionLink;
  readonly calls: string[] = [];
  readonly stateListeners = new Set<(state: ViewState) => void>();
  readonly visibilityListeners = new Set<(visible: boolean) => void>();
  /** What the fake finds in the user's Claude Code settings. */
  statusLine: StatusLineState = "installed";
  private failure: AppErrorCode | null = null;

  constructor(
    public state: ViewState,
    { surface = "panel", section = "general" }: FakeOptions = {},
  ) {
    this.surface = surface;
    this.initialSection = section;
  }

  failNext(code: AppErrorCode) {
    this.failure = code;
  }

  publish(change: Partial<ViewState>) {
    this.state = { ...this.state, ...change, revision: this.state.revision + 1 };
    for (const listener of this.stateListeners) listener(this.state);
  }

  setVisible(visible: boolean) {
    for (const listener of this.visibilityListeners) listener(visible);
  }

  private async record<T>(call: string, result: T): Promise<T> {
    this.calls.push(call);
    const code = this.failure;
    this.failure = null;
    // The bridge rejects with plain objects, exactly like Tauri does.
    if (code) return Promise.reject({ code });
    return result;
  }

  private updateProvider(id: string, change: Partial<ProviderView>) {
    this.publish({
      providers: this.state.providers.map((provider) => (provider.descriptor.id === id ? { ...provider, ...change } : provider)),
    });
  }

  getState = async () => this.state;
  onState = async (listener: (state: ViewState) => void) => {
    return subscribe(this.stateListeners, listener);
  };
  onPanelVisibility = async (listener: (visible: boolean) => void) => {
    return subscribe(this.visibilityListeners, listener);
  };
  onOpenSection = async () => () => undefined;
  surfaceReady = async () => {
    if (this.surface === "panel") this.setVisible(true);
  };

  refreshAll = () => this.record("refreshAll", undefined);
  refreshProvider = (id: string) => this.record(`refresh ${id}`, undefined);
  startMeasurement = () => this.record("startMeasurement", undefined);
  finishMeasurement = () => this.record("finishMeasurement", undefined);
  dismissMeasurement = () => this.record("dismissMeasurement", undefined);
  resizePanel = async () => undefined;
  hidePanel = () => this.record("hidePanel", undefined);
  openSettings = (section: SectionLink) => this.record(`openSettings ${section}`, undefined);

  savePreferences = async (preferences: Preferences, version: number) => {
    await this.record(`savePreferences ${version}`, undefined);
    const { language, locale } = this.state.locale;
    const chosen = preferences.language === "system" ? language : preferences.language;
    this.publish({
      preferences,
      preferencesVersion: version + 1,
      locale: { language: chosen, locale: chosen === language ? locale : chosen },
    });
  };
  resetPreferences = () => this.record("resetPreferences", undefined);
  setConnectionEnabled = async (id: string, enabled: boolean) => {
    await this.record(`connection ${id} ${enabled}`, undefined);
    this.updateProvider(id, { enabled });
  };
  restartConnection = (id: string) => this.record(`restart ${id}`, undefined);
  signIn = async (id: string) => {
    await this.record(`signIn ${id}`, undefined);
    this.updateProvider(id, { operation: "signingIn" });
  };
  cancelSignIn = async (id: string) => {
    await this.record(`cancelSignIn ${id}`, undefined);
    this.updateProvider(id, { operation: "idle" });
  };
  detectInstallations = async () => undefined;
  getStatusLineSetup = async () => ({
    state: this.statusLine,
    settingsFile: "C:\\Users\\Ornek\\.claude\\settings.json",
    settings: [{ shell: "any" as const, code: '{\n  "statusLine": { "type": "command", "command": "C:/Users/Ornek/AppData/Local/Limitloom/limitloom-claude-bridge.exe" }\n}' }],
    scripts: [
      { shell: "gitBash" as const, code: "printf '%s' \"$input\" | 'C:/bridge.exe' --quiet >/dev/null 2>&1 || true" },
      { shell: "powerShell" as const, code: "$payload | & 'C:/bridge.exe' --quiet *> $null" },
    ],
  });
  clearLocalData = () => this.record("clearLocalData", undefined);
  replaceStorage = () => this.record("replaceStorage", undefined);
  getAutostart = async () => false;
  setAutostart = (enabled: boolean) => this.record(`autostart ${enabled}`, enabled);
  getAppInfo = async () => ({ version: "0.1.0", updatesConfigured: false });
  checkForUpdate = () => this.record("checkForUpdate", "upToDate" as const);
  installUpdate = () => this.record("installUpdate", undefined);
  openLink = (link: string) => this.record(`openLink ${link}`, undefined);
  showPanel = () => this.record("showPanel", undefined);
}
