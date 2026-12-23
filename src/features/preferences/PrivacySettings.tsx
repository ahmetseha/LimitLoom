import { useState } from "react";
import { useGateway } from "@/bridge/react";
import { ConfirmAction } from "@/design/molecules/ConfirmAction";
import { InlineNotice } from "@/design/molecules/InlineNotice";
import { SettingsGroup } from "@/design/templates/SettingsLayout";
import { useTexts } from "@/i18n/react";
import type { RunAction } from "./usePreferences";

export function PrivacySettings({ run }: { run: RunAction }) {
  const { t } = useTexts();
  const gateway = useGateway();
  const [cleared, setCleared] = useState(false);
  return (
    <>
      <p>{t("privacy.intro")}</p>
      <SettingsGroup title={t("privacy.savedTitle")}>
        <ul className="m-0 grid list-disc gap-1 ps-5">
          <li>{t("privacy.savedPreferences")}</li>
          <li>{t("privacy.savedAlerts")}</li>
          <li>{t("privacy.savedClaude")}</li>
        </ul>
      </SettingsGroup>
      <SettingsGroup title={t("privacy.memoryTitle")}>
        <p>{t("privacy.memoryText")}</p>
      </SettingsGroup>
      <SettingsGroup title={t("privacy.neverTitle")}>
        <p>{t("privacy.neverText")}</p>
      </SettingsGroup>
      <SettingsGroup>
        <ConfirmAction
          destructive
          label={t("privacy.clear")}
          hint={t("privacy.clearHint")}
          explanation={
            <>
              <p>{t("privacy.clearHint")}</p>
              <p>{t("privacy.clearKeeps")}</p>
            </>
          }
          cancelLabel={t("dialog.cancel")}
          onConfirm={() => void run(() => gateway.clearLocalData()).then(setCleared)}
        />
        {cleared && <InlineNotice role="status">{t("privacy.cleared")}</InlineNotice>}
      </SettingsGroup>
    </>
  );
}
