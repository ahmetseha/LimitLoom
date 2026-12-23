import { useEffect, useState } from "react";
import { untilNextMinuteChange } from "./format";

/** Current time for relative texts. Renders only when a shown minute changes. */
export function useNow(active: boolean, instants: readonly string[]): number {
  const [now, setNow] = useState(() => Date.now());
  const key = instants.join();
  useEffect(() => {
    if (!active) return;
    let timer = 0;
    const tick = () => {
      const current = Date.now();
      setNow(current);
      timer = window.setTimeout(tick, untilNextMinuteChange(current, key === "" ? [] : key.split(",")));
    };
    tick();
    return () => window.clearTimeout(timer);
  }, [active, key]);
  return now;
}
