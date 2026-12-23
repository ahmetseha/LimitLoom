import { useAction, useAppState, useGateway } from "@/bridge/react";
import { Button } from "@/design/atoms/Button";
import { InlineNotice } from "@/design/molecules/InlineNotice";
import { LabeledSwitch } from "@/design/molecules/fields";
import { SettingsGroup } from "@/design/templates/SettingsLayout";
import { ConnectionList } from "@/features/connections/ConnectionList";
import { StorageRecovery } from "@/features/preferences/StorageRecovery";
import { usePreferences } from "@/features/preferences/usePreferences";
import { errorText } from "@/i18n/labels";
import { useTexts } from "@/i18n/react";

/** Nothing on this page is mandatory. Finishing without a connection is fine. */
export function FirstRunPage({ onFinished }: { onFinished: () => void }) {
  const { t } = useTexts();
  const { error, run } = useAction();
  const { storage } = useAppState();
  const { preferences, update } = usePreferences(run);

  async function finish() {
    if (await update({ onboardingCompleted: true })) onFinished();
  }

  return (
    <main className="h-full overflow-y-auto bg-surface p-6">
      <div className="mx-auto grid max-w-xl gap-5">
        <h1 className="m-0 text-page font-semibold">{t("firstRun.title")}</h1>
        <p>{t("firstRun.intro")}</p>
        <StorageRecovery health={storage} run={run} />
        <ConnectionList run={run} />
        <SettingsGroup title={t("firstRun.alerts")}>
          <LabeledSwitch
            label={t("notifications.enable")}
            hint={t("notifications.enableHint")}
            value={preferences.alertsEnabled}
            onChange={(alertsEnabled) => void update({ alertsEnabled })}
          />
        </SettingsGroup>
        {error && <InlineNotice role="alert">{errorText(t, error)}</InlineNotice>}
        <div>
          <Button variant="primary" onPress={() => void finish()}>
            {t("firstRun.finish")}
          </Button>
        </div>
      </div>
    </main>
  );
}

/** Shown once, right after the setup. */
export function TrayLocationPage({ onStay }: { onStay: () => void }) {
  const { t } = useTexts();
  const { run } = useAction();
  const gateway = useGateway();
  return (
    <main className="grid h-full content-center overflow-y-auto bg-surface p-6">
      <div className="mx-auto grid max-w-md gap-4">
        <h1 className="m-0 text-page font-semibold">{t("firstRun.doneTitle")}</h1>
        <p>{t("firstRun.doneText")}</p>
        <div className="flex flex-wrap gap-2">
          <Button variant="primary" onPress={() => void run(() => gateway.showPanel())}>
            {t("firstRun.openPanel")}
          </Button>
          <Button onPress={onStay}>{t("firstRun.stay")}</Button>
        </div>
      </div>
    </main>
  );
}
