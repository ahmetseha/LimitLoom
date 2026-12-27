import { useEffect, useState } from "react";
import brand from "@/brand.json";
import { useAction, useAppState, useGateway } from "@/bridge/react";
import { InlineNotice } from "@/design/molecules/InlineNotice";
import { SettingsLayout } from "@/design/templates/SettingsLayout";
import { ConnectionExplanations, ConnectionList } from "@/features/connections/ConnectionList";
import { AboutSettings } from "@/features/preferences/AboutSettings";
import { AppearanceSettings } from "@/features/preferences/AppearanceSettings";
import { GeneralSettings } from "@/features/preferences/GeneralSettings";
import { NotificationSettings } from "@/features/preferences/NotificationSettings";
import { PrivacySettings } from "@/features/preferences/PrivacySettings";
import { StorageRecovery } from "@/features/preferences/StorageRecovery";
import { errorText } from "@/i18n/labels";
import { useTexts } from "@/i18n/react";

const SECTIONS = ["general", "connections", "appearance", "notifications", "privacy", "about"] as const;
type Section = (typeof SECTIONS)[number];

export function SettingsPage() {
  const { t } = useTexts();
  const gateway = useGateway();
  const { storage } = useAppState();
  const { error, run } = useAction();
  const [section, setSection] = useState<Section>(gateway.initialSection);

  useEffect(() => {
    let stop: (() => void) | undefined;
    let closed = false;
    void gateway.onOpenSection(setSection).then((unsubscribe) => {
      if (closed) unsubscribe();
      else stop = unsubscribe;
    });
    return () => {
      closed = true;
      stop?.();
    };
  }, [gateway]);

  return (
    <SettingsLayout
      navigationLabel={t("settings.navigation")}
      sections={SECTIONS.map((id) => ({ id, label: t(`settings.sections.${id}`) }))}
      active={section}
      onSelect={setSection}
      notice={
        <>
          <StorageRecovery health={storage} run={run} />
          {error && <InlineNotice role="alert">{errorText(t, error)}</InlineNotice>}
        </>
      }
    >
      {section === "general" && <GeneralSettings run={run} />}
      {section === "connections" && (
        <>
          <ConnectionList run={run} sortable />
          <ConnectionExplanations />
        </>
      )}
      {section === "appearance" && <AppearanceSettings run={run} />}
      {section === "notifications" && <NotificationSettings run={run} />}
      {section === "privacy" && <PrivacySettings run={run} />}
      {section === "about" && <AboutSettings run={run} brand={brand} />}
    </SettingsLayout>
  );
}
