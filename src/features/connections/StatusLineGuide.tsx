import { useState } from "react";
import type { ShellSnippet } from "@/bridge/contract";
import { CopyBlock } from "@/design/molecules/CopyBlock";
import { useTexts } from "@/i18n/react";

const TITLES = {
  settings: { any: "connections.shellAny", gitBash: "connections.shellGitBash", powerShell: "connections.shellPowerShell" },
  scripts: { any: "connections.shellAny", gitBash: "connections.setupBash", powerShell: "connections.setupPowerShell" },
} as const;

/** The manual way, for configurations that the app does not change. */
export function StatusLineGuide({ snippets, kind }: { snippets: readonly ShellSnippet[]; kind: keyof typeof TITLES }) {
  const { t } = useTexts();
  const [copied, setCopied] = useState<string | null>(null);
  return (
    <div className="grid gap-3">
      {snippets.map(({ code, shell }) => (
        <CopyBlock
          key={code}
          title={t(TITLES[kind][shell])}
          code={code}
          copyLabel={t(copied === code ? "connections.copied" : "connections.copy")}
          onCopy={() => void navigator.clipboard.writeText(code).then(() => setCopied(code))}
        />
      ))}
    </div>
  );
}
