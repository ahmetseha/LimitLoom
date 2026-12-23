import type { ReactNode } from "react";
import { cx } from "../cx";

interface SettingsLayoutProps<T extends string> {
  navigationLabel: string;
  sections: readonly { id: T; label: string }[];
  active: T;
  onSelect: (section: T) => void;
  /** Stays visible in every section, for example a failed save. */
  notice?: ReactNode;
  children: ReactNode;
}

/** Side navigation that becomes a row above the content in narrow windows. */
export function SettingsLayout<T extends string>({ navigationLabel, sections, active, onSelect, notice, children }: SettingsLayoutProps<T>) {
  const title = sections.find((section) => section.id === active)?.label;
  return (
    <div className="flex h-full flex-col bg-surface min-[35rem]:flex-row">
      <nav
        aria-label={navigationLabel}
        className="flex shrink-0 flex-wrap gap-1 border-b border-separator bg-canvas p-3 min-[35rem]:w-48 min-[35rem]:flex-col min-[35rem]:flex-nowrap min-[35rem]:border-e min-[35rem]:border-b-0"
      >
        {sections.map((section) => (
          <button
            key={section.id}
            type="button"
            aria-current={section.id === active ? "page" : undefined}
            onClick={() => onSelect(section.id)}
            className={cx(
              "min-h-8 rounded-control border-s-2 px-3 py-1.5 text-start",
              section.id === active ? "border-accent bg-raised font-semibold" : "border-transparent hover:bg-raised",
            )}
          >
            {section.label}
          </button>
        ))}
      </nav>
      <main className="min-w-0 flex-1 overflow-y-auto p-6">
        <div className="mx-auto grid max-w-xl gap-5">
          <h1 className="m-0 text-page font-semibold">{title}</h1>
          {notice}
          {children}
        </div>
      </main>
    </div>
  );
}

/** Rows of related settings, separated by space instead of boxes. */
export function SettingsGroup({ title, children }: { title?: string; children: ReactNode }) {
  return (
    <section className="grid gap-4 border-separator not-first-of-type:border-t not-first-of-type:pt-5">
      {title && <h2 className="m-0 text-title font-semibold">{title}</h2>}
      {children}
    </section>
  );
}
