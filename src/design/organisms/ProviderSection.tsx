import type { ReactNode, Ref } from "react";
import { Icon } from "../atoms/Icon";
import { LimitFigure, type LimitFigureProps } from "../molecules/LimitFigure";

export interface ProviderSectionProps {
  name: string;
  plan?: string | undefined;
  /** Accessible name of the header button. */
  detailsLabel: string;
  onOpenDetails: () => void;
  headerRef?: Ref<HTMLButtonElement>;
  age?: ReactNode;
  rows: readonly (LimitFigureProps & { id: string })[];
  /** Problem or waiting state, including its one action. */
  notice?: ReactNode;
  /** Link to groups that do not fit into the summary. */
  more?: ReactNode;
}

export function ProviderSection({ name, plan, detailsLabel, onOpenDetails, headerRef, age, rows, notice, more }: ProviderSectionProps) {
  return (
    <section className="grid gap-3 border-separator px-4 pt-3 pb-4 not-first:border-t">
      <h2 className="m-0 text-title font-semibold">
        <button
          ref={headerRef}
          type="button"
          title={detailsLabel}
          onClick={onOpenDetails}
          className="-mx-1.5 flex min-h-8 w-[calc(100%+0.75rem)] items-center gap-2 rounded-control px-1.5 py-1 text-start font-semibold hover:bg-raised"
        >
          <span className="min-w-0 flex-1">
            <bdi>{name}</bdi>
            {plan && <span className="ps-2 text-small font-normal text-muted"><bdi>{plan}</bdi></span>}
          </span>
          <span className="flex shrink-0 items-center gap-1 font-normal text-muted">
            {age}
            <Icon name="forward" />
          </span>
        </button>
      </h2>
      {notice}
      {rows.length > 0 && (
        // Side by side if there is room. A single limit takes the full width.
        <div className="grid grid-cols-[repeat(auto-fit,minmax(min(8.5rem,100%),1fr))] gap-x-6 gap-y-4">
          {rows.map(({ id, ...row }) => (
            <LimitFigure key={id} {...row} />
          ))}
        </div>
      )}
      {more}
    </section>
  );
}
