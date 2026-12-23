import type { StorageHealth } from "@/bridge/contract";
import { useGateway } from "@/bridge/react";
import { ConfirmAction } from "@/design/molecules/ConfirmAction";
import { InlineNotice } from "@/design/molecules/InlineNotice";
import { useTexts } from "@/i18n/react";
import type { RunAction } from "./usePreferences";

export function StorageRecovery({ health, run }: { health: StorageHealth; run: RunAction }) {
  const { t } = useTexts();
  const gateway = useGateway();
  if (health === "ok") return null;
  return (
    <InlineNotice
      action={
        <ConfirmAction
          label={t("recovery.replace")}
          hint={t("recovery.replaceHint")}
          explanation={<p>{t("recovery.replaceHint")}</p>}
          cancelLabel={t("dialog.cancel")}
          onConfirm={() => void run(() => gateway.replaceStorage())}
        />
      }
    >
      {t(`recovery.${health}`)}
    </InlineNotice>
  );
}
