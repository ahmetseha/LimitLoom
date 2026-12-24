import { act, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { StrictMode } from "react";
import type { Language, ViewState } from "@/bridge/contract";
import { FakeGateway } from "@/test/fakeGateway";
import { NOW, scenarios } from "@/test/fixtures";
import { createApp, inLanguage } from "@/test/mount";

beforeEach(() => {
  vi.useFakeTimers({ shouldAdvanceTime: true, now: NOW });
});
afterEach(() => {
  vi.useRealTimers();
});

const user = userEvent.setup({ advanceTimers: (ms) => vi.advanceTimersByTime(ms) });

async function open(state: ViewState, { language = "tr" as Language, surface = "panel" as "panel" | "settings", section = "general" as "general" | "connections" } = {}) {
  const gateway = new FakeGateway(inLanguage(state, language), { surface, section });
  const view = render(<StrictMode>{await createApp(gateway)}</StrictMode>);
  await act(async () => vi.advanceTimersByTime(250));
  return { gateway, ...view };
}

const meters = () => screen.getAllByRole("meter").map((meter) => [meter.getAttribute("aria-valuenow"), meter.getAttribute("aria-valuetext")]);

describe("panel", () => {
  test("shows both sources with remaining values", async () => {
    await open(scenarios.ready);
    expect(meters()).toEqual([["76", "%76 kaldı"], ["64", "%64 kaldı"], ["12", "%12 kaldı"], ["42", "%42 kaldı"]]);
    expect(screen.getByRole("meter", { name: "5 saat, Az kaldı" })).toBeInTheDocument();
    expect(screen.getByText(/2 sa\. 14 dk\. sonra yenilenir/)).toBeInTheDocument();
  });

  test("used mode flips label, number and fill but not the risk", async () => {
    const preferences = { ...scenarios.ready.preferences, valueMode: "used" as const };
    await open({ ...scenarios.ready, preferences });
    expect(meters()[2]).toEqual(["88", "%88 kullanıldı"]);
    expect(screen.getByText(/Az kaldı/)).toBeInTheDocument();
  });

  test("zero, missing and waiting are different", async () => {
    await open(scenarios.critical);
    expect(screen.getByRole("meter", { name: "5 saat, Tükendi" })).toHaveAttribute("aria-valuenow", "0");
    document.body.innerHTML = "";
    await open(scenarios.missing);
    expect(screen.getByText("—")).toBeInTheDocument();
    expect(screen.getByText(/Değer yok/)).toBeInTheDocument();
    expect(screen.getByText(/Claude Code’u aç ve bir mesaj gönder/)).toBeInTheDocument();
    expect(screen.getAllByRole("meter")).toHaveLength(1);
  });

  test("a stale number has words, an age and no meter", async () => {
    await open(scenarios.stale, { language: "en" });
    expect(screen.getAllByRole("meter")).toHaveLength(2);
    expect(screen.getAllByText(/Stale data/)).toHaveLength(2);
    expect(screen.getAllByText(/Last reading: 18 min\. ago/)).toHaveLength(2);
  });

  test("details open in place, Escape closes them and focus returns", async () => {
    const { gateway } = await open(scenarios.unfamiliar, { language: "de" });
    expect(screen.getByRole("button", { name: "2 weitere Limitgruppen" })).toBeInTheDocument();
    const header = screen.getByRole("button", { name: /experiment/ });
    await user.click(header);
    expect(screen.getByRole("button", { name: "Zurück" })).toHaveFocus();
    expect(screen.getAllByRole("meter")).toHaveLength(3);
    expect(screen.getAllByText("Zeitpunkt der Zurücksetzung nicht gemeldet")).toHaveLength(3);
    await user.keyboard("{Escape}");
    expect(screen.getByRole("button", { name: /experiment/ })).toHaveFocus();
    expect(gateway.calls).not.toContain("hidePanel");
    await user.keyboard("{Escape}");
    expect(gateway.calls).toContain("hidePanel");
  });

  test("a problem offers exactly one action and leaves the other source alone", async () => {
    const { gateway } = await open(scenarios.failure, { language: "en" });
    expect(screen.getByText(/Codex is signed out/)).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Sign in" }));
    expect(gateway.calls).toEqual(["openSettings connections"]);
    await user.click(screen.getByRole("button", { name: /^Codex/ }));
    expect(screen.getAllByRole("button", { name: /Sign in|Try again|Refresh now/ })).toHaveLength(1);
  });

  test("the meter shows how much of the window is left, and the details say it", async () => {
    const { container } = await open(scenarios.ready, { language: "en" });
    const moments = () => [...container.querySelectorAll<HTMLElement>(".meter-moment")].map((mark) => Math.round(Number.parseFloat(mark.style.insetInlineStart)));
    expect(moments()).toEqual([45, 43, 12, 71]);
    expect(container.querySelectorAll(".meter")[0]!.querySelectorAll(".meter-gap")).toHaveLength(4);
    expect(container.querySelectorAll(".meter")[1]!.querySelectorAll(".meter-gap")).toHaveLength(6);
    await user.click(screen.getByRole("button", { name: /^Codex/ }));
    expect(screen.getByText("Time left in this period: 45%")).toBeInTheDocument();
  });

  test("a running measurement marks the limits themselves", async () => {
    const { gateway, container } = await open(scenarios.measuring);
    expect(screen.getByRole("region", { name: "Ölçüm: 18 dk." })).toBeInTheDocument();
    expect(screen.getByText("7 yüzde puanı kullanıldı")).toBeInTheDocument();
    expect(screen.getByText("Limit yenilendi, fark hesaplanamaz")).toBeInTheDocument();
    expect(screen.getByText("Henüz yeni ölçüm yok · Başlangıç değeri: 18 dk. önce")).toBeInTheDocument();
    expect(screen.getByText(/4 yüzde puanı kullanıldı · Yerel oturumlardan bildirilen değişim/)).toBeInTheDocument();
    const marks = [...container.querySelectorAll<HTMLElement>(".meter-mark")].map((mark) => mark.style.insetInlineStart);
    expect(marks).toEqual(["76%", "12%"]);
    expect(container.querySelectorAll(".meter-moment")).toHaveLength(0);
    await user.click(screen.getByRole("button", { name: "Bitir" }));
    expect(gateway.calls).toEqual(["finishMeasurement"]);
  });

  test("a finished measurement compares two dated readings", async () => {
    const { gateway, container } = await open(scenarios.finished, { language: "en" });
    const summary = screen.getByRole("region", { name: "Measured: 18 min" });
    expect(within(summary).getAllByRole("listitem")).toHaveLength(4);
    expect(within(summary).getByText("7 percentage points used")).toBeInTheDocument();
    expect(within(summary).getAllByText(/Two readings: Jan 1, 2030, 2:42.*3:00/)).toHaveLength(2);
    expect(container.querySelectorAll(".meter-mark")).toHaveLength(0);
    await user.click(within(summary).getByRole("button"));
    expect(gateway.calls).toEqual(["dismissMeasurement"]);
  });

  test("a rejected action is explained and does not repeat itself", async () => {
    const { gateway } = await open(scenarios.ready, { language: "en" });
    gateway.failNext("nothingToMeasure");
    await user.click(screen.getByRole("button", { name: "Start measurement" }));
    expect(await screen.findByRole("alert")).toHaveTextContent("no current value to measure");
    expect(gateway.calls).toEqual(["startMeasurement"]);
  });

  test("nothing connected leads to the connections", async () => {
    const { gateway } = await open(scenarios.empty, { language: "en" });
    expect(screen.queryByRole("meter")).not.toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Refresh" })).not.toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Open connections" }));
    expect(gateway.calls).toEqual(["openSettings connections"]);
  });

  test("texts advance while visible and timers stop while hidden", async () => {
    const { gateway } = await open(scenarios.ready, { language: "en" });
    await act(async () => vi.advanceTimersByTime(61_000));
    expect(screen.getByText("Resets in 2 hr 12 min")).toBeInTheDocument();
    act(() => gateway.setVisible(false));
    const before = vi.getTimerCount();
    await act(async () => vi.advanceTimersByTime(300_000));
    expect(screen.getByText("Resets in 2 hr 12 min")).toBeInTheDocument();
    act(() => gateway.setVisible(true));
    expect(vi.getTimerCount()).toBeGreaterThan(before);
    expect(screen.getByText("Resets in 2 hr 7 min")).toBeInTheDocument();
  });

  test("Strict Mode and unmounting leave no subscription behind", async () => {
    const { gateway, unmount } = await open(scenarios.ready);
    expect(gateway.visibilityListeners.size).toBe(1);
    unmount();
    expect(gateway.visibilityListeners.size).toBe(0);
  });

  test("language and theme change without a restart", async () => {
    const { gateway } = await open(scenarios.ready);
    act(() => gateway.publish({ locale: { language: "de", locale: "de-AT" }, preferences: { ...scenarios.ready.preferences, theme: "light" } }));
    await waitFor(() => expect(screen.getAllByText(/Zurücksetzung in/)).toHaveLength(4));
    expect(document.documentElement).toHaveAttribute("lang", "de-AT");
    expect(document.documentElement).toHaveAttribute("data-theme", "light");
  });
});

describe("settings", () => {
  const settings = { surface: "settings", language: "en" } as const;

  test("first run needs no connection and explains the tray once", async () => {
    const { gateway } = await open(scenarios.firstRun, settings);
    const [codex, , gemini] = screen.getAllByRole("listitem");
    await user.click(within(codex!).getByRole("button", { name: "Connect" }));
    expect(gateway.calls).toEqual(["connection codex true"]);
    expect(within(gemini!).getByText("Not installed")).toBeInTheDocument();
    await user.click(within(gemini!).getByRole("button", { name: "Open installation page" }));
    expect(gateway.calls).toContain("openLink antigravityCli");
    await user.click(screen.getByRole("button", { name: "Finish setup" }));
    expect(await screen.findByRole("heading", { name: "Limitloom is in the system tray" })).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Go to settings" }));
    expect(screen.getByRole("navigation", { name: "Settings sections" })).toBeInTheDocument();
  });

  test("a failed save keeps the old value and says so", async () => {
    const { gateway } = await open(scenarios.ready, settings);
    await user.click(screen.getByRole("button", { name: "Appearance" }));
    gateway.failNext("saveFailed");
    await user.click(screen.getByRole("radio", { name: "Light" }));
    expect(await screen.findByRole("alert")).toHaveTextContent("Could not be saved");
    expect(screen.getByRole("radio", { name: "System" })).toBeChecked();
    await user.click(screen.getByRole("radio", { name: "Light" }));
    await waitFor(() => expect(screen.getByRole("radio", { name: "Light" })).toBeChecked());
    expect(screen.queryByRole("alert")).not.toBeInTheDocument();
  });

  test("invalid thresholds are explained and not sent", async () => {
    const { gateway } = await open(scenarios.ready, settings);
    await user.click(screen.getByRole("button", { name: "Notifications" }));
    const critical = screen.getByRole("spinbutton", { name: /Critical/ });
    await user.clear(critical);
    await user.type(critical, "30{Enter}");
    expect(critical).toBeInvalid();
    expect(gateway.calls).toEqual([]);
    await user.clear(critical);
    await user.type(critical, "10{Enter}");
    await waitFor(() => expect(gateway.state.preferences.thresholds).toEqual({ low: 20, critical: 10 }));
  });

  test("signing in starts, waits for the browser and can be cancelled", async () => {
    const { gateway } = await open(scenarios.connecting, { ...settings, section: "connections" });
    const [codex, , gemini] = screen.getAllByRole("listitem");
    expect(within(codex!).getByRole("status")).toHaveTextContent("Waiting for the browser");
    await user.click(within(codex!).getByRole("button", { name: "Cancel" }));
    await user.click(await within(codex!).findByRole("button", { name: "Sign in with ChatGPT" }));
    await user.click(within(gemini!).getByRole("button", { name: "Sign in with Google" }));
    expect(gateway.calls).toEqual(["cancelSignIn codex", "signIn codex", "signIn antigravity"]);
  });

  test("the connection says what happened to the user's status line", async () => {
    const { gateway } = await open(scenarios.connecting, { ...settings, section: "connections" });
    const claude = screen.getAllByRole("listitem")[1]!;
    const lookAgain = async (state: typeof gateway.statusLine) => {
      gateway.statusLine = state;
      await act(async () => void window.dispatchEvent(new Event("focus")));
    };
    expect(within(claude).getByRole("status")).toHaveTextContent("Waiting for the first value");
    await lookAgain("missing");
    await user.click(within(claude).getByRole("button", { name: "Connect" }));
    expect(gateway.calls).toEqual(["connection claude-code true"]);
    await lookAgain("foreign");
    expect(within(claude).getByText(/so it was not changed/)).toBeInTheDocument();
    expect(within(claude).getAllByText(/--quiet/)).toHaveLength(2);
    await lookAgain("unreadable");
    expect(within(claude).getByText(/"statusLine"/)).toBeInTheDocument();
    gateway.failNext("toolSettingsUnchanged");
    await user.click(within(claude).getByRole("button", { name: "Disconnect" }));
    expect(await screen.findByRole("alert")).toHaveTextContent("could not be removed");
  });

  test("tools can be reordered from the connection list", async () => {
    const { gateway } = await open(scenarios.ready, { ...settings, section: "connections" });
    await user.click(screen.getByRole("button", { name: "Move Claude Code up" }));
    await waitFor(() => expect(gateway.state.preferences.providerOrder).toEqual(["claude-code", "codex"]));
  });

  test("a damaged database is announced with a recovery", async () => {
    await open(scenarios.storage, settings);
    expect(screen.getByText("The settings database cannot be read.")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Continue with empty settings", hidden: false })).toBeInTheDocument();
  });
});
