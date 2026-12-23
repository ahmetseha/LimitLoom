import { useEffect, useState } from "react";
import type { LanguagePreference } from "@/bridge/contract";
import { useGateway } from "@/bridge/react";
import { ConfirmAction } from "@/design/molecules/ConfirmAction";
import { LabeledSwitch, SelectField } from "@/design/molecules/fields";
import { SettingsGroup } from "@/design/templates/SettingsLayout";
import { LANGUAGE_NAMES } from "@/i18n";
import { useTexts } from "@/i18n/react";
import { usePreferences, type RunAction } from "./usePreferences";

export function GeneralSettings({ run }: { run: RunAction }) {
  const { t } = useTexts();
  const gateway = useGateway();
  const { preferences, update } = usePreferences(run);
  const [autostart, setAutostart] = useState<boolean | null>(null);

  useEffect(() => {
    let active = true;
    void run(async () => {
      const enabled = await gateway.getAutostart();
      if (active) setAutostart(enabled);
    });
    return () => {
      active = false;
    };
  }, [gateway, run]);

  const languages: { value: LanguagePreference; label: string }[] = [
    { value: "system", label: t("general.systemLanguage") },
    { value: "tr", label: LANGUAGE_NAMES.tr },
    { value: "en", label: LANGUAGE_NAMES.en },
    { value: "de", label: LANGUAGE_NAMES.de },
  ];
  return (
    <>
      <SettingsGroup>
        <SelectField label={t("general.language")} value={preferences.language} options={languages} onChange={(language) => void update({ language })} />
        <LabeledSwitch
          label={t("general.autostart")}
          hint={t("general.autostartHint")}
          value={autostart ?? false}
          disabled={autostart === null}
          onChange={(enabled) => void run(async () => setAutostart(await gateway.setAutostart(enabled)))}
        />
      </SettingsGroup>
      <SettingsGroup>
        <ConfirmAction
          label={t("general.reset")}
          hint={t("general.resetHint")}
          explanation={<p>{t("general.resetHint")}</p>}
          cancelLabel={t("dialog.cancel")}
          onConfirm={() => void run(() => gateway.resetPreferences())}
        />
      </SettingsGroup>
    </>
  );
}
