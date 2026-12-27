import type { ReactNode } from "react";
import type { ProviderView } from "@/bridge/contract";
import { Button } from "@/design/atoms/Button";
import { LimitRow } from "@/design/molecules/LimitRow";
import { providerText } from "@/i18n/labels";
import { limitRows, type PresentationContext } from "./present";

interface ProviderDetailProps {
  provider: ProviderView;
  context: PresentationContext;
  notice: ReactNode;
  onRefresh: () => void;
}

export function ProviderDetail({ provider, context, notice, onRefresh }: ProviderDetailProps) {
  const { t, format, now } = context;
  const { id } = provider.descriptor;
  const moment = (at: string | null) => (at ? `${format.age(at, now)} · ${format.dateTime(at)}` : t("source.never"));
  const facts = [
    [t("source.title"), providerText(t, id, "source") ?? id],
    [t("source.lastReading"), moment(provider.lastSuccessAt)],
    [t("source.lastAttempt"), moment(provider.lastAttemptAt)],
  ];
  return (
    <div className="grid gap-4 p-4">
      {notice}
      {provider.buckets.map((bucket) => (
        <section key={bucket.id} className="grid gap-3">
          {(provider.buckets.length > 1 || bucket.title) && (
            <h2 className="m-0 font-semibold">
              <bdi>{bucket.title ?? t("source.allUsage")}</bdi>
            </h2>
          )}
          {limitRows(provider, bucket, context, true).map((row) => (
            <LimitRow key={row.id} {...row} />
          ))}
        </section>
      ))}
      <dl className="m-0 grid grid-cols-[auto_1fr] gap-x-4 gap-y-1 border-t border-separator pt-4 text-small">
        {facts.map(([term, value]) => (
          <div key={term} className="col-span-2 grid grid-cols-subgrid">
            <dt className="text-muted">{term}</dt>
            <dd className="m-0">{value}</dd>
          </div>
        ))}
      </dl>
      {/* A notice with its own action already offers the retry. */}
      {(!provider.issue || provider.issue.retriesAutomatically) && (
        <div>
          <Button disabled={!provider.canRefresh} onPress={onRefresh}>
            {t("source.refreshNow")}
          </Button>
        </div>
      )}
    </div>
  );
}
