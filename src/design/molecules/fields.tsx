import { useId, type ReactNode } from "react";
import { Switch } from "../atoms/Switch";
import { cx } from "../cx";

const CONTROL = "min-h-8 rounded-control border border-control bg-surface px-2 text-ink disabled:border-separator disabled:text-muted aria-invalid:border-danger";

/** Shared label, hint and control arrangement of all form rows. */
function FieldRow({ id, label, hint, children }: { id: string; label: string; hint?: string | undefined; children: ReactNode }) {
  return (
    <div className="flex flex-wrap items-center justify-between gap-x-6 gap-y-2">
      <div className="min-w-48 flex-1">
        <label htmlFor={id} className="font-semibold">
          {label}
        </label>
        {hint && (
          <p id={`${id}-hint`} className="text-small text-muted">
            {hint}
          </p>
        )}
      </div>
      {children}
    </div>
  );
}

interface FieldProps<T> {
  label: string;
  hint?: string | undefined;
  value: T;
  onChange: (value: T) => void;
  disabled?: boolean;
}

export function LabeledSwitch({ label, hint, value, onChange, disabled = false }: FieldProps<boolean>) {
  const id = useId();
  return (
    <FieldRow id={id} label={label} hint={hint}>
      <Switch id={id} checked={value} onChange={onChange} disabled={disabled} describedBy={hint && `${id}-hint`} />
    </FieldRow>
  );
}

export interface Option<T extends string> {
  value: T;
  label: string;
}

export function SelectField<T extends string>({ label, hint, value, onChange, disabled, options }: FieldProps<T> & { options: readonly Option<T>[] }) {
  const id = useId();
  return (
    <FieldRow id={id} label={label} hint={hint}>
      <select
        id={id}
        value={value}
        disabled={disabled}
        aria-describedby={hint && `${id}-hint`}
        onChange={(event) => {
          const chosen = options.find((option) => option.value === event.target.value);
          if (chosen) onChange(chosen.value);
        }}
        className={CONTROL}
      >
        {options.map((option) => (
          <option key={option.value} value={option.value}>
            {option.label}
          </option>
        ))}
      </select>
    </FieldRow>
  );
}

/** Radio buttons that look like one control. Arrow keys work natively. */
export function SegmentedField<T extends string>({ label, hint, value, onChange, disabled, options }: FieldProps<T> & { options: readonly Option<T>[] }) {
  const id = useId();
  return (
    <fieldset disabled={disabled} className="m-0 border-0 p-0" aria-describedby={hint && `${id}-hint`}>
      <div className="flex flex-wrap items-center justify-between gap-x-6 gap-y-2">
        <div className="min-w-48 flex-1">
          <legend className="float-start w-full p-0 font-semibold">{label}</legend>
          {hint && (
            <p id={`${id}-hint`} className="clear-both text-small text-muted">
              {hint}
            </p>
          )}
        </div>
        <div className="flex flex-wrap rounded-control border border-control">
          {options.map((option) => (
            <label
              key={option.value}
              className={cx(
                "relative min-h-8 px-3 py-1.5 has-focus-visible:outline-(length:--focus-width) has-focus-visible:outline-offset-(--focus-gap) has-focus-visible:outline-(--color-focus)",
                option.value === value ? "bg-accent font-semibold text-on-accent" : "hover:bg-raised",
                "first:rounded-s-[inherit] last:rounded-e-[inherit]",
              )}
            >
              <input
                type="radio"
                name={id}
                value={option.value}
                checked={option.value === value}
                onChange={() => onChange(option.value)}
                className="absolute inset-0 m-0 appearance-none outline-none"
              />
              {option.label}
            </label>
          ))}
        </div>
      </div>
    </fieldset>
  );
}

interface TextInputProps {
  label: string;
  type: "number" | "time";
  value: string;
  onChange: (value: string) => void;
  /** Called on Enter and when the field loses focus. */
  onCommit: () => void;
  invalid?: boolean;
  describedBy?: string | undefined;
  disabled?: boolean;
}

export function TextInputField({ label, type, value, onChange, onCommit, invalid = false, describedBy, disabled }: TextInputProps) {
  const id = useId();
  return (
    <FieldRow id={id} label={label}>
      <input
        id={id}
        type={type}
        {...(type === "number" && { min: 0, max: 100, step: "any" })}
        value={value}
        disabled={disabled}
        aria-invalid={invalid}
        aria-describedby={describedBy}
        onChange={(event) => onChange(event.target.value)}
        onBlur={onCommit}
        onKeyDown={(event) => event.key === "Enter" && onCommit()}
        className={cx(CONTROL, "w-28")}
      />
    </FieldRow>
  );
}
