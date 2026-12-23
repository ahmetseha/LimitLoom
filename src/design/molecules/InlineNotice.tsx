import type { ReactNode } from "react";

interface InlineNoticeProps {
  children: ReactNode;
  action?: ReactNode;
  /** `alert` interrupts screen readers and is only for a failed action of the user. */
  role?: "status" | "alert";
}

export function InlineNotice({ children, action, role }: InlineNoticeProps) {
  return (
    <div role={role} className="grid justify-items-start gap-2 rounded-control bg-raised p-3">
      <div>{children}</div>
      {action}
    </div>
  );
}
