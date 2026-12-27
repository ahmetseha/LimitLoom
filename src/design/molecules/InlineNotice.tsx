import type { ReactNode } from "react";

interface InlineNoticeProps {
  children: ReactNode;
  action?: ReactNode;
  /** `alert` interrupts screen readers and is only for a failed action of the user. */
  role?: "status" | "alert";
}

/** A sentence and its action on one line if there is room. */
export function InlineNotice({ children, action, role }: InlineNoticeProps) {
  return (
    <div role={role} className="flex flex-wrap items-center justify-between gap-x-3 gap-y-2">
      <div className="min-w-36 flex-1 text-muted">{children}</div>
      {action}
    </div>
  );
}
