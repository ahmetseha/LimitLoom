import type { AppErrorCode, IssueCode, MeasurementRowView, WindowSlot } from "@/bridge/contract";
import type { Formatter } from "./format";
import type { TextKey, Translate } from "./index";

/** A slot is a technical position. Only a reported duration gives it a name. */
export function windowLabel(window: { slot: WindowSlot; durationSeconds: number | null }, t: Translate, format: Formatter): string {
  if (window.durationSeconds !== null) return format.windowLength(window.durationSeconds);
  return window.slot === "primary" ? t("quota.primaryLimit") : t("quota.secondaryLimit");
}

type ProviderField = "name" | "source" | "signIn" | "summary" | "explanation" | "staleHint" | "waiting";

/** Texts are found by provider id, so views never need to know a specific provider. */
export function providerText(t: Translate, providerId: string, field: ProviderField): string | undefined {
  const key = `providers.${providerId}.${field}` as TextKey;
  const text = t(key, { defaultValue: "" });
  return text === "" ? undefined : text;
}

export const providerName = (t: Translate, providerId: string) => providerText(t, providerId, "name") ?? providerId;

export const issueText = (t: Translate, code: IssueCode, provider: string) => t(`issues.${code}`, { provider });

export const errorText = (t: Translate, code: AppErrorCode) => t(`errors.${code}`);

/** The difference in percentage points, or the reason why there is none. */
export const measurementResult = ({ deltaPoints, problem }: MeasurementRowView, t: Translate, format: Formatter) =>
  deltaPoints === null
    ? t(`measurement.${problem ?? "noNewReading"}`)
    : t("measurement.pointsUsed", { count: deltaPoints, points: format.points(deltaPoints) });

export const measurementStart = ({ startObservedAt }: MeasurementRowView, now: number, t: Translate, format: Formatter) =>
  t("measurement.startReading", { age: format.age(startObservedAt, now) });
