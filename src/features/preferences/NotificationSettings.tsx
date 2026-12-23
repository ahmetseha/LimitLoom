import { useId, useState } from "react";
import type { QuietHours, Thresholds } from "@/bridge/contract";
import { LabeledSwitch, TextInputField } from "@/design/molecules/fields";
import { SettingsGroup } from "@/design/templates/SettingsLayout";
import { useTexts } from "@/i18n/react";
import { usePreferences, type RunAction } from "./usePreferences";

export function NotificationSettings({ run }: { run: RunAction }) {
  const { t } = useTexts();
  const { preferences, update } = usePreferences(run);
  const { alertsEnabled, thresholds, quietHours } = preferences;
  return (
    <>
      <SettingsGroup>
        <LabeledSwitch
          label={t("notifications.enable")}
          hint={t("notifications.enableHint")}
          value={alertsEnabled}
          onChange={(enabled) => void update({ alertsEnabled: enabled })}
        />
        {/* A new key replaces the drafts after a save, a reset or a rejected change. */}
        <ThresholdFields key={`${thresholds.low}-${thresholds.critical}`} saved={thresholds} onSave={(value) => update({ thresholds: value })} />
      </SettingsGroup>
      <SettingsGroup>
        <LabeledSwitch
          label={t("notifications.quietHours")}
          hint={t("notifications.quietHoursHint")}
          value={quietHours.enabled}
          onChange={(enabled) => void update({ quietHours: { ...quietHours, enabled } })}
        />
        {quietHours.enabled && (
          <QuietHourFields
            key={`${quietHours.startMinute}-${quietHours.endMinute}`}
            saved={quietHours}
            onSave={(value) => update({ quietHours: value })}
          />
        )}
      </SettingsGroup>
    </>
  );
}

function ThresholdFields({ saved, onSave }: { saved: Thresholds; onSave: (value: Thresholds) => Promise<boolean> }) {
  const { t } = useTexts();
  const ruleId = useId();
  const [low, setLow] = useState(String(saved.low));
  const [critical, setCritical] = useState(String(saved.critical));
  const draft = { low: Number(low), critical: Number(critical) };
  const valid = 0 < draft.critical && draft.critical < draft.low && draft.low < 100;

  async function commit() {
    const changed = draft.low !== saved.low || draft.critical !== saved.critical;
    if (!valid || !changed) return;
    if (!(await onSave(draft))) {
      setLow(String(saved.low));
      setCritical(String(saved.critical));
    }
  }

  const shared = { type: "number", invalid: !valid, describedBy: ruleId, onCommit: () => void commit() } as const;
  return (
    <>
      <TextInputField label={t("notifications.low")} value={low} onChange={setLow} {...shared} />
      <TextInputField label={t("notifications.critical")} value={critical} onChange={setCritical} {...shared} />
      <p id={ruleId} role={valid ? undefined : "alert"} className={valid ? "text-small text-muted" : "text-small text-danger"}>
        {t("notifications.thresholdRule")}
      </p>
    </>
  );
}

const toTime = (minute: number) => [Math.floor(minute / 60), minute % 60].map((part) => String(part).padStart(2, "0")).join(":");

function toMinute(time: string): number | null {
  const [hours, minutes] = time.split(":").map(Number);
  return hours === undefined || minutes === undefined || Number.isNaN(hours + minutes) ? null : hours * 60 + minutes;
}

function QuietHourFields({ saved, onSave }: { saved: QuietHours; onSave: (value: QuietHours) => Promise<boolean> }) {
  const { t } = useTexts();
  const [start, setStart] = useState(toTime(saved.startMinute));
  const [end, setEnd] = useState(toTime(saved.endMinute));

  function commit() {
    const startMinute = toMinute(start);
    const endMinute = toMinute(end);
    if (startMinute === null || endMinute === null) return;
    if (startMinute !== saved.startMinute || endMinute !== saved.endMinute) {
      void onSave({ ...saved, startMinute, endMinute });
    }
  }
  return (
    <>
      <TextInputField label={t("notifications.from")} type="time" value={start} onChange={setStart} onCommit={commit} />
      <TextInputField label={t("notifications.to")} type="time" value={end} onChange={setEnd} onCommit={commit} />
    </>
  );
}
