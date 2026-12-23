import { createContext, use, useCallback, useState, useSyncExternalStore, type ReactNode } from "react";
import type { AppErrorCode, ViewState } from "./contract";
import { errorCode, type Gateway } from "./gateway";
import type { StateStore } from "./stateStore";

interface Bridge {
  gateway: Gateway;
  store: StateStore;
}

const BridgeContext = createContext<Bridge | null>(null);

export function BridgeProvider({ gateway, store, children }: Bridge & { children: ReactNode }) {
  const [bridge] = useState({ gateway, store });
  return <BridgeContext value={bridge}>{children}</BridgeContext>;
}

function useBridge(): Bridge {
  const bridge = use(BridgeContext);
  if (!bridge) throw new Error("BridgeProvider is missing");
  return bridge;
}

export const useGateway = () => useBridge().gateway;
export const useStateStore = () => useBridge().store;

export function useAppState(): ViewState {
  const { store } = useBridge();
  return useSyncExternalStore(store.subscribe, store.get);
}

/** Runs one user action and keeps its readable failure until the next one starts. */
export function useAction() {
  const [error, setError] = useState<AppErrorCode | null>(null);
  const run = useCallback(async (action: () => Promise<unknown>): Promise<boolean> => {
    setError(null);
    try {
      await action();
      return true;
    } catch (failure) {
      setError(errorCode(failure));
      return false;
    }
  }, []);
  return { error, run };
}
