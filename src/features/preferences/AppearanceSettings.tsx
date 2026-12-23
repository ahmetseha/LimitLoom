import type { ThemePreference, ValueMode } from "@/bridge/contract";
import { SegmentedField } from "@/design/molecules/fields";
import { SettingsGroup } from "@/design/templates/SettingsLayout";
import { useTexts } from "@/i18n/react";
import { usePreferences, type RunAction } from "./usePreferences";

const THEMES: readonly ThemePreference[] = ["system", "black", "light"];
const VALUE_MODES: readonly ValueMode[] = ["remaining", "used"];

export function AppearanceSettings({ run }: { run: RunAction }) {
  const { t } = useTexts();
  const { preferences, update } = usePreferences(run);
  return (
    <SettingsGroup>
      <SegmentedField
        label={t("appearance.theme")}
        value={preferences.theme}
        options={THEMES.map((value) => ({ value, label: t(`appearance.themes.${value}`) }))}
        onChange={(theme) => void update({ theme })}
      />
      <SegmentedField
        label={t("appearance.valueMode")}
        hint={t("appearance.valueModeHint")}
        value={preferences.valueMode}
        options={VALUE_MODES.map((value) => ({ value, label: t(`appearance.valueModes.${value}`) }))}
        onChange={(valueMode) => void update({ valueMode })}
      />
    </SettingsGroup>
  );
}
