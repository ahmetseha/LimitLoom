import { Icon } from "../atoms/Icon";
import { cx } from "../cx";
import { LimitTrack, TONE_TEXT, type LimitRowProps } from "./LimitRow";

export interface LimitFigureProps extends LimitRowProps {
  /** The number inside `valueText`. It is set large, the words around it stay small. */
  figure: string;
  /** Short form of `detail`, for example `2 hr 14 min`. */
  timer?: string | undefined;
}

/** One limit in the summary, made for reading at a glance. */
export function LimitFigure({ label, valueText, figure, value, segments, status, detail, timer, notes = [] }: LimitFigureProps) {
  const current = value.kind === "current";
  const tone = current ? TONE_TEXT[value.tone] : "text-muted";
  const [before = "", after = ""] = valueText.split(figure);
  return (
    <div className="grid content-start gap-1.5">
      <p className="text-small text-muted">
        {label}
        {status && <span className={cx("font-semibold", tone)}> · {status}</span>}
      </p>
      {/* The meter announces the value, so it is not read twice. */}
      <p aria-hidden={current} className={cx("flex flex-wrap items-baseline gap-x-1.5", tone)}>
        {before.trim() && <span>{before.trim()}</span>}
        <span className={cx("font-display text-figure", current && "font-semibold")}>{figure}</span>
        {after.trim() && <span className={current ? "text-muted" : undefined}>{after.trim()}</span>}
      </p>
      <LimitTrack label={label} valueText={valueText} value={value} segments={segments} status={status} />
      {timer ? (
        <p className="flex items-center gap-1 text-small text-muted" title={detail}>
          <Icon name="clock" small />
          <span aria-hidden="true">{timer}</span>
          <span className="sr-only">{detail}</span>
        </p>
      ) : (
        <p className="text-small text-muted">{detail}</p>
      )}
      {notes.map((note) => (
        <p key={note} className="text-small text-muted">
          {note}
        </p>
      ))}
    </div>
  );
}
