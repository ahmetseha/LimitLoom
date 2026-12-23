import { cx } from "../cx";

interface SwitchProps {
  id: string;
  checked: boolean;
  onChange: (checked: boolean) => void;
  disabled?: boolean;
  describedBy?: string | undefined;
}

export function Switch({ id, checked, onChange, disabled = false, describedBy }: SwitchProps) {
  return (
    <span className="relative inline-flex h-5 w-10 shrink-0">
      <input
        id={id}
        type="checkbox"
        role="switch"
        checked={checked}
        disabled={disabled}
        aria-describedby={describedBy}
        onChange={(event) => onChange(event.target.checked)}
        className="peer absolute inset-0 m-0 appearance-none rounded-full border border-control bg-transparent transition-colors duration-(--motion-fast) checked:border-accent checked:bg-accent disabled:opacity-50"
      />
      <span
        aria-hidden="true"
        className={cx(
          "pointer-events-none absolute top-1 size-3 rounded-full transition-[inset-inline-start] duration-(--motion-fast)",
          checked ? "start-6 bg-on-accent" : "start-1 bg-control",
        )}
      />
    </span>
  );
}
