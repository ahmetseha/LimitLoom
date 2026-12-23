import { useEffect } from "react";
import type { ConnectionMethod, ProviderView } from "@/bridge/contract";
import type { HelpLink } from "@/bridge/gateway";
import { useAppState, useGateway } from "@/bridge/react";
import { Button } from "@/design/atoms/Button";
import { IconButton } from "@/design/atoms/IconButton";
import { LabeledSwitch } from "@/design/molecules/fields";
import { SettingsGroup } from "@/design/templates/SettingsLayout";
import { issueText, providerName, providerText } from "@/i18n/labels";
import { useTexts } from "@/i18n/react";
import { StatusLineGuide } from "./StatusLineGuide";

type Run = (action: () => Promise<unknown>) => Promise<boolean>;

const HELP: Record<ConnectionMethod, HelpLink> = { localCli: "codexDocs", statusLine: "claudeStatusLineDocs" };

export function ConnectionList({ run, sortable = false }: { run: Run; sortable?: boolean }) {
  const { providers, preferences, preferencesVersion } = useAppState();
  const gateway = useGateway();

  useEffect(() => {
    // Looks for files only. No tool is started.
    void gateway.detectInstallations().catch(() => undefined);
  }, [gateway]);

  const ids = providers.map((provider) => provider.descriptor.id);
  const moveUp = (index: number) =>
    run(() => {
      const providerOrder = ids.with(index - 1, ids[index]!).with(index, ids[index - 1]!);
      return gateway.savePreferences({ ...preferences, providerOrder }, preferencesVersion);
    });
  return providers.map((provider, index) => (
    <Connection key={provider.descriptor.id} provider={provider} run={run} onMoveUp={sortable && index > 0 ? () => void moveUp(index) : undefined} />
  ));
}

function Connection({ provider, run, onMoveUp }: { provider: ProviderView; run: Run; onMoveUp: (() => void) | undefined }) {
  const { t } = useTexts();
  const gateway = useGateway();
  const { id, method } = provider.descriptor;
  const name = providerName(t, id);
  return (
    <SettingsGroup>
      <div className="flex items-center gap-2">
        <h2 className="m-0 flex-1 text-title font-semibold">{name}</h2>
        <span className="text-small text-muted">{t(provider.installed ? "connections.found" : "connections.notFound")}</span>
        {onMoveUp && <IconButton icon="up" label={t("connections.moveUp", { provider: name })} onPress={onMoveUp} />}
      </div>
      <LabeledSwitch
        label={providerText(t, id, "connect") ?? name}
        hint={providerText(t, id, "explanation")}
        value={provider.enabled}
        onChange={(enabled) => void run(() => gateway.setConnectionEnabled(id, enabled))}
      />
      {provider.issue && <p role="status">{issueText(t, provider.issue.code, name)}</p>}
      {method === "statusLine" && provider.enabled && <StatusLineGuide providerId={id} run={run} />}
      <div className="-ms-3 flex flex-wrap">
        <Button variant="quiet" onPress={() => void run(() => gateway.openLink(HELP[method]))}>
          {t("connections.help")}
        </Button>
        {!provider.installed && (
          <Button variant="quiet" onPress={() => void run(() => gateway.detectInstallations())}>
            {t("connections.detect")}
          </Button>
        )}
      </div>
    </SettingsGroup>
  );
}
