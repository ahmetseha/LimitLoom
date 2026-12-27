import { Meter, StaleTrack, type MeterTone } from "../atoms/Meter";
import { cx } from "../cx";

/** What a limit knows about its number. The variants exclude each other. */
export type LimitValue =
  | { kind: "current"; percent: number; tone: MeterTone; mark?: number | undefined }
  | { kind: "stale" }
  | { kind: "none" };

export interface LimitRowProps {
  label: string;
  /** Ready to read, for example `76% left`, or a dash. */
  valueText: string;
  /** The number inside `valueText`. It carries the weight, the words around it do not. */
  figure: string;
  value: LimitValue;
  /** Warning or data state in words. Color alone never carries it. */
  status?: string | undefined;
  /** Reset time or the reason why there is no number. */
  detail: string;
  /** Further lines, for example the difference of a running measurement. */
  notes?: readonly string[] | undefined;
}

const TONE_TEXT: Record<MeterTone, string> = { normal: "", low: "text-warning", critical: "text-danger" };

/** One limit: a line to read and a full-width track to compare at a glance. */
export function LimitRow({ label, valueText, figure, value, status, detail, notes = [] }: LimitRowProps) {
  const current = value.kind === "current";
  const tone = current ? TONE_TEXT[value.tone] : "text-muted";
  const [before = "", after = ""] = valueText.split(figure).map((part) => part.trim());
  return (
    <div className="grid gap-1.5">
      <div className="flex items-baseline justify-between gap-x-3">
        <p className="flex min-w-0 flex-wrap items-baseline gap-x-2">
          <span>{label}</span>
          {status && <span className={cx("text-small font-semibold", tone)}>{status}</span>}
          {current && <span className="text-small text-muted">{detail}</span>}
        </p>
        {/* The meter announces the value, so it is not read twice. */}
        <p aria-hidden={current} className="shrink-0 whitespace-nowrap text-small text-muted">
          {before && `${before} `}
          <span className={cx("text-value font-semibold", current ? tone || "text-ink" : tone)}>{figure}</span>
          {after && ` ${after}`}
        </p>
      </div>
      {value.kind === "current" && (
        <Meter label={status ? `${label}, ${status}` : label} valueText={valueText} value={value.percent} tone={value.tone} mark={value.mark} />
      )}
      {value.kind === "stale" && <StaleTrack />}
      {!current && <p className="text-small text-muted">{detail}</p>}
      {notes.map((note) => (
        <p key={note} className="text-small text-muted">
          {note}
        </p>
      ))}
    </div>
  );
}
