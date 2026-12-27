import type { ReactNode } from "react";

export interface MeasurementRow {
  id: string;
  label: string;
  /** The difference, or the reason why there is none. */
  result: string;
  comparable: boolean;
  detail: string;
}

interface MeasurementSummaryProps {
  title: string;
  rows: readonly MeasurementRow[];
  note: string;
  action: ReactNode;
}

export function MeasurementSummary({ title, rows, note, action }: MeasurementSummaryProps) {
  return (
    <section className="grid gap-2 border-b border-separator px-4 py-3" aria-label={title}>
      <div className="flex items-center justify-between gap-2">
        <h2 className="m-0 text-body font-semibold">{title}</h2>
        {action}
      </div>
      {rows.length > 0 && (
        // Focusable, because it can scroll.
        <ul tabIndex={0} className="m-0 grid max-h-44 list-none gap-2 overflow-y-auto p-0">
          {rows.map((row) => (
            <li key={row.id}>
              <div className="flex flex-wrap justify-between gap-x-2">
                <span className="text-muted">{row.label}</span>
                <span className={row.comparable ? "font-semibold" : "text-muted"}>{row.result}</span>
              </div>
              <p className="text-small text-muted">{row.detail}</p>
            </li>
          ))}
        </ul>
      )}
      <p className="text-small text-muted">{note}</p>
    </section>
  );
}
