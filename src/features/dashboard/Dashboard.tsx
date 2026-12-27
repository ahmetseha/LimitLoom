import type { ReactNode, Ref } from "react";
import type { ProviderView } from "@/bridge/contract";
import { Button } from "@/design/atoms/Button";
import { ProviderSection } from "@/design/organisms/ProviderSection";
import { providerName } from "@/i18n/labels";
import { limitRows, summaryBucket, type PresentationContext } from "./present";

interface DashboardProps {
  /** Connected tools in display order. */
  providers: readonly ProviderView[];
  context: PresentationContext;
  renderNotice: (provider: ProviderView) => ReactNode;
  onOpenDetails: (providerId: string) => void;
  /** Keeps the header buttons reachable, so focus can return to them. */
  headerRef: (providerId: string) => Ref<HTMLButtonElement>;
}

export function Dashboard({ providers, context, renderNotice, onOpenDetails, headerRef }: DashboardProps) {
  const { t } = context;
  return providers.map((provider) => {
    const { id } = provider.descriptor;
    const name = providerName(t, id);
    const bucket = summaryBucket(provider);
    const others = provider.buckets.length - 1;
    return (
      <ProviderSection
        key={id}
        name={name}
        plan={bucket?.plan ?? undefined}
        detailsLabel={t("panel.showDetails", { provider: name })}
        onOpenDetails={() => onOpenDetails(id)}
        headerRef={headerRef(id)}
        notice={renderNotice(provider)}
        rows={bucket ? limitRows(provider, bucket, context) : []}
        more={
          others > 0 && (
            <div className="-mx-3 -my-1">
              <Button variant="quiet" onPress={() => onOpenDetails(id)}>
                {t("panel.moreGroups", { count: others })}
              </Button>
            </div>
          )
        }
      />
    );
  });
}
