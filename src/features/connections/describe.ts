import type { ProviderView, StatusLineSetup } from "@/bridge/contract";
import type { StatusTone } from "@/design/atoms/StatusDot";
import type { Translate } from "@/i18n";
import { issueText, providerName, providerText } from "@/i18n/labels";

export type Step = "connect" | "signIn" | "cancel" | "install" | "retry";

export interface ConnectionModel {
  tone: StatusTone;
  state: string;
  text: string;
  /** The one thing that helps now. */
  step?: Step;
  guide?: "settings" | "scripts";
}

export function describeConnection(provider: ProviderView, setup: StatusLineSetup | null, t: Translate): ConnectionModel {
  const { enabled, installed, operation, issue, status, buckets, descriptor } = provider;
  const name = providerName(t, descriptor.id);
  const summary = providerText(t, descriptor.id, "summary") ?? name;
  const isLocal = descriptor.method === "localCli";

  if (operation === "signingIn") {
    return { tone: "busy", state: t("connections.state.signingIn"), text: t("connections.finishInBrowser"), step: "cancel" };
  }
  if ((isLocal && !installed && !enabled) || issue?.code === "cliNotFound") {
    return { tone: "off", state: t("connections.state.notInstalled"), text: t("connections.installFirst", { provider: name }), step: "install" };
  }
  if (!enabled) return { tone: "off", state: t("connections.state.off"), text: summary, step: "connect" };
  if (issue) {
    const text = issueText(t, issue.code, name);
    if (status === "needsSignIn" && descriptor.canSignIn) {
      return { tone: "attention", state: t("connections.state.needsSignIn"), text, step: "signIn" };
    }
    return issue.retriesAutomatically
      ? { tone: "attention", state: t("connections.state.retrying"), text }
      : { tone: "attention", state: t("connections.state.failed"), text, step: "retry" };
  }
  if (setup && buckets.length === 0) {
    const manual = { tone: "attention", state: t("connections.state.manual") } as const;
    switch (setup.state) {
      case "missing":
        return { tone: "attention", state: t("connections.state.incomplete"), text: t("connections.entryMissing"), step: "connect" };
      case "foreign":
        return { ...manual, text: t("connections.entryForeign"), guide: "scripts" };
      case "unreadable":
        return { ...manual, text: t("connections.entryUnreadable"), guide: "settings" };
      case "helperMissing":
        return { tone: "attention", state: t("connections.state.failed"), text: t("connections.helperMissing") };
      case "installed":
    }
  }
  if (status === "setupRequired") {
    return { tone: "busy", state: t("connections.state.waiting"), text: providerText(t, descriptor.id, "waiting") ?? summary };
  }
  if (operation === "loading") return { tone: "busy", state: t("connections.state.reading"), text: summary };
  return { tone: "on", state: t("connections.state.on"), text: providerText(t, descriptor.id, "source") ?? name };
}
