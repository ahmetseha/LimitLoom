import { createI18n } from "./index";
import { createFormatter, untilNextMinuteChange } from "./format";
import { windowLabel } from "./labels";

const NOW = Date.parse("2030-01-01T00:00:00Z");
const MINUTE = 60;
const iso = (seconds: number) => new Date(NOW + seconds * 1000).toISOString();
/** Locale data may use narrow or non-breaking spaces. */
const plain = (text: string) => text.replace(/[\u00a0\u202f]/g, " ");

async function texts(locale: string) {
  const { t } = await createI18n(locale.split("-")[0]!);
  return { t, format: createFormatter(locale, t) };
}

describe("reset texts", () => {
  test.each([
    ["tr-TR", 8040, "2 sa. 14 dk. sonra yenilenir"],
    ["en-US", 8040, "Resets in 2 hr 14 min"],
    ["de-DE", 8040, "Zurücksetzung in 2 Std. 14 Min."],
    ["tr-TR", 3 * 86400, "3 gün sonra yenilenir"],
    ["en-US", 86400, "Resets in 1 day"],
    ["de-DE", 3 * 86400, "Zurücksetzung in 3 Tagen"],
    ["de-DE", 86400 + 7200, "Zurücksetzung in 1 Tag 2 Std."],
    ["tr-TR", 59, "1 dakikadan az sürede yenilenir"],
    ["en-US", 0, "Resets in less than 1 min"],
  ])("%s, %d s", async (locale, seconds, expected) => {
    const { format } = await texts(locale);
    expect(plain(format.resetsIn(iso(seconds), NOW))).toBe(expected);
  });
});

test.each([
  ["tr-TR", "1 dakika", "2 dakika", "5 saat", "7 gün"],
  ["en-US", "1 minute", "2 minutes", "5 hours", "7 days"],
  ["de-DE", "1 Minute", "2 Minuten", "5 Stunden", "7 Tage"],
])("%s window lengths use the right plural", async (locale, one, two, hours, week) => {
  const { format } = await texts(locale);
  const lengths = [MINUTE, 2 * MINUTE, 300 * MINUTE, 10_080 * MINUTE].map((seconds) => plain(format.windowLength(seconds)));
  expect(lengths).toEqual([one, two, hours, week]);
});

describe("percent", () => {
  test("follows the locale", async () => {
    expect((await texts("tr-TR")).format.percent(76)).toBe("%76");
    expect((await texts("en-US")).format.percent(76)).toBe("76%");
    expect(plain((await texts("de-DE")).format.percent(23.55))).toBe("23,6 %");
  });

  test("does not turn almost empty or almost full into empty or full", async () => {
    const { format } = await texts("en-US");
    expect(format.percent(0)).toBe("0%");
    expect(format.percent(0.04)).toBe("less than 0.1%");
    expect(format.percent(99.97)).toBe("99.9%");
    expect(format.percent(100)).toBe("100%");
    expect((await texts("tr-TR")).format.percent(0.04)).toBe("%0,1 altında");
  });
});

test("ages and dates follow locale, region and time zone", async () => {
  const { format } = await texts("en-GB");
  expect(format.age(iso(-30), NOW)).toBe("Just now");
  // A clock that is slightly ahead must not produce a negative age.
  expect(format.age(iso(30), NOW)).toBe("Just now");
  expect(format.age(iso(-18 * MINUTE), NOW)).toMatch(/^18 min/);
  // 21:30Z is after midnight in Istanbul, the time zone of the tests.
  expect(format.dateTime("2030-01-01T21:30:00Z")).toMatch(/2 Jan 2030.*00:30/);
  expect((await texts("en-US")).format.dateTime("2030-01-01T21:30:00Z")).toMatch(/12:30\sAM/);
});

test("a slot without a duration gets no invented name", async () => {
  const { t, format } = await texts("tr-TR");
  expect(windowLabel({ slot: "secondary", durationSeconds: null }, t, format)).toBe("İkincil limit");
  expect(windowLabel({ slot: "primary", durationSeconds: 900 }, t, format)).toBe("15 dakika");
});

test("the next render happens when a shown minute changes", () => {
  expect(untilNextMinuteChange(NOW, [iso(90)])).toBe(30_005);
  expect(untilNextMinuteChange(NOW, [iso(-50)])).toBe(10_005);
  expect(untilNextMinuteChange(NOW, [])).toBe(60_000);
});

test("missing keys are loud during development", async () => {
  const { t } = await createI18n("en");
  expect(() => t("nope" as never)).toThrow("Missing translation");
});
