import type { Translate } from "./index";

const MINUTE = 60;
const HOUR = 60 * MINUTE;
const DAY = 24 * HOUR;

/** All locale dependent output. Sentences come from the catalogs, numbers from `Intl`. */
export type Formatter = ReturnType<typeof createFormatter>;

export function createFormatter(locale: string, t: Translate) {
  const percentFormat = new Intl.NumberFormat(locale, { style: "percent", maximumFractionDigits: 1 });
  const precisePercent = new Intl.NumberFormat(locale, { style: "percent", maximumFractionDigits: 3 });
  const pointFormat = new Intl.NumberFormat(locale, { maximumFractionDigits: 1 });
  const relative = new Intl.RelativeTimeFormat(locale, { numeric: "always", style: "short" });
  const dateTime = new Intl.DateTimeFormat(locale, { dateStyle: "medium", timeStyle: "short" });
  const units = new Map<string, Intl.NumberFormat>();

  function unit(value: number, name: "day" | "hour" | "minute", unitDisplay: "long" | "short"): string {
    const id = `${name}-${unitDisplay}`;
    let format = units.get(id);
    if (!format) {
      format = new Intl.NumberFormat(locale, { style: "unit", unit: name, unitDisplay });
      units.set(id, format);
    }
    return format.format(value);
  }

  /** At most two units, for example `2 hr 14 min`. */
  function duration(seconds: number, display: "long" | "short"): string {
    const days = Math.floor(seconds / DAY);
    const hours = Math.floor((seconds % DAY) / HOUR);
    const minutes = Math.floor((seconds % HOUR) / MINUTE);
    const parts = [
      days > 0 && unit(days, "day", display),
      hours > 0 && unit(hours, "hour", display),
      days === 0 && (minutes > 0 || hours === 0) && unit(minutes, "minute", display),
    ];
    return parts.filter(Boolean).join(" ");
  }

  return {
    /** Never shows a small remainder as nothing or an almost full quota as full. */
    percent(value: number): string {
      if (value > 0 && value < 0.1) {
        return t("number.lessThan", { value: percentFormat.format(0.001) });
      }
      const shown = value > 99.9 && value < 100 ? 99.9 : value;
      return percentFormat.format(shown / 100);
    },

    precisePercent: (value: number) => precisePercent.format(value / 100),
    points: (value: number) => pointFormat.format(value),
    dateTime: (at: string) => dateTime.format(new Date(at)),
    dateTimeRange: (from: string, to: string) => dateTime.formatRange(new Date(from), new Date(to)),

    /** Length of a limit window, for example `5 hours`. */
    windowLength: (seconds: number) =>
      // A week is announced as days by the providers. Whole days need no hours.
      seconds < DAY || seconds % DAY !== 0 ? duration(seconds, "long") : unit(seconds / DAY, "day", "long"),

    elapsed(milliseconds: number): string {
      const seconds = Math.floor(milliseconds / 1000);
      return seconds < MINUTE ? t("time.lessThanMinute") : duration(seconds, "short");
    },

    age(at: string, now: number): string {
      const seconds = Math.floor((now - Date.parse(at)) / 1000);
      if (seconds < MINUTE) return t("time.now");
      if (seconds < HOUR) return relative.format(-Math.floor(seconds / MINUTE), "minute");
      if (seconds < DAY) return relative.format(-Math.floor(seconds / HOUR), "hour");
      return relative.format(-Math.floor(seconds / DAY), "day");
    },

    /** Time until `at` without a sentence around it. */
    until(at: string, now: number): string {
      const seconds = Math.floor((Date.parse(at) - now) / 1000);
      return seconds < MINUTE ? t("time.lessThanMinute") : duration(seconds, "short");
    },

    resetsIn(at: string, now: number): string {
      const seconds = Math.floor((Date.parse(at) - now) / 1000);
      if (seconds < MINUTE) return t("quota.resetsInMoments");
      if (seconds < DAY) return t("quota.resetsIn", { duration: duration(seconds, "short") });
      const count = Math.floor(seconds / DAY);
      const hours = Math.floor((seconds % DAY) / HOUR);
      return hours === 0
        ? t("quota.resetsInDays", { count })
        : t("quota.resetsInDaysAndHours", { count, hours: unit(hours, "hour", "short") });
    },
  };
}

/** Milliseconds until one of the shown minute values changes. */
export function untilNextMinuteChange(now: number, instants: readonly string[]): number {
  const waits = instants.map((instant) => {
    const distance = Date.parse(instant) - now;
    const within = ((distance % 60_000) + 60_000) % 60_000;
    // The displayed value changes just after a full minute has passed.
    return within + 5;
  });
  return Math.max(250, Math.min(60_000, ...waits));
}
