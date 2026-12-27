import type { ProviderView } from "@/bridge/contract";
import type { StatusTone } from "@/design/atoms/StatusDot";
import type { Translate } from "@/i18n";
import { issueText, providerName, providerText } from "@/i18n/labels";

export type Step = "connect" | "signIn" | "cancel" | "install" | "retry";

export interface ConnectionModel {
  tone: StatusTone;
  /** One short line: the state, or what is wrong. */
  text: string;
  /** The one thing that helps now. */
  step?: Step;
}

export function describeConnection(provider: ProviderView, t: Translate): ConnectionModel {
  const { enabled, installed, operation, issue, status, buckets, descriptor } = provider;
  if (operation === "signingIn") return { tone: "busy", text: t("connections.state.signingIn"), step: "cancel" };
  if (!installed && (!enabled || issue?.code === "cliNotFound")) {
    return { tone: "off", text: t("connections.state.notInstalled"), step: "install" };
  }
  if (!enabled) return { tone: "off", text: providerText(t, descriptor.id, "summary") ?? "", step: "connect" };
  if (issue) {
    const text = issueText(t, issue.code, providerName(t, descriptor.id));
    if (status === "needsSignIn" && descriptor.canSignIn) return { tone: "attention", text, step: "signIn" };
    return { tone: "attention", text, ...(!issue.retriesAutomatically && { step: "retry" as const }) };
  }
  if (operation === "loading") return { tone: "busy", text: t("connections.state.reading") };
  const plan = buckets[0]?.plan;
  return { tone: "on", text: [t("connections.state.on"), plan].filter(Boolean).join(" · ") };
}
