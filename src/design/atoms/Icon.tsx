import { cx } from "../cx";

const PATHS = {
  refresh: "M13.5 8a5.5 5.5 0 1 1-1.7-4M13.5 1.5V4.5H10.5",
  settings: "M2 4.5h6M12 4.5h2M2 11.5h2M8 11.5h6M8 4.5a2 2 0 1 0 4 0a2 2 0 1 0-4 0M4 11.5a2 2 0 1 0 4 0a2 2 0 1 0-4 0",
  back: "M10 3 5 8l5 5",
  forward: "M6 3l5 5-5 5",
  up: "M3 10l5-5 5 5",
  clock: "M2.5 8a5.5 5.5 0 1 0 11 0a5.5 5.5 0 1 0-11 0M8 5v3.2l2 1.3",
} as const;

export type IconName = keyof typeof PATHS;

/** `small` fits into a line of small text. */
export function Icon({ name, small = false }: { name: IconName; small?: boolean }) {
  return (
    <svg
      viewBox="0 0 16 16"
      className={cx("shrink-0 rtl:data-mirrored:-scale-x-100", small ? "size-3" : "size-(--icon-size)")}
      data-mirrored={name === "back" || name === "forward" ? "" : undefined}
      fill="none"
      stroke="currentColor"
      strokeWidth="1.5"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      <path d={PATHS[name]} />
    </svg>
  );
}
