import type { BucketView, IssueCode, MeasurementRowView, ProviderView, Risk, ViewState, WindowSlot, WindowView } from "@/bridge/contract";
import { CONTRACT_VERSION } from "@/bridge/contract";

/** Fixed test time. Artificial data for tests and the development catalog only. */
export const NOW = Date.parse("2030-01-01T00:00:00Z");
const MINUTE = 60_000;
const HOUR = 60 * MINUTE;
const DAY = 24 * HOUR;

export const at = (offset: number) => new Date(NOW + offset).toISOString();

function risk(remaining: number): Risk {
  if (remaining <= 0) return "exhausted";
  if (remaining <= 5) return "critical";
  return remaining <= 20 ? "low" : "normal";
}

export function quotaWindow(slot: WindowSlot, seconds: number | null, remaining: number, resetIn: number | null, change: Partial<WindowView> = {}): WindowView {
  return {
    slot,
    durationSeconds: seconds,
    state: "observed",
    usedPercent: 100 - remaining,
    remainingPercent: remaining,
    risk: risk(remaining),
    resetAt: resetIn === null ? null : at(resetIn),
    observedAt: at(0),
    ...change,
  };
}

const none = { usedPercent: null, remainingPercent: null, risk: null };

function bucket(id: string, short: number, weekly: number, shortReset: number, weeklyReset: number): BucketView {
  return {
    id,
    title: null,
    plan: null,
    windows: [quotaWindow("primary", 18_000, short, shortReset), quotaWindow("secondary", 604_800, weekly, weeklyReset)],
  };
}

function codex(short: number, weekly: number): ProviderView {
  return {
    descriptor: { id: "codex", kind: "pull", method: "localCli", canSignIn: true, mainBucketId: "codex" },
    enabled: true,
    installed: true,
    status: "ready",
    operation: "idle",
    issue: null,
    buckets: [{ ...bucket("codex", short, weekly, 2 * HOUR + 14 * MINUTE, 3 * DAY), plan: "Plus" }],
    lastAttemptAt: at(0),
    lastSuccessAt: at(0),
    canRefresh: true,
  };
}

function claude(short: number, weekly: number): ProviderView {
  const observedAt = at(-2 * MINUTE);
  const group = bucket("subscription", short, weekly, 36 * MINUTE, 5 * DAY);
  return {
    descriptor: { id: "claude-code", kind: "event", method: "statusLine", canSignIn: false, mainBucketId: null },
    enabled: true,
    installed: true,
    status: "ready",
    operation: "idle",
    issue: null,
    buckets: [{ ...group, windows: group.windows.map((window) => ({ ...window, observedAt })) }],
    lastAttemptAt: at(0),
    lastSuccessAt: observedAt,
    canRefresh: true,
  };
}

function gemini(short: number, weekly: number): ProviderView {
  return {
    ...codex(short, weekly),
    descriptor: { id: "antigravity", kind: "pull", method: "localCli", canSignIn: true, mainBucketId: "gemini" },
    buckets: [bucket("gemini", short, weekly, 3 * HOUR + 40 * MINUTE, 5 * DAY + 6 * HOUR), { ...bucket("3p", 100, 100, 5 * HOUR, 7 * DAY), title: "Claude and GPT models" }],
  };
}

function base(providers: ProviderView[]): ViewState {
  return {
    contractVersion: CONTRACT_VERSION,
    revision: 1,
    preferences: {
      theme: "system",
      language: "system",
      valueMode: "remaining",
      alertsEnabled: false,
      thresholds: { low: 20, critical: 5 },
      quietHours: { enabled: false, startMinute: 1320, endMinute: 480 },
      providerOrder: [],
      onboardingCompleted: true,
    },
    preferencesVersion: 0,
    locale: { language: "tr", locale: "tr-TR" },
    storage: "ok",
    providers,
    measurement: { phase: "idle", canStart: true, startedAt: null, elapsedMs: 0, rows: [] },
  };
}

function disconnected(provider: ProviderView): ProviderView {
  return { ...provider, enabled: false, status: "disabled", buckets: [], lastAttemptAt: null, lastSuccessAt: null, canRefresh: false };
}

function failed(provider: ProviderView, code: IssueCode, automatic: boolean, status: ProviderView["status"]): ProviderView {
  return { ...provider, status, buckets: [], lastSuccessAt: null, issue: { code, retriesAutomatically: automatic, nextAttemptAt: null } };
}

function change(provider: ProviderView, index: number, patch: Partial<WindowView>): ProviderView {
  const [first, ...rest] = provider.buckets;
  const windows = first!.windows.map((window, position) => (position === index ? { ...window, ...patch } : window));
  return { ...provider, buckets: [{ ...first!, windows }, ...rest] };
}

function measured(provider: ProviderView, index: number, startUsed: number, problem: MeasurementRowView["problem"] = null): MeasurementRowView {
  const group = provider.buckets[0]!;
  const window = group.windows[index]!;
  return {
    providerId: provider.descriptor.id,
    bucketId: group.id,
    bucketTitle: group.title,
    slot: window.slot,
    durationSeconds: window.durationSeconds,
    startUsedPercent: startUsed,
    startObservedAt: at(-18 * MINUTE),
    endUsedPercent: problem ? null : window.usedPercent,
    endObservedAt: problem ? null : at(0),
    deltaPoints: problem ? null : window.usedPercent! - startUsed,
    problem,
    localStream: provider.descriptor.kind === "event",
  };
}

const ready = base([codex(76, 64), claude(12, 42)]);

const experiment: ProviderView = {
  ...codex(50, 50),
  descriptor: { id: "experiment-Δ", kind: "pull", method: "localCli", canSignIn: false, mainBucketId: null },
  buckets: ["alpha", "beta", "gamma"].map((id) => ({
    id,
    title: `‹${id}› Außergewöhnlich langer Gruppenname mit 額度`,
    plan: null,
    windows: [quotaWindow("primary", 900, 87.5, null)],
  })),
};

const measuring: ViewState = {
  ...base([codex(69, 62), claude(8, 40)]),
  measurement: {
    phase: "running",
    canStart: false,
    startedAt: at(-18 * MINUTE),
    elapsedMs: 18 * MINUTE,
    rows: [
      measured(codex(69, 62), 0, 24),
      measured(codex(69, 62), 1, 38, "periodChanged"),
      measured(claude(8, 40), 0, 88),
      measured(claude(8, 40), 1, 58, "noNewReading"),
    ],
  },
};

export const scenarios = {
  ready,
  /** All three tools. */
  all: base([codex(76, 64), claude(12, 42), gemini(62, 88)]),
  empty: { ...base([disconnected(codex(0, 0)), disconnected(claude(0, 0))]), measurement: { ...ready.measurement, canStart: false } },
  missing: base([
    change(codex(76, 64), 0, { state: "unknown", ...none }),
    { ...claude(12, 42), status: "setupRequired", buckets: [], lastSuccessAt: null },
  ]),
  critical: base([codex(4, 64), claude(0, 42)]),
  stale: base([
    codex(76, 64),
    [0, 1].reduce<ProviderView>((provider, index) => change(provider, index, { state: "stale", risk: null, observedAt: at(-18 * MINUTE) }), {
      ...claude(12, 42),
      lastSuccessAt: at(-18 * MINUTE),
    }),
  ]),
  reset: base([change(codex(76, 64), 0, { state: "resetPending", ...none, resetAt: at(-MINUTE) }), claude(12, 42)]),
  invalid: base([change(codex(100, 64), 1, { state: "invalid", ...none }), claude(0.04, 99.97)]),
  loading: base([{ ...codex(0, 0), buckets: [], operation: "loading", lastSuccessAt: null, canRefresh: false }, claude(12, 42)]),
  failure: base([failed(codex(0, 0), "signInRequired", false, "needsSignIn"), failed(claude(0, 0), "bridgeUnavailable", true, "error")]),
  storage: { ...ready, storage: "damaged" },
  /** Connections that wait for the user in different ways. */
  connecting: base([
    { ...failed(codex(0, 0), "signInRequired", false, "needsSignIn"), operation: "signingIn", canRefresh: false },
    { ...claude(0, 0), status: "setupRequired", buckets: [], lastSuccessAt: null },
    failed(gemini(0, 0), "signInRequired", false, "needsSignIn"),
  ]),
  firstRun: { ...base([disconnected(codex(0, 0)), disconnected(claude(0, 0)), { ...disconnected(gemini(0, 0)), installed: false }]), preferences: { ...ready.preferences, onboardingCompleted: false } },
  unfamiliar: base([experiment, claude(12, 42)]),
  measuring,
  finished: { ...measuring, measurement: { ...measuring.measurement, phase: "finished" } },
} satisfies Record<string, ViewState>;

export type ScenarioName = keyof typeof scenarios;
