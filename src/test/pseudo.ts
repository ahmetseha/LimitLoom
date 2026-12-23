import en from "@/i18n/locales/en.json";
import type { Resources } from "@/i18n";

const ACCENTS: Record<string, string> = { a: "å", e: "é", i: "î", o: "ö", u: "ü", s: "š", n: "ñ" };

/** About 40 % longer than English and clearly not a finished language. */
function stretch(text: string): string {
  const accented = text
    .split(/(\{\{.*?\}\})/)
    .map((part) => (part.startsWith("{{") ? part : part.replace(/[aeiousn]/g, (letter) => ACCENTS[letter] ?? letter)))
    .join("");
  return `[${accented}${" ·~".repeat(Math.ceil((text.length * 0.4) / 3))}]`;
}

function transform(node: object): object {
  return Object.fromEntries(Object.entries(node).map(([key, value]) => [key, typeof value === "string" ? stretch(value) : transform(value as object)]));
}

export const pseudoResources: Resources = { en: { translation: transform(en) } };
