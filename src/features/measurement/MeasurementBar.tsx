import { useEffect, useId, useState } from "react";
import type { MeasurementRowView, ViewState } from "@/bridge/contract";
import { useAction, useGateway, useStateStore } from "@/bridge/react";
import { Button } from "@/design/atoms/Button";
import { MeasurementSummary, type MeasurementRow } from "@/design/organisms/MeasurementSummary";
import { useNow } from "@/i18n/useNow";
import type { Formatter } from "@/i18n/format";
import type { Translate } from "@/i18n";
import { errorText, measurementResult, measurementStart, providerName, windowLabel } from "@/i18n/labels";
import { useTexts } from "@/i18n/react";

export function MeasurementBar({ state, visible }: { state: ViewState; visible: boolean }) {
  const { t, format } = useTexts();
  const gateway = useGateway();
  const { error, run } = useAction();
  const { phase, canStart, rows, startedAt } = state.measurement;
  const elapsed = useElapsed(visible, phase === "running", startedAt);
  const now = useNow(visible && phase === "finished", rows.map((row) => row.startObservedAt));
  const hintId = useId();

  if (phase === "idle") {
    const hint = error ? errorText(t, error) : canStart ? undefined : t("measurement.unavailable");
    return (
      <div className="-ms-3 flex flex-wrap items-center gap-x-2">
        <Button variant="quiet" disabled={!canStart} describedBy={hint && hintId} onPress={() => void run(() => gateway.startMeasurement())}>
          {t("measurement.start")}
        </Button>
        {hint && (
          <span id={hintId} role={error ? "alert" : undefined} className="ps-3 text-small text-muted">
            {hint}
          </span>
        )}
      </div>
    );
  }

  const running = phase === "running";
  return (
    <MeasurementSummary
      title={t(running ? "measurement.running" : "measurement.finished", { duration: format.elapsed(elapsed) })}
      // While it runs, the limits themselves carry the difference.
      rows={running ? [] : rows.map((row) => presentRow(row, t, format, now))}
      note={t("measurement.note")}
      action={
        <Button onPress={() => void run(() => (running ? gateway.finishMeasurement() : gateway.dismissMeasurement()))}>
          {t(running ? "measurement.finish" : "measurement.dismiss")}
        </Button>
      }
    />
  );
}

function presentRow(row: MeasurementRowView, t: Translate, format: Formatter, now: number): MeasurementRow {
  const names = [providerName(t, row.providerId), row.bucketTitle, windowLabel(row, t, format)];
  const details = [
    row.endObservedAt
      ? t("measurement.readings", { range: format.dateTimeRange(row.startObservedAt, row.endObservedAt) })
      : measurementStart(row, now, t, format),
    row.localStream && t("measurement.localStream"),
  ];
  return {
    id: [row.providerId, row.bucketId, row.slot].join("-"),
    label: names.filter(Boolean).join(" · "),
    comparable: row.deltaPoints !== null,
    result: measurementResult(row, t, format),
    detail: details.filter(Boolean).join(" · "),
  };
}

/** Changes once per minute and does nothing while the panel is hidden. */
function useElapsed(visible: boolean, running: boolean, startedAt: string | null): number {
  const store = useStateStore();
  const [elapsed, setElapsed] = useState(() => store.elapsedMs());
  useEffect(() => {
    let timer = 0;
    const tick = () => {
      const current = store.elapsedMs();
      setElapsed(current);
      if (visible && running) timer = window.setTimeout(tick, 60_000 - (current % 60_000) + 5);
    };
    tick();
    return () => window.clearTimeout(timer);
  }, [store, visible, running, startedAt]);
  return elapsed;
}
