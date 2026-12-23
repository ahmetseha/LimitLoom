import { useId, useRef, type ReactNode } from "react";
import { Button } from "../atoms/Button";

interface ConfirmActionProps {
  label: string;
  hint: string;
  /** What happens and what stays, shown before anything is changed. */
  explanation: ReactNode;
  cancelLabel: string;
  onConfirm: () => void;
  destructive?: boolean;
}

/** A button that asks once. The native dialog handles focus, Escape and background. */
export function ConfirmAction({ label, hint, explanation, cancelLabel, onConfirm, destructive = false }: ConfirmActionProps) {
  const dialog = useRef<HTMLDialogElement>(null);
  const id = useId();
  const variant = destructive ? "danger" : "secondary";
  return (
    <div className="grid justify-items-start gap-2">
      <p className="text-small text-muted">{hint}</p>
      <Button variant={variant} onPress={() => dialog.current?.showModal()}>
        {label}
      </Button>
      <dialog
        ref={dialog}
        aria-labelledby={`${id}-title`}
        aria-describedby={`${id}-text`}
        className="m-auto max-w-md rounded-surface border border-separator bg-surface p-5 text-ink backdrop:bg-canvas/70"
      >
        <h2 id={`${id}-title`} className="m-0 text-title font-semibold">
          {label}
        </h2>
        <div id={`${id}-text`} className="grid gap-2 py-4">
          {explanation}
        </div>
        <div className="flex flex-wrap justify-end gap-2">
          <Button onPress={() => dialog.current?.close()}>{cancelLabel}</Button>
          <Button
            variant={variant}
            onPress={() => {
              dialog.current?.close();
              onConfirm();
            }}
          >
            {label}
          </Button>
        </div>
      </dialog>
    </div>
  );
}
