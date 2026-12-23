import type { Preferences } from "@/bridge/contract";
import { useAppState, useGateway } from "@/bridge/react";

export type RunAction = (action: () => Promise<unknown>) => Promise<boolean>;

/**
 * Controls always show the stored value. A rejected change therefore falls back to the
 * previous value by itself, and `run` reports the reason.
 */
export function usePreferences(run: RunAction) {
  const { preferences, preferencesVersion } = useAppState();
  const gateway = useGateway();
  const update = (change: Partial<Preferences>) =>
    run(() => gateway.savePreferences({ ...preferences, ...change }, preferencesVersion));
  return { preferences, update };
}
