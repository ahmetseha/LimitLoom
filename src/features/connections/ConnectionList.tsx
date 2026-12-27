import { useEffect } from "react";
import type { ProviderView } from "@/bridge/contract";
import { useAppState, useGateway } from "@/bridge/react";
import { Button } from "@/design/atoms/Button";
import { IconButton } from "@/design/atoms/IconButton";
import { ConnectionRow, ConnectionTable } from "@/design/organisms/ConnectionRow";
import { providerName, providerText } from "@/i18n/labels";
import { useTexts } from "@/i18n/react";
import { useConnection, type Run } from "./useConnection";

/** All tools with their next step. Used by the settings, the first run and the empty panel. */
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
  const { tone, text, step, next } = useConnection(provider);
  const { id } = provider.descriptor;
  const name = providerName(t, id);
  return (
    <ConnectionRow
      name={name}
      tone={tone}
      text={text}
      reorder={onMoveUp && <IconButton icon="up" label={t("connections.moveUp", { provider: name })} onPress={onMoveUp} />}
      actions={
        <>
          {provider.enabled && step !== "cancel" && (
            <Button variant="quiet" title={name} onPress={() => void run(() => gateway.setConnectionEnabled(id, false))}>
              {t("connections.disconnect")}
            </Button>
          )}
          {next && (
            // Several tools can be connected, so every button says which one it is for.
            <Button variant={step === "signIn" ? "primary" : "secondary"} title={name} onPress={() => void run(next.action)}>
              {next.label}
            </Button>
          )}
        </>
      }
    />
  );
}

/** What happens behind the buttons, for those who want to know. */
export function ConnectionExplanations() {
  const { t } = useTexts();
  const { providers } = useAppState();
  return (
    <details>
      <summary className="w-fit rounded-control text-muted hover:text-ink">{t("connections.how")}</summary>
      <dl className="m-0 grid gap-3 pt-3">
        {providers.map(({ descriptor: { id } }) => (
          <div key={id}>
            <dt className="font-semibold">{providerName(t, id)}</dt>
            <dd className="m-0 text-muted">{providerText(t, id, "explanation")}</dd>
          </div>
        ))}
      </dl>
    </details>
  );
}
