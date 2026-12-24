import type { BucketView, MeasurementView, ProviderView, Thresholds, ValueMode, ViewState, WindowView } from "@/bridge/contract";
import type { MeterTone } from "@/design/atoms/Meter";
import type { LimitFigureProps } from "@/design/molecules/LimitFigure";
import type { Formatter } from "@/i18n/format";
import type { Translate } from "@/i18n";
import { measurementResult, measurementStart, windowLabel } from "@/i18n/labels";

export type LimitRowModel = LimitFigureProps & { id: string };

export interface PresentationContext {
  t: Translate;
  format: Formatter;
  now: number;
  valueMode: ValueMode;
  measurement: MeasurementView;
  thresholds: Thresholds;
}

const NO_VALUE = "—";
const TONES: Record<NonNullable<WindowView["risk"]>, MeterTone> = {
  normal: "normal",
  low: "low",
  critical: "critical",
  exhausted: "critical",
};

/** The main group if it exists, otherwise the first one. The core sorts them that way. */
export function summaryBucket(provider: ProviderView): BucketView | undefined {
  return provider.buckets[0];
}

export function limitRows(provider: ProviderView, bucket: BucketView, context: PresentationContext, detailed = false): LimitRowModel[] {
  return bucket.windows.map((window) => limitRow(provider.descriptor.id, bucket, window, context, detailed));
}

function limitRow(providerId: string, bucket: BucketView, window: WindowView, context: PresentationContext, detailed: boolean): LimitRowModel {
  const { t, format, now, valueMode } = context;
  const base = { id: `${bucket.id}-${window.slot}`, label: windowLabel(window, t, format), segments: segmentsOf(window.durationSeconds) };
  const shown = valueMode === "used" ? window.usedPercent : window.remainingPercent;
  const figure = shown === null ? NO_VALUE : format.percent(shown);
  const valueText = shown === null ? NO_VALUE : t(valueMode === "used" ? "quota.used" : "quota.remaining", { value: figure });

  if (window.state === "stale") {
    return {
      ...base,
      figure,
      valueText,
      value: { kind: "stale" },
      status: t("windowState.stale"),
      detail: t("quota.lastReading", { age: format.age(window.observedAt, now) }),
    };
  }
  if (window.state !== "observed" || shown === null || window.remainingPercent === null) {
    const state = window.state === "resetPending" || window.state === "invalid" ? window.state : "unknown";
    return {
      ...base,
      figure: NO_VALUE,
      valueText: NO_VALUE,
      value: { kind: "none" },
      status: t(`windowState.${state}`),
      detail: t(`windowState.${state}Reason`),
    };
  }

  const risk = window.risk ?? "normal";
  const notes: string[] = [];
  if (detailed && window.resetAt) notes.push(t("quota.resetsAt", { date: format.dateTime(window.resetAt) }));
  const timeLeft = shareOfTimeLeft(window, now);
  if (detailed && timeLeft !== undefined) notes.push(t("quota.timeLeft", { value: format.percent(Math.round(timeLeft)) }));
  if (detailed && roundingHidesThreshold(window.remainingPercent, context.thresholds)) {
    notes.push(t("quota.exactValue", { value: format.precisePercent(shown) }));
  }

  const row = context.measurement.rows.find(
    (candidate) =>
      candidate.providerId === providerId &&
      candidate.bucketId === bucket.id &&
      candidate.slot === window.slot &&
      candidate.durationSeconds === window.durationSeconds,
  );
  let mark: number | undefined;
  let moment = timeLeft === undefined || valueMode === "remaining" ? timeLeft : 100 - timeLeft;
  if (context.measurement.phase === "running" && row) {
    // One pointer at a time.
    moment = undefined;
    const comparable = row.deltaPoints !== null;
    if (comparable) mark = valueMode === "used" ? row.startUsedPercent : 100 - row.startUsedPercent;
    const parts = [
      measurementResult(row, t, format),
      row.problem === "noNewReading" && measurementStart(row, now, t, format),
      comparable && row.localStream && t("measurement.localStream"),
    ];
    notes.push(parts.filter(Boolean).join(" · "));
  }
  return {
    ...base,
    figure,
    valueText,
    value: { kind: "current", percent: shown, tone: TONES[risk], mark, moment },
    status: risk === "normal" ? undefined : t(`risk.${risk}`),
    detail: window.resetAt ? format.resetsIn(window.resetAt, now) : t("quota.resetUnknown"),
    timer: window.resetAt ? format.until(window.resetAt, now) : undefined,
    notes,
  };
}

const HOUR = 3_600;
const DAY = 24 * HOUR;

/** One part per day or hour, for example seven or five. Other lengths stay in one piece. */
function segmentsOf(seconds: number | null): number {
  if (seconds === null) return 1;
  const parts = seconds > DAY ? seconds / DAY : seconds / HOUR;
  return Number.isInteger(parts) && parts <= 12 ? parts : 1;
}

/** Share of the window that is still ahead. Unknown if the source's times do not fit together. */
function shareOfTimeLeft({ resetAt, durationSeconds }: WindowView, now: number): number | undefined {
  if (!resetAt || !durationSeconds) return undefined;
  const share = (Date.parse(resetAt) - now) / 10 / durationSeconds;
  return share >= 0 && share <= 100 ? share : undefined;
}

/** For example 5.04 % is shown as 5 % but is not critical at a threshold of 5 %. */
function roundingHidesThreshold(remaining: number, { low, critical }: Thresholds): boolean {
  const rounded = Math.round(remaining * 10) / 10;
  return rounded !== remaining && [low, critical, 0].some((threshold) => remaining <= threshold !== rounded <= threshold);
}

/** Instants whose distance to now is currently on screen. */
export function visibleInstants(state: ViewState): string[] {
  return state.providers
    .filter((provider) => provider.enabled)
    .flatMap((provider) => [
      ...(provider.lastSuccessAt ? [provider.lastSuccessAt] : []),
      ...(provider.lastAttemptAt ? [provider.lastAttemptAt] : []),
      ...provider.buckets.flatMap((bucket) => bucket.windows.flatMap((window) => [window.observedAt, ...(window.resetAt ? [window.resetAt] : [])])),
    ]);
}
