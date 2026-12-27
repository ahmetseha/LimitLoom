import type { ReactNode, Ref } from "react";
import { cx } from "../cx";

const VARIANTS = {
  primary: "font-semibold bg-accent text-on-accent border-transparent hover:opacity-90 active:opacity-80 disabled:border-separator",
  secondary: "font-semibold border-control hover:bg-raised active:bg-separator disabled:border-separator",
  danger: "font-semibold border-danger text-danger hover:bg-raised active:bg-separator disabled:border-separator",
  quiet: "border-transparent font-normal text-muted hover:bg-raised hover:text-ink active:bg-separator",
} as const;

interface ButtonProps {
  children: ReactNode;
  onPress: () => void;
  variant?: keyof typeof VARIANTS;
  disabled?: boolean;
  /** Context for a short label that appears more than once. */
  title?: string;
  ref?: Ref<HTMLButtonElement>;
}

export function Button({ children, onPress, variant = "secondary", disabled = false, title, ref }: ButtonProps) {
  return (
    <button
      ref={ref}
      type="button"
      title={title}
      disabled={disabled}
      onClick={onPress}
      className={cx(
        "min-h-8 rounded-control border px-3 py-1 text-start transition-colors duration-(--motion-fast) disabled:bg-transparent disabled:text-muted",
        VARIANTS[variant],
      )}
    >
      {children}
    </button>
  );
}
