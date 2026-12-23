import { createContext, use, useMemo, type ReactNode } from "react";
import { useTranslation } from "react-i18next";
import { createFormatter, type Formatter } from "./format";
import type { Translate } from "./index";

const FormatterContext = createContext<Formatter | null>(null);

export function FormatterProvider({ locale, children }: { locale: string; children: ReactNode }) {
  const { t } = useTranslation();
  const formatter = useMemo(() => createFormatter(locale, t), [locale, t]);
  return <FormatterContext value={formatter}>{children}</FormatterContext>;
}

export function useTexts(): { t: Translate; format: Formatter } {
  const { t } = useTranslation();
  const format = use(FormatterContext);
  if (!format) throw new Error("FormatterProvider is missing");
  return { t, format };
}
