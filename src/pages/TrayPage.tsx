import { useEffect, useRef, useState } from "react";
import brand from "@/brand.json";
import { useAction, useAppState, useGateway } from "@/bridge/react";
import { Button } from "@/design/atoms/Button";
import { IconButton } from "@/design/atoms/IconButton";
import { InlineNotice } from "@/design/molecules/InlineNotice";
import { TrayLayout } from "@/design/templates/TrayLayout";
import { ConnectionList } from "@/features/connections/ConnectionList";
import { ConnectionNotice } from "@/features/connections/ConnectionNotice";
import { Dashboard } from "@/features/dashboard/Dashboard";
import { oldestReading, visibleInstants } from "@/features/dashboard/present";
import { ProviderDetail } from "@/features/dashboard/ProviderDetail";
import { MeasurementBar } from "@/features/measurement/MeasurementBar";
import { errorText, providerName } from "@/i18n/labels";
import { useTexts } from "@/i18n/react";
import { useNow } from "@/i18n/useNow";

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

  const enabled = state.providers.filter((candidate) => candidate.enabled);
  const provider = enabled.find((candidate) => candidate.descriptor.id === openId);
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

  // Every opening starts fresh, without the focus ring of the last visit.
  useEffect(() => {
    if (!visible && document.activeElement instanceof HTMLElement) document.activeElement.blur();
  }, [visible]);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key !== "Escape" || event.defaultPrevented) return;
      if (detailId) setOpenId(null);
      else void gateway.hidePanel();
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [detailId, gateway]);

  const oldest = oldestReading(enabled);
  const { phase, canStart } = state.measurement;
  const openSettings = (section: "general" | "connections") => void run(() => gateway.openSettings(section));
  const notice = (candidate: (typeof enabled)[number]) => <ConnectionNotice provider={candidate} run={run} />;
  return (
    <TrayLayout
      onHeightChange={(height) => void gateway.resizePanel(height)}
      header={
        provider && (
          <>
            <IconButton ref={backButton} icon="back" label={t("panel.back")} onPress={() => setOpenId(null)} />
            <h1 className="m-0 min-w-0 flex-1 text-title font-semibold">{providerName(t, provider.descriptor.id)}</h1>
          </>
        )
      }
      footer={
        <>
          {phase !== "idle" && <MeasurementBar state={state} visible={visible} run={run} />}
          <div className="flex min-h-(--bar-height) items-center gap-1 ps-4 pe-2">
            <p className="min-w-0 flex-1 text-small text-muted">{oldest && t("panel.updated", { age: format.age(oldest, now) })}</p>
            {enabled.length > 0 && (
              <>
                <IconButton icon="add" label={t("panel.addTool")} onPress={() => openSettings("connections")} />
                {phase === "idle" && (
                  <IconButton
                    icon="clock"
                    label={t(canStart ? "measurement.start" : "measurement.unavailable")}
                    disabled={!canStart}
                    onPress={() => void run(() => gateway.startMeasurement())}
                  />
                )}
                <IconButton
                  icon="refresh"
                  label={t("panel.refresh")}
                  busy={enabled.some((candidate) => candidate.operation === "loading" || candidate.operation === "refreshing")}
                  disabled={!enabled.some((candidate) => candidate.canRefresh)}
                  onPress={() => void run(() => gateway.refreshAll())}
                />
              </>
            )}
            <IconButton icon="settings" label={t("panel.settings")} onPress={() => openSettings("general")} />
          </div>
        </>
      }
    >
      {!provider && <h1 className="sr-only">{brand.name}</h1>}
      {error && (
        <p role="alert" className="px-4 pt-3 text-danger">
          {errorText(t, error)}
        </p>
      )}
      {state.storage !== "ok" && !provider && (
        <div className="border-b border-separator px-4 py-3">
          <InlineNotice action={<Button onPress={() => openSettings("general")}>{t("panel.settings")}</Button>}>{t("panel.storageProblem")}</InlineNotice>
        </div>
      )}
      {provider && (
        <ProviderDetail
          provider={provider}
          context={context}
          notice={notice(provider)}
          onRefresh={() => void run(() => gateway.refreshProvider(provider.descriptor.id))}
        />
      )}
      {!provider && enabled.length > 0 && (
        <Dashboard
          providers={enabled}
          context={context}
          renderNotice={notice}
          onOpenDetails={setOpenId}
          headerRef={(id) => (element) => {
            if (element) headers.current.set(id, element);
            else headers.current.delete(id);
          }}
        />
      )}
      {enabled.length === 0 && (
        <section className="grid gap-3 p-4">
          <div>
            <h2 className="m-0 text-title font-semibold">{t("panel.emptyTitle")}</h2>
            <p className="text-muted">{t("panel.emptyText")}</p>
          </div>
          <ConnectionList run={run} />
        </section>
      )}
    </TrayLayout>
  );
}
