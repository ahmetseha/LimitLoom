export type MeterTone = "normal" | "low" | "critical";

export interface MeterProps {
  /** Accessible name, for example the length of the window. */
  label: string;
  /** The same words that are visible next to the meter. */
  valueText: string;
  /** Verified number between 0 and 100. */
  value: number;
  tone: MeterTone;
  /** Equal parts of the track, for example one per hour or day of the window. */
  segments?: number | undefined;
  /** Position at the start of a measurement, in the same direction as `value`. */
  mark?: number | undefined;
  /** Position of the current moment within the window, in the same direction as `value`. */
  moment?: number | undefined;
}

/** Shows the exact share. Zero is an empty track without a decorative minimum. */
export function Meter({ label, valueText, value, tone, segments = 1, mark, moment }: MeterProps) {
  return (
    <div
      role="meter"
      aria-label={label}
      aria-valuemin={0}
      aria-valuemax={100}
      aria-valuenow={value}
      aria-valuetext={valueText}
      data-tone={tone}
      className="meter"
    >
      <div className="meter-fill" style={{ width: `${value}%` }} />
      {Array.from({ length: segments - 1 }, (_, index) => (
        <div key={index} className="meter-gap" style={{ insetInlineStart: `${((index + 1) / segments) * 100}%` }} />
      ))}
      {moment !== undefined && <div className="meter-moment" style={{ insetInlineStart: `${moment}%` }} />}
      {mark !== undefined && <div className="meter-mark" style={{ insetInlineStart: `${mark}%` }} />}
    </div>
  );
}

/** Dashed neutral line for a number that is no longer current. */
export function StaleTrack() {
  return <div className="meter-stale" aria-hidden="true" />;
}
