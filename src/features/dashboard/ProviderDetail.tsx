import type { ProviderView } from "@/bridge/contract";
import { Button } from "@/design/atoms/Button";
import { LimitRow } from "@/design/molecules/LimitRow";
import { providerText } from "@/i18n/labels";
import { limitRows, type PresentationContext } from "./present";
import { ProviderNotice } from "./ProviderNotice";

interface ProviderDetailProps {
  provider: ProviderView;
  context: PresentationContext;
  onRefresh: () => void;
  onOpenSettings: () => void;
}

export function ProviderDetail({ provider, context, onRefresh, onOpenSettings }: ProviderDetailProps) {
  const { t, format, now } = context;
  const { id, kind } = provider.descriptor;
  const moment = (at: string | null) => (at ? `${format.age(at, now)} · ${format.dateTime(at)}` : t("source.never"));
  const hint = providerText(t, id, "staleHint");
  const facts = [
    [t("source.title"), providerText(t, id, "source") ?? id],
    [t("source.lastReading"), moment(provider.lastSuccessAt)],
    [t("source.lastAttempt"), moment(provider.lastAttemptAt)],
  ];
  return (
    <div className="grid gap-4 p-4">
      <ProviderNotice provider={provider} t={t} onRefresh={onRefresh} onOpenSettings={onOpenSettings} />
      {provider.buckets.map((bucket) => (
        <section key={bucket.id} className="grid gap-3">
          {(provider.buckets.length > 1 || bucket.title) && (
            <h2 className="m-0 font-semibold">
              <bdi>{bucket.title ?? bucket.id}</bdi>
            </h2>
          )}
          {limitRows(provider, bucket, context, true).map(({ id: rowId, ...row }) => (
            <LimitRow key={rowId} {...row} />
          ))}
        </section>
      ))}
      <dl className="m-0 grid gap-2 border-t border-separator pt-4">
        {facts.map(([term, value]) => (
          <div key={term}>
            <dt className="text-small text-muted">{term}</dt>
            <dd className="m-0">{value}</dd>
          </div>
        ))}
      </dl>
      {hint && <p className="text-small text-muted">{hint}</p>}
      {/* A notice with its own action already offers the retry. */}
      {(!provider.issue || provider.issue.retriesAutomatically) && (
        <div>
          <Button disabled={!provider.canRefresh} onPress={onRefresh}>
            {t(kind === "event" ? "source.checkAgain" : "source.refreshNow")}
          </Button>
        </div>
      )}
    </div>
  );
}
