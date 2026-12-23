import { Meter, StaleTrack, type MeterTone } from "../atoms/Meter";
import { cx } from "../cx";

/** What a row knows about its number. The variants exclude each other. */
export type LimitValue =
  | { kind: "current"; percent: number; tone: MeterTone; mark?: number | undefined }
  | { kind: "stale" }
  | { kind: "none" };

export interface LimitRowProps {
  label: string;
  /** Ready to read, for example `76% left`, or a dash. */
  valueText: string;
  value: LimitValue;
  /** Warning or data state in words. Color alone never carries it. */
  status?: string | undefined;
  /** Reset time or the reason why there is no number. */
  detail: string;
  /** Further lines, for example the difference of a running measurement. */
  notes?: readonly string[] | undefined;
}

const TONE_TEXT: Record<MeterTone, string> = { normal: "", low: "text-warning", critical: "text-danger" };

export function LimitRow({ label, valueText, value, status, detail, notes = [] }: LimitRowProps) {
  const current = value.kind === "current";
  const tone = current ? TONE_TEXT[value.tone] : "text-muted";
  return (
    <div className="grid gap-1.5">
      <div className="flex flex-wrap items-baseline justify-between gap-x-2">
        <span>
          {label}
          {status && <span className={cx("text-small", tone)}> · {status}</span>}
        </span>
        {/* The meter announces the value, so it is not read twice. */}
        <span aria-hidden={current} className={cx("whitespace-nowrap", current ? cx("text-value font-semibold", tone) : tone)}>
          {valueText}
        </span>
      </div>
      {current && (
        <Meter
          label={status ? `${label}, ${status}` : label}
          valueText={valueText}
          value={value.percent}
          tone={value.tone}
          mark={value.mark}
        />
      )}
      {value.kind === "stale" && <StaleTrack />}
      <p className="text-small text-muted">{detail}</p>
      {notes.map((note) => (
        <p key={note} className="text-small text-muted">
          {note}
        </p>
      ))}
    </div>
  );
}
