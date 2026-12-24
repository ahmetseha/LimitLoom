import { cx } from "../cx";

export type StatusTone = "on" | "off" | "busy" | "attention";

const TONES: Record<StatusTone, string> = {
  on: "border-accent bg-accent",
  off: "border-control",
  busy: "border-accent",
  attention: "border-warning bg-warning",
};

/** Always next to words that say the same. */
export function StatusDot({ tone }: { tone: StatusTone }) {
  return <span aria-hidden="true" className={cx("size-2 shrink-0 rounded-full border-2", TONES[tone])} />;
}
