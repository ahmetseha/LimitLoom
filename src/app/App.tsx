import type { i18n } from "i18next";
import { useEffect, useLayoutEffect, useState, useSyncExternalStore } from "react";
import { I18nextProvider } from "react-i18next";
import type { ThemePreference } from "@/bridge/contract";
import { BridgeProvider, useAppState, useGateway } from "@/bridge/react";
import type { Gateway } from "@/bridge/gateway";
import type { StateStore } from "@/bridge/stateStore";
import { FormatterProvider } from "@/i18n/react";
import { FirstRunPage, TrayLocationPage } from "@/pages/FirstRunPage";
import { SettingsPage } from "@/pages/SettingsPage";
import { TrayPage } from "@/pages/TrayPage";

interface AppProps {
  gateway: Gateway;
  store: StateStore;
  i18n: i18n;
  direction?: "ltr" | "rtl";
}

export function App({ gateway, store, i18n: instance, direction = "ltr" }: AppProps) {
  return (
    <BridgeProvider gateway={gateway} store={store}>
      <I18nextProvider i18n={instance}>
        <Window i18n={instance} direction={direction} />
      </I18nextProvider>
    </BridgeProvider>
  );
}

function Window({ i18n: instance, direction }: { i18n: i18n; direction: "ltr" | "rtl" }) {
  const { preferences, locale } = useAppState();
  const { surface } = useGateway();
  useTheme(preferences.theme);

  useLayoutEffect(() => {
    document.documentElement.lang = locale.locale;
    document.documentElement.dir = direction;
    // Catalogs are bundled, so the change is complete before the next paint.
    if (instance.resolvedLanguage !== locale.language) void instance.changeLanguage(locale.language);
  }, [instance, locale, direction]);

  return <FormatterProvider locale={locale.locale}>{surface === "panel" ? <Panel /> : <Settings />}</FormatterProvider>;
}

/** Lets the core show the window once the first themed frame exists. */
function useSurfaceReady(ready: boolean) {
  const gateway = useGateway();
  useEffect(() => {
    if (!ready) return;
    // Two frames: the first one has been painted when the second starts.
    let frame = requestAnimationFrame(() => {
      frame = requestAnimationFrame(() => void gateway.surfaceReady());
    });
    // Hidden windows may not produce frames at all.
    const timer = window.setTimeout(() => void gateway.surfaceReady(), 200);
    return () => {
      cancelAnimationFrame(frame);
      window.clearTimeout(timer);
    };
  }, [gateway, ready]);
}

function Panel() {
  const gateway = useGateway();
  const [visible, setVisible] = useState(false);
  const [subscribed, setSubscribed] = useState(false);
  // Otherwise the first opening could happen before anyone listens.
  useSurfaceReady(subscribed);
  useEffect(() => {
    let stop: (() => void) | undefined;
    let closed = false;
    void gateway.onPanelVisibility(setVisible).then((unsubscribe) => {
      if (closed) return unsubscribe();
      stop = unsubscribe;
      setSubscribed(true);
    });
    return () => {
      closed = true;
      stop?.();
    };
  }, [gateway]);
  return <TrayPage visible={visible} />;
}

function Settings() {
  const { onboardingCompleted } = useAppState().preferences;
  const [justFinished, setJustFinished] = useState(false);
  useSurfaceReady(true);
  if (!onboardingCompleted) return <FirstRunPage onFinished={() => setJustFinished(true)} />;
  if (justFinished) return <TrayLocationPage onStay={() => setJustFinished(false)} />;
  return <SettingsPage />;
}

const darkMode = () => window.matchMedia("(prefers-color-scheme: dark)");

function useTheme(preference: ThemePreference) {
  const systemIsDark = useSyncExternalStore(
    (listener) => {
      const query = darkMode();
      query.addEventListener("change", listener);
      return () => query.removeEventListener("change", listener);
    },
    () => darkMode().matches,
  );
  const theme = preference === "system" ? (systemIsDark ? "black" : "light") : preference;
  useLayoutEffect(() => {
    document.documentElement.dataset.theme = theme;
  }, [theme]);
}
