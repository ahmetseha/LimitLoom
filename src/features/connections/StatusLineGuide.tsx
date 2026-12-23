import { useEffect, useState } from "react";
import type { ShellSnippet, StatusLineSetup } from "@/bridge/contract";
import { useGateway } from "@/bridge/react";
import { Button } from "@/design/atoms/Button";
import { CopyBlock } from "@/design/molecules/CopyBlock";
import { InlineNotice } from "@/design/molecules/InlineNotice";
import { useTexts } from "@/i18n/react";

const SHELL_TITLES = { any: "connections.shellAny", gitBash: "connections.shellGitBash", powerShell: "connections.shellPowerShell" } as const;
const SCRIPT_TITLES = { any: "connections.shellAny", gitBash: "connections.setupBash", powerShell: "connections.setupPowerShell" } as const;

interface StatusLineGuideProps {
  providerId: string;
  run: (action: () => Promise<unknown>) => Promise<boolean>;
}

/** Texts for the user's own configuration. The app does not touch those files. */
export function StatusLineGuide({ providerId, run }: StatusLineGuideProps) {
  const { t } = useTexts();
  const gateway = useGateway();
  const [setup, setSetup] = useState<StatusLineSetup | null>(null);
  const [copied, setCopied] = useState<string | null>(null);

  useEffect(() => {
    let active = true;
    void run(async () => {
      const loaded = await gateway.getStatusLineSetup(providerId);
      if (active) setSetup(loaded);
    });
    return () => {
      active = false;
    };
  }, [gateway, providerId, run]);

  if (!setup) return null;
  const block = (snippet: ShellSnippet, title: string) => (
    <CopyBlock
      key={snippet.code}
      title={title}
      code={snippet.code}
      copyLabel={t(copied === snippet.code ? "connections.copied" : "connections.copy")}
      onCopy={() => void navigator.clipboard.writeText(snippet.code).then(() => setCopied(snippet.code))}
    />
  );
  return (
    <div className="grid gap-3">
      <h3 className="m-0 font-semibold">{t("connections.setupTitle")}</h3>
      {!setup.helperAvailable && <InlineNotice>{t("connections.helperMissing")}</InlineNotice>}
      <p>{t("connections.setupIntro")}</p>
      <p>{t("connections.setupNew")}</p>
      {setup.settings.map((snippet) => block(snippet, t(SHELL_TITLES[snippet.shell])))}
      <details>
        <summary className="py-1 font-semibold">{t("connections.setupExisting")}</summary>
        <div className="grid gap-3 pt-2">{setup.scripts.map((snippet) => block(snippet, t(SCRIPT_TITLES[snippet.shell])))}</div>
      </details>
      <p className="text-small text-muted">{t("connections.setupRemove")}</p>
      <div className="grid justify-items-start gap-2">
        <p className="text-small text-muted">{t("connections.restartHint")}</p>
        <Button onPress={() => void run(() => gateway.restartConnection(providerId))}>{t("connections.restart")}</Button>
      </div>
    </div>
  );
}
