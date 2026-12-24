import type { ReactNode } from "react";
import { StatusDot, type StatusTone } from "../atoms/StatusDot";

export interface ConnectionRowProps {
  name: string;
  tone: StatusTone;
  /** The state in words. */
  state: string;
  /** What it is, or what to do next. */
  text: string;
  /** At most one primary button, then quiet ones. */
  actions: ReactNode;
  /** Only while something has to be done by hand. */
  children?: ReactNode;
  moreLabel: string;
  more: ReactNode;
  reorder?: ReactNode;
}

export function ConnectionRow({ name, tone, state, text, actions, children, moreLabel, more, reorder }: ConnectionRowProps) {
  return (
    <li className="grid gap-3 border-separator p-4 not-first:border-t">
      <div className="flex flex-wrap items-start justify-between gap-x-6 gap-y-3">
        <div className="grid min-w-40 flex-1 gap-1">
          <h2 className="m-0 text-title font-semibold">{name}</h2>
          <p role="status" className="flex items-center gap-2">
            <StatusDot tone={tone} />
            {state}
          </p>
          <p className="text-small text-muted">{text}</p>
        </div>
        <div className="flex flex-wrap items-center gap-1">
          {actions}
          {reorder}
        </div>
      </div>
      {children}
      <details>
        <summary className="w-fit rounded-control text-small text-muted hover:text-ink">{moreLabel}</summary>
        <div className="grid justify-items-start gap-3 pt-3">{more}</div>
      </details>
    </li>
  );
}

/** One list for all tools. Rows are divided by lines, not by separate boxes. */
export function ConnectionTable({ children }: { children: ReactNode }) {
  return <ul className="m-0 list-none rounded-surface border border-separator p-0">{children}</ul>;
}
