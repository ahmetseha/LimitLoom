/** Joins class names and skips disabled ones. */
export const cx = (...names: (string | false | undefined)[]) => names.filter(Boolean).join(" ");
