import "@/design/tokens/index.css";
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { I18nextProvider } from "react-i18next";
import { StateStore } from "@/bridge/stateStore";
import { createTauriGateway } from "@/bridge/tauriGateway";
import { createI18n } from "@/i18n";
import { App } from "./App";
import { BootError } from "./BootError";

const root = createRoot(document.getElementById("root")!);
const gateway = createTauriGateway(new URLSearchParams(window.location.search));

try {
  const store = await StateStore.connect(gateway);
  const i18n = await createI18n(store.get().locale.language);
  root.render(
    <StrictMode>
      <App gateway={gateway} store={store} i18n={i18n} />
    </StrictMode>,
  );
} catch {
  // Without the core only the browser knows the language and the color scheme.
  const i18n = await createI18n(navigator.language.split("-")[0] ?? "en");
  const dark = window.matchMedia("(prefers-color-scheme: dark)").matches;
  document.documentElement.dataset.theme = dark ? "black" : "light";
  root.render(
    <I18nextProvider i18n={i18n}>
      <BootError />
    </I18nextProvider>,
  );
  void gateway.surfaceReady().catch(() => undefined);
}
