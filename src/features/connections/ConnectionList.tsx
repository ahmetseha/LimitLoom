import { useEffect } from "react";
import type { ProviderView } from "@/bridge/contract";
import type { HelpLink } from "@/bridge/gateway";
import { useAppState, useGateway } from "@/bridge/react";
import { Button } from "@/design/atoms/Button";
import { IconButton } from "@/design/atoms/IconButton";
import { ConnectionRow, ConnectionTable } from "@/design/organisms/ConnectionRow";
import { providerName, providerText } from "@/i18n/labels";
import { useTexts } from "@/i18n/react";
import { describeConnection, type Step } from "./describe";
import { StatusLineGuide } from "./StatusLineGuide";
import { useStatusLine } from "./useStatusLine";

type Run = (action: () => Promise<unknown>) => Promise<boolean>;

/** Official page of each tool: installation and documentation. */
const HELP: Record<string, HelpLink> = { codex: "codexDocs", "claude-code": "claudeStatusLineDocs", antigravity: "antigravityCli" };

export function ConnectionList({ run, sortable = false }: { run: Run; sortable?: boolean }) {
  const { providers, preferences, preferencesVersion } = useAppState();
  const gateway = useGateway();

  useEffect(() => {
    // Looks for files only. No tool is started.
    const detect = () => void gateway.detectInstallations().catch(() => undefined);
    detect();
    // The user may come back from an installation.
    window.addEventListener("focus", detect);
    return () => window.removeEventListener("focus", detect);
  }, [gateway]);

  const ids = providers.map((provider) => provider.descriptor.id);
  const moveUp = (index: number) =>
    run(() => {
      const providerOrder = ids.with(index - 1, ids[index]!).with(index, ids[index - 1]!);
      return gateway.savePreferences({ ...preferences, providerOrder }, preferencesVersion);
    });
  return (
    <ConnectionTable>
      {providers.map((provider, index) => (
        <Connection key={provider.descriptor.id} provider={provider} run={run} onMoveUp={sortable && index > 0 ? () => void moveUp(index) : undefined} />
      ))}
    </ConnectionTable>
  );
}

function Connection({ provider, run, onMoveUp }: { provider: ProviderView; run: Run; onMoveUp: (() => void) | undefined }) {
  const { t } = useTexts();
  const gateway = useGateway();
  const { setup, reload } = useStatusLine(provider);
  const { id } = provider.descriptor;
  const name = providerName(t, id);
  const { step, guide, ...model } = describeConnection(provider, setup, t);
  const help = HELP[id];

  const connect = async () => {
    await gateway.setConnectionEnabled(id, true);
    await reload();
  };
  const steps: Record<Step, { label: string; action: () => Promise<unknown> }> = {
    connect: { label: t("connections.connect"), action: connect },
    signIn: { label: providerText(t, id, "signIn") ?? t("source.signIn"), action: () => gateway.signIn(id) },
    cancel: { label: t("connections.cancel"), action: () => gateway.cancelSignIn(id) },
    install: { label: t("connections.install"), action: async () => help && gateway.openLink(help) },
    retry: { label: t("boot.retry"), action: () => gateway.restartConnection(id) },
  };
  const next = step && steps[step];

  return (
    <ConnectionRow
      name={name}
      {...model}
      reorder={onMoveUp && <IconButton icon="up" label={t("connections.moveUp", { provider: name })} onPress={onMoveUp} />}
      actions={
        <>
          {step === "install" && (
            <Button variant="quiet" title={name} onPress={() => void run(() => (provider.enabled ? gateway.restartConnection(id) : gateway.detectInstallations()))}>
              {t("connections.detect")}
            </Button>
          )}
          {provider.enabled && step !== "cancel" && (
            <Button variant="quiet" title={name} onPress={() => void run(() => gateway.setConnectionEnabled(id, false))}>
              {t("connections.disconnect")}
            </Button>
          )}
          {next && (
            // Several tools can be connected, so every button says which one it is for.
            <Button variant={step === "cancel" ? "secondary" : "primary"} title={name} onPress={() => void run(next.action)}>
              {next.label}
            </Button>
          )}
        </>
      }
      moreLabel={t("connections.how")}
      more={
        <>
          <p>{providerText(t, id, "explanation")}</p>
          {setup && <p className="text-small text-muted select-text">{t("connections.settingsFile", { file: setup.settingsFile })}</p>}
          {setup && provider.enabled && (
            <div className="grid justify-items-start gap-2">
              <p className="text-small text-muted">{t("connections.restartHint")}</p>
              <Button onPress={() => void run(() => gateway.restartConnection(id))}>{t("connections.restart")}</Button>
            </div>
          )}
          {help && (
            <Button variant="quiet" title={name} onPress={() => void run(() => gateway.openLink(help))}>
              {t("connections.help")}
            </Button>
          )}
        </>
      }
    >
      {setup && guide && <StatusLineGuide snippets={setup[guide]} kind={guide} />}
    </ConnectionRow>
  );
}
