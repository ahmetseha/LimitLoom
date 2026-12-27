import type { ReactNode, Ref } from "react";
import { Icon } from "../atoms/Icon";
import { LimitRow, type LimitRowProps } from "../molecules/LimitRow";

export interface ProviderSectionProps {
  name: string;
  plan?: string | undefined;
  /** Accessible name of the header button. */
  detailsLabel: string;
  onOpenDetails: () => void;
  headerRef?: Ref<HTMLButtonElement>;
  rows: readonly (LimitRowProps & { id: string })[];
  /** Problem or waiting state, including its one action. */
  notice?: ReactNode;
  /** Link to groups that do not fit into the summary. */
  more?: ReactNode;
}

export function ProviderSection({ name, plan, detailsLabel, onOpenDetails, headerRef, rows, notice, more }: ProviderSectionProps) {
  return (
    <section className="grid gap-3 border-separator px-4 pt-3 pb-4 not-first-of-type:border-t">
      <h2 className="m-0 text-title font-semibold">
        <button
          ref={headerRef}
          type="button"
          title={detailsLabel}
          onClick={onOpenDetails}
          className="group -mx-2 flex min-h-8 w-[calc(100%+1rem)] items-center gap-2 rounded-control px-2 text-start font-semibold hover:bg-raised"
        >
          <span className="min-w-0 flex-1">
            <bdi>{name}</bdi>
            {plan && (
              <span className="ps-2 text-small font-normal text-muted">
                <bdi>{plan}</bdi>
              </span>
            )}
          </span>
          <span className="text-muted">
            <Icon name="forward" />
          </span>
        </button>
      </h2>
      {notice}
      {rows.map(({ id, ...row }) => (
        <LimitRow key={id} {...row} />
      ))}
      {more}
    </section>
  );
}
