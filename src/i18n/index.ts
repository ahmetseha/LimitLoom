import { createInstance, type i18n, type ParseKeys, type TFunction } from "i18next";
import { initReactI18next } from "react-i18next";
import type { Language } from "@/bridge/contract";
import de from "./locales/de.json";
import en from "./locales/en.json";
import tr from "./locales/tr.json";

/** Languages the user can choose, in their own spelling. */
export const LANGUAGE_NAMES: Record<Language, string> = {
  tr: "Türkçe",
  en: "English",
  de: "Deutsch",
};

declare module "i18next" {
  interface CustomTypeOptions {
    defaultNS: "translation";
    resources: { translation: typeof en };
  }
}

export type Translate = TFunction;
export type TextKey = ParseKeys;
export type Resources = Record<string, { translation: object }>;

export const resources = { tr: { translation: tr }, en: { translation: en }, de: { translation: de } };

export async function createI18n(language: string, catalogs: Resources = resources): Promise<i18n> {
  const instance = createInstance();
  await instance.use(initReactI18next).init({
    lng: language,
    fallbackLng: "en",
    resources: catalogs,
    // React escapes. Escaping twice would damage names from providers.
    interpolation: { escapeValue: false },
    returnEmptyString: false,
    saveMissing: import.meta.env.DEV,
    missingKeyHandler: (_languages, _namespace, key, _fallback, _update, options: { defaultValue?: string }) => {
      // An explicit default marks a text as optional.
      if (options.defaultValue === undefined) throw new Error(`Missing translation: ${key}`);
    },
  });
  return instance;
}
