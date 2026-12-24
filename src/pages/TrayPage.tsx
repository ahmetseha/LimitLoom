import { useEffect, useRef, useState } from "react";
import brand from "@/brand.json";
import { useAction, useAppState, useGateway } from "@/bridge/react";
import { IconButton } from "@/design/atoms/IconButton";
import { Mark } from "@/design/atoms/Mark";
import { TrayLayout } from "@/design/templates/TrayLayout";
import { Dashboard } from "@/features/dashboard/Dashboard";
import { visibleInstants } from "@/features/dashboard/present";
import { ProviderDetail } from "@/features/dashboard/ProviderDetail";
import { useNow } from "@/i18n/useNow";
import { MeasurementBar } from "@/features/measurement/MeasurementBar";
import { errorText, providerName } from "@/i18n/labels";
import { useTexts } from "@/i18n/react";

export function TrayPage({ visible }: { visible: boolean }) {
  const state = useAppState();
  const gateway = useGateway();
  const { t, format } = useTexts();
  const { error, run } = useAction();
  const now = useNow(visible, visibleInstants(state));
  const [openId, setOpenId] = useState<string | null>(null);
  const backButton = useRef<HTMLButtonElement>(null);
  const headers = useRef(new Map<string, HTMLButtonElement>());
  const returnTo = useRef<string | null>(null);

  const provider = state.providers.find((candidate) => candidate.descriptor.id === openId && candidate.enabled);
  const detailId = provider?.descriptor.id ?? null;
  const context = {
    t,
    format,
    now,
    valueMode: state.preferences.valueMode,
    thresholds: state.preferences.thresholds,
    measurement: state.measurement,
  };

  // Focus follows the view: to the back button, and back to the header it came from.
  useEffect(() => {
    if (detailId) {
      returnTo.current = detailId;
      backButton.current?.focus();
    } else if (returnTo.current) {
      headers.current.get(returnTo.current)?.focus();
      returnTo.current = null;
    }
  }, [detailId]);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key !== "Escape" || event.defaultPrevented) return;
      if (detailId) setOpenId(null);
      else void gateway.hidePanel();
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [detailId, gateway]);

  const enabled = state.providers.filter((candidate) => candidate.enabled);
  // Event sources have nothing to fetch, so they do not animate or enable a refresh.
  const pullable = enabled.filter((candidate) => candidate.descriptor.kind === "pull");
  const refresh = (id: string) => void run(() => gateway.refreshProvider(id));
  const openSettings = (section: "general" | "connections") => void run(() => gateway.openSettings(section));
  return (
    <TrayLayout
      onHeightChange={(height) => void gateway.resizePanel(height)}
      header={
        <>
          {provider ? (
            <IconButton ref={backButton} icon="back" label={t("panel.back")} onPress={() => setOpenId(null)} />
          ) : (
            <Mark />
          )}
          <h1 className="m-0 min-w-0 flex-1 text-title font-semibold">
            {provider ? providerName(t, provider.descriptor.id) : brand.name}
          </h1>
          {pullable.length > 0 && !provider && (
            <IconButton
              icon="refresh"
              label={t("panel.refresh")}
              busy={pullable.some((candidate) => candidate.operation === "loading" || candidate.operation === "refreshing")}
              disabled={!pullable.some((candidate) => candidate.canRefresh)}
              onPress={() => void run(() => gateway.refreshAll())}
            />
          )}
          <IconButton icon="settings" label={t("panel.settings")} onPress={() => openSettings("general")} />
        </>
      }
      footer={enabled.length > 0 && <MeasurementBar state={state} visible={visible} />}
    >
      {error && (
        <p role="alert" className="px-4 pt-3">
          {errorText(t, error)}
        </p>
      )}
      {provider ? (
        <ProviderDetail
          provider={provider}
          context={context}
          onRefresh={() => refresh(provider.descriptor.id)}
          onOpenSettings={() => openSettings("connections")}
        />
      ) : (
        <Dashboard
          state={state}
          context={context}
          onOpenDetails={setOpenId}
          onOpenSettings={openSettings}
          onRefresh={refresh}
          headerRef={(id) => (element) => {
            if (element) headers.current.set(id, element);
            else headers.current.delete(id);
          }}
        />
      )}
    </TrayLayout>
  );
}
