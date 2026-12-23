import { useEffect, useState } from "react";
import type { AppInfo, UpdateStatus } from "@/bridge/contract";
import { useGateway } from "@/bridge/react";
import { Button } from "@/design/atoms/Button";
import { SettingsGroup } from "@/design/templates/SettingsLayout";
import { useTexts } from "@/i18n/react";
import type { RunAction } from "./usePreferences";

export function AboutSettings({ run, brand }: { run: RunAction; brand: { name: string; publisher: string } }) {
  const { t } = useTexts();
  const gateway = useGateway();
  const [info, setInfo] = useState<AppInfo | null>(null);
  const [status, setStatus] = useState<UpdateStatus | null>(null);

  useEffect(() => {
    let active = true;
    void run(async () => {
      const loaded = await gateway.getAppInfo();
      if (active) setInfo(loaded);
    });
    return () => {
      active = false;
    };
  }, [gateway, run]);

  if (!info) return null;
  return (
    <>
      <SettingsGroup title={brand.name}>
        <p className="select-text">{t("about.version", { version: info.version })}</p>
        <p>
          {t("about.description")} {t("about.independent")}
        </p>
        <p className="text-muted">{t("about.license", { publisher: brand.publisher })}</p>
      </SettingsGroup>
      <SettingsGroup>
        {info.updatesConfigured ? (
          <div className="flex flex-wrap items-center gap-3">
            <Button onPress={() => void run(async () => setStatus(await gateway.checkForUpdate()))}>{t("about.checkUpdates")}</Button>
            <span role="status">
              {status === "upToDate" && t("about.upToDate")}
              {status === "available" && t("about.updateAvailable")}
            </span>
            {status === "available" && (
              <Button variant="primary" onPress={() => void run(() => gateway.installUpdate())}>
                {t("about.install")}
              </Button>
            )}
          </div>
        ) : (
          <p className="text-muted">{t("about.updatesOff")}</p>
        )}
      </SettingsGroup>
    </>
  );
}
