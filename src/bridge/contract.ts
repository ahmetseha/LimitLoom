// Generated from src-tauri/core/src/application/contract.rs. Run `npm run types`.

export type WindowSlot = "primary" | "secondary";
export type WindowState = "unknown" | "observed" | "stale" | "resetPending" | "invalid";
export type Risk = "normal" | "low" | "critical" | "exhausted";
export type Incomparable = "noNewReading" | "periodChanged" | "connectionChanged" | "wentBackwards" | "stale" | "missing";
export type ThemePreference = "system" | "black" | "light";
export type LanguagePreference = "system" | "tr" | "en" | "de";
export type ValueMode = "remaining" | "used";
export type Thresholds = { low: number, critical: number, };
export type QuietHours = { enabled: boolean, startMinute: number, endMinute: number, };
export type Preferences = { theme: ThemePreference, language: LanguagePreference, valueMode: ValueMode, alertsEnabled: boolean, thresholds: Thresholds, quietHours: QuietHours, 
/**
 * Provider ids in display order. Unlisted providers follow in registry order.
 */
providerOrder: Array<string>, onboardingCompleted: boolean, };
export type SourceKind = "pull" | "event";
export type ConnectionMethod = "localCli" | "statusLine";
export type ProviderDescriptor = { id: string, kind: SourceKind, method: ConnectionMethod, 
/**
 * The app can start the official sign-in of the tool.
 */
canSignIn: boolean, 
/**
 * Limit group shown in the summary. Other groups stay in the detail view.
 */
mainBucketId: string | null, };
export type ConnectionStatus = "disabled" | "missing" | "setupRequired" | "needsSignIn" | "ready" | "unsupported" | "error";
export type Operation = "idle" | "loading" | "refreshing" | "signingIn";
export type IssueCode = "cliNotFound" | "cliStartFailed" | "cliIncompatible" | "signInRequired" | "signInFailed" | "unsupportedAccount" | "providerUnavailable" | "timeout" | "connectionLost" | "invalidResponse" | "bridgeUnavailable";
export type Issue = { code: IssueCode, 
/**
 * The app retries on its own. Otherwise the user has to act first.
 */
retriesAutomatically: boolean, nextAttemptAt: string | null, };
export type WindowView = { slot: WindowSlot, durationSeconds: number | null, state: WindowState, 
/**
 * Present for `observed` and `stale` only.
 */
usedPercent: number | null, remainingPercent: number | null, 
/**
 * Present for `observed` only. Old numbers are never used for warnings.
 */
risk: Risk | null, resetAt: string | null, observedAt: string, };
export type BucketView = { id: string, title: string | null, plan: string | null, windows: Array<WindowView>, };
export type ProviderView = { descriptor: ProviderDescriptor, enabled: boolean, 
/**
 * Result of a file lookup. The tool is not started to find out.
 */
installed: boolean, status: ConnectionStatus, operation: Operation, issue: Issue | null, 
/**
 * Main group first, then by id.
 */
buckets: Array<BucketView>, lastAttemptAt: string | null, lastSuccessAt: string | null, canRefresh: boolean, };
export type MeasurementPhase = "idle" | "running" | "finished";
export type MeasurementRowView = { providerId: string, bucketId: string, bucketTitle: string | null, slot: WindowSlot, durationSeconds: number | null, startUsedPercent: number, startObservedAt: string, endUsedPercent: number | null, endObservedAt: string | null, 
/**
 * Percentage points. Present only if both readings are comparable.
 */
deltaPoints: number | null, problem: Incomparable | null, 
/**
 * The numbers come from a local stream that cannot prove account continuity.
 */
localStream: boolean, };
export type MeasurementView = { phase: MeasurementPhase, canStart: boolean, startedAt: string | null, 
/**
 * Monotonic duration at the time of publishing.
 */
elapsedMs: number, rows: Array<MeasurementRowView>, };
export type StorageHealth = "ok" | "damaged" | "newer" | "unavailable";
export type Language = "tr" | "en" | "de";
export type EffectiveLocale = { language: Language, 
/**
 * BCP 47 tag for `Intl`. Keeps the system region when the language matches.
 */
locale: string, };
export type ViewState = { contractVersion: number, revision: number, preferences: Preferences, preferencesVersion: number, locale: EffectiveLocale, storage: StorageHealth, 
/**
 * In the order chosen by the user.
 */
providers: Array<ProviderView>, measurement: MeasurementView, };
export type AppErrorCode = "invalidInput" | "conflict" | "storageUnavailable" | "saveFailed" | "notAllowed" | "unknownProvider" | "refreshTooSoon" | "nothingToMeasure" | "bridgeUnavailable" | "toolSettingsUnchanged" | "systemRefused" | "updatesNotConfigured" | "updateFailed" | "shuttingDown";
export type AppError = { code: AppErrorCode, };
export type Shell = "any" | "gitBash" | "powerShell";
export type ShellSnippet = { shell: Shell, code: string, };
export type StatusLineState = "installed" | "missing" | "foreign" | "unreadable" | "helperMissing";
export type StatusLineSetup = { state: StatusLineState, settingsFile: string, settings: Array<ShellSnippet>, scripts: Array<ShellSnippet>, };
export type UpdateStatus = "notConfigured" | "upToDate" | "available";
export type AppInfo = { version: string, updatesConfigured: boolean, };

export const CONTRACT_VERSION = 1;
