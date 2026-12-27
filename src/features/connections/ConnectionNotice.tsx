import type { ProviderView } from "@/bridge/contract";
import { Button } from "@/design/atoms/Button";
import { InlineNotice } from "@/design/molecules/InlineNotice";
import { providerName } from "@/i18n/labels";
import { useTexts } from "@/i18n/react";
import { useConnection, type Run } from "./useConnection";

/** The one thing worth saying about a connected tool, with the one action that helps. */
export function ConnectionNotice({ provider, run }: { provider: ProviderView; run: Run }) {
  const { t } = useTexts();
  const { text, step, next } = useConnection(provider);
  const works = !provider.issue && provider.operation !== "signingIn";
  if (works && provider.buckets.length > 0) return null;
  if (works && provider.operation !== "loading") return <InlineNotice>{t("panel.noGroups")}</InlineNotice>;
  return (
    <InlineNotice
      action={
        next && (
          <Button variant={step === "signIn" ? "primary" : "secondary"} title={providerName(t, provider.descriptor.id)} onPress={() => void run(next.action)}>
            {next.label}
          </Button>
        )
      }
    >
      {text}
    </InlineNotice>
  );
}
