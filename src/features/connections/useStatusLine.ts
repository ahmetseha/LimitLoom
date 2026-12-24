import { useCallback, useEffect, useState } from "react";
import type { ProviderView, StatusLineSetup } from "@/bridge/contract";
import { useGateway } from "@/bridge/react";

/** Looks at the user's configuration again whenever the connection changes. */
export function useStatusLine({ descriptor, enabled, status }: ProviderView) {
  const gateway = useGateway();
  const [setup, setSetup] = useState<StatusLineSetup | null>(null);
  const { id, method } = descriptor;

  const load = useCallback(async () => {
    if (method === "statusLine") setSetup(await gateway.getStatusLineSetup(id));
  }, [gateway, id, method]);

  useEffect(() => {
    const check = () => void load().catch(() => undefined);
    check();
    // The user may have edited the file in the meantime.
    window.addEventListener("focus", check);
    return () => window.removeEventListener("focus", check);
  }, [load, enabled, status]);

  return { setup, reload: load };
}
