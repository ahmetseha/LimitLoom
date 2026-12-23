import type { Language, ViewState } from "@/bridge/contract";
import { StateStore } from "@/bridge/stateStore";
import { App } from "@/app/App";
import { createI18n, type Resources } from "@/i18n";
import type { FakeGateway } from "./fakeGateway";

const LOCALES: Record<Language, string> = { tr: "tr-TR", en: "en-US", de: "de-DE" };

export const inLanguage = (state: ViewState, language: Language): ViewState => ({ ...state, locale: { language, locale: LOCALES[language] } });

/** The production tree on top of a fake core. */
export async function createApp(gateway: FakeGateway, options: { catalogs?: Resources; direction?: "ltr" | "rtl" } = {}) {
  const store = await StateStore.connect(gateway);
  const i18n = await createI18n(gateway.state.locale.language, options.catalogs);
  return <App gateway={gateway} store={store} i18n={i18n} direction={options.direction ?? "ltr"} />;
}
