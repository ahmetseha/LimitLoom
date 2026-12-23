import type { Ref } from "react";
import { cx } from "../cx";
import { Icon, type IconName } from "./Icon";

interface IconButtonProps {
  /** Accessible name and tooltip. */
  label: string;
  icon: IconName;
  onPress: () => void;
  busy?: boolean;
  disabled?: boolean;
  ref?: Ref<HTMLButtonElement>;
}

export function IconButton({ label, icon, onPress, busy = false, disabled = false, ref }: IconButtonProps) {
  return (
    <button
      ref={ref}
      type="button"
      title={label}
      aria-label={label}
      aria-busy={busy}
      // Stays focusable, so keyboard users do not lose their place during a refresh.
      aria-disabled={disabled || busy}
      onClick={() => !disabled && !busy && onPress()}
      className={cx(
        "grid size-(--icon-button-size) shrink-0 place-items-center rounded-control text-muted transition-colors duration-(--motion-fast)",
        !disabled && "hover:bg-raised hover:text-ink active:bg-separator",
        (disabled || busy) && "opacity-50",
      )}
    >
      <Icon name={icon} />
    </button>
  );
}
