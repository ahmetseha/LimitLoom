import type { ReactNode } from "react";
import { StatusDot, type StatusTone } from "../atoms/StatusDot";

export interface ConnectionRowProps {
  name: string;
  tone: StatusTone;
  /** The state in words, or what the tool is for. */
  text: string;
  actions: ReactNode;
  reorder?: ReactNode;
}

export function ConnectionRow({ name, tone, text, actions, reorder }: ConnectionRowProps) {
  return (
    <li className="flex flex-wrap items-center justify-between gap-x-3 gap-y-2 border-separator px-4 py-3 not-first:border-t">
      <div className="min-w-36 flex-1">
        <h2 className="m-0 text-body font-semibold">{name}</h2>
        <p role="status" className="flex items-baseline gap-1.5 text-small text-muted">
          {tone !== "off" && <StatusDot tone={tone} />}
          <span className="min-w-0">{text}</span>
        </p>
      </div>
      <div className="flex flex-wrap items-center gap-1">
        {actions}
        {reorder}
      </div>
    </li>
  );
}

/** One list for all tools. Rows are divided by lines, not by separate boxes. */
export function ConnectionTable({ children }: { children: ReactNode }) {
  return <ul className="m-0 list-none rounded-surface border border-separator p-0">{children}</ul>;
}
