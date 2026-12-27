import { useEffect, useRef, type ReactNode } from "react";

interface TrayLayoutProps {
  /** Only for views that lead back. The summary starts with its content. */
  header?: ReactNode;
  children: ReactNode;
  footer: ReactNode;
  /** Receives the natural height, so the window can fit its content. */
  onHeightChange: (height: number) => void;
}

/** Fixed header and footer. Only the content between them scrolls. */
export function TrayLayout({ header, children, footer, onHeightChange }: TrayLayoutProps) {
  const top = useRef<HTMLElement>(null);
  const content = useRef<HTMLDivElement>(null);
  const bottom = useRef<HTMLElement>(null);
  const report = useRef(onHeightChange);

  useEffect(() => {
    report.current = onHeightChange;
  });

  useEffect(() => {
    const elements = [top.current, content.current, bottom.current].filter((element) => element !== null);
    const observer = new ResizeObserver(() => {
      const total = elements.reduce((sum, element) => sum + element.getBoundingClientRect().height, 0);
      report.current(Math.ceil(total));
    });
    for (const element of elements) observer.observe(element);
    return () => observer.disconnect();
  }, []);

  return (
    <div className="flex h-full flex-col bg-surface">
      <header ref={top} className="flex min-h-(--bar-height) shrink-0 items-center gap-2 border-b border-separator px-2 empty:hidden">
        {header}
      </header>
      <main className="min-h-0 flex-1 scroll-p-2 overflow-y-auto">
        <div ref={content}>{children}</div>
      </main>
      <footer ref={bottom} className="shrink-0 border-t border-separator">
        {footer}
      </footer>
    </div>
  );
}
