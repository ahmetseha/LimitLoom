import type { Ref } from "react";
import type { ProviderView, ViewState } from "@/bridge/contract";
import type { SectionLink } from "@/bridge/gateway";
import { Button } from "@/design/atoms/Button";
import { InlineNotice } from "@/design/molecules/InlineNotice";
import { SourceAge } from "@/design/molecules/SourceAge";
import { ProviderSection } from "@/design/organisms/ProviderSection";
import { providerName } from "@/i18n/labels";
import { limitRows, summaryBucket, type PresentationContext } from "./present";
import { ProviderNotice } from "./ProviderNotice";

interface DashboardProps {
  state: ViewState;
  context: PresentationContext;
  onOpenDetails: (providerId: string) => void;
  onOpenSettings: (section: SectionLink) => void;
  onRefresh: (providerId: string) => void;
  /** Keeps the header buttons reachable, so focus can return to them. */
  headerRef: (providerId: string) => Ref<HTMLButtonElement>;
}

export function Dashboard({ state, context, onOpenDetails, onOpenSettings, onRefresh, headerRef }: DashboardProps) {
  const { t } = context;
  const enabled = state.providers.filter((provider) => provider.enabled);
  return (
    <>
      {state.storage !== "ok" && (
        <div className="p-4">
          <InlineNotice action={<Button onPress={() => onOpenSettings("general")}>{t("panel.settings")}</Button>}>
            {t("panel.storageProblem")}
          </InlineNotice>
        </div>
      )}
      {enabled.length === 0 && (
        <section className="grid justify-items-start gap-3 px-4 py-6">
          <h2 className="m-0 text-title font-semibold">{t("panel.emptyTitle")}</h2>
          <p className="text-muted">{t("panel.emptyText")}</p>
          <Button variant="primary" onPress={() => onOpenSettings("connections")}>
            {t("panel.openConnections")}
          </Button>
        </section>
      )}
      {enabled.map((provider) => (
        <ProviderSummary
          key={provider.descriptor.id}
          provider={provider}
          context={context}
          headerRef={headerRef(provider.descriptor.id)}
          onOpenDetails={() => onOpenDetails(provider.descriptor.id)}
          onOpenSettings={() => onOpenSettings("connections")}
          onRefresh={() => onRefresh(provider.descriptor.id)}
        />
      ))}
    </>
  );
}

interface ProviderSummaryProps {
  provider: ProviderView;
  context: PresentationContext;
  headerRef: Ref<HTMLButtonElement>;
  onOpenDetails: () => void;
  onOpenSettings: () => void;
  onRefresh: () => void;
}

function ProviderSummary({ provider, context, headerRef, onOpenDetails, onOpenSettings, onRefresh }: ProviderSummaryProps) {
  const { t, format, now } = context;
  const name = providerName(t, provider.descriptor.id);
  const bucket = summaryBucket(provider);
  const others = provider.buckets.length - 1;
  return (
    <ProviderSection
      name={name}
      plan={bucket?.plan ?? undefined}
      detailsLabel={t("panel.showDetails", { provider: name })}
      onOpenDetails={onOpenDetails}
      headerRef={headerRef}
      age={
        provider.lastSuccessAt && (
          <SourceAge
            text={format.age(provider.lastSuccessAt, now)}
            dateTime={provider.lastSuccessAt}
            title={format.dateTime(provider.lastSuccessAt)}
          />
        )
      }
      notice={<ProviderNotice provider={provider} t={t} onOpenSettings={onOpenSettings} onRefresh={onRefresh} />}
      rows={bucket ? limitRows(provider, bucket, context) : []}
      more={
        others > 0 && (
          <div className="-ms-3 -mb-1">
            <Button variant="quiet" onPress={onOpenDetails}>
              {t("panel.moreGroups", { count: others })}
            </Button>
          </div>
        )
      }
    />
  );
}
