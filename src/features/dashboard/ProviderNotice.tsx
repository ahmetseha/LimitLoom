import type { ProviderView } from "@/bridge/contract";
import { Button } from "@/design/atoms/Button";
import { InlineNotice } from "@/design/molecules/InlineNotice";
import type { Translate } from "@/i18n";
import { issueText, providerName, providerText } from "@/i18n/labels";

interface ProviderNoticeProps {
  provider: ProviderView;
  t: Translate;
  onRefresh: () => void;
  onOpenSettings: () => void;
}

/** The one thing worth saying about a source, with the one action that helps. */
export function ProviderNotice({ provider, t, onRefresh, onOpenSettings }: ProviderNoticeProps) {
  const { issue, status, buckets, operation } = provider;
  if (operation === "signingIn") return <p className="text-muted">{t("panel.signingIn")}</p>;
  if (issue) {
    const signIn = status === "needsSignIn" && provider.descriptor.canSignIn;
    const action = signIn ? (
      <Button onPress={onOpenSettings}>{t("source.signIn")}</Button>
    ) : (
      !issue.retriesAutomatically && (
        <Button disabled={!provider.canRefresh} onPress={onRefresh}>
          {t("boot.retry")}
        </Button>
      )
    );
    return <InlineNotice action={action}>{issueText(t, issue.code, providerName(t, provider.descriptor.id))}</InlineNotice>;
  }
  if (buckets.length > 0) return null;
  if (operation === "loading") return <p className="text-muted">{t("panel.loading")}</p>;
  if (status === "setupRequired") {
    return (
      <InlineNotice action={<Button onPress={onOpenSettings}>{t("source.setUp")}</Button>}>
        {providerText(t, provider.descriptor.id, "waiting") ?? t("panel.loading")}
      </InlineNotice>
    );
  }
  return <p className="text-muted">{t("panel.noGroups")}</p>;
}
