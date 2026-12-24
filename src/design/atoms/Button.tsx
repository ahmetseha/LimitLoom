import type { ReactNode, Ref } from "react";
import { cx } from "../cx";

const VARIANTS = {
  primary: "bg-accent text-on-accent border-transparent hover:opacity-90 active:opacity-80 disabled:border-separator",
  secondary: "border-control hover:bg-raised active:bg-separator disabled:border-separator",
  danger: "border-danger text-danger hover:bg-raised active:bg-separator disabled:border-separator",
  quiet: "border-transparent text-accent hover:bg-raised active:bg-separator",
} as const;

interface ButtonProps {
  children: ReactNode;
  onPress: () => void;
  variant?: keyof typeof VARIANTS;
  disabled?: boolean;
  /** Explains a disabled button. */
  describedBy?: string | undefined;
  /** Context for a short label that appears more than once. */
  title?: string;
  ref?: Ref<HTMLButtonElement>;
}

export function Button({ children, onPress, variant = "secondary", disabled = false, describedBy, title, ref }: ButtonProps) {
  return (
    <button
      ref={ref}
      type="button"
      title={title}
      disabled={disabled}
      aria-describedby={describedBy}
      onClick={onPress}
      className={cx(
        "min-h-8 rounded-control border px-3 py-1 text-start font-semibold transition-colors duration-(--motion-fast) disabled:bg-transparent disabled:text-muted",
        VARIANTS[variant],
      )}
    >
      {children}
    </button>
  );
}
