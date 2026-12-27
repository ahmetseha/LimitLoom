import type { ProviderView } from "@/bridge/contract";
import type { HelpLink } from "@/bridge/gateway";
import { useGateway } from "@/bridge/react";
import { providerText } from "@/i18n/labels";
import { useTexts } from "@/i18n/react";
import { describeConnection, type Step } from "./describe";

export type Run = (action: () => Promise<unknown>) => Promise<boolean>;

/** Official installation page of each tool. */
const INSTALLATION: Record<string, HelpLink> = { codex: "codex", "claude-code": "claudeCode", antigravity: "antigravityCli" };

/** State of one connection and its next step, for every place that offers it. */
export function useConnection(provider: ProviderView) {
  const { t } = useTexts();
  const gateway = useGateway();
  const { id } = provider.descriptor;
  const { step, ...model } = describeConnection(provider, t);
  const page = INSTALLATION[id];
  const steps: Record<Step, { label: string; action: () => Promise<unknown> }> = {
    connect: { label: t("connections.connect"), action: () => gateway.setConnectionEnabled(id, true) },
    signIn: { label: providerText(t, id, "signIn") ?? t("connections.signIn"), action: () => gateway.signIn(id) },
    cancel: { label: t("dialog.cancel"), action: () => gateway.cancelSignIn(id) },
    install: { label: t("connections.install"), action: async () => page && gateway.openLink(page) },
    retry: { label: t("boot.retry"), action: () => gateway.restartConnection(id) },
  };
  return { ...model, step, next: step && steps[step] };
}
