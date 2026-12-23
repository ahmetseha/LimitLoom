// Development server only: harness.html?surface=panel&scenario=ready&lang=tr&theme=black
import "@/design/tokens/index.css";
import { createRoot } from "react-dom/client";
import type { Language, ThemePreference } from "@/bridge/contract";
import { FakeGateway } from "../fakeGateway";
import { scenarios, type ScenarioName } from "../fixtures";
import { createApp, inLanguage } from "../mount";
import { pseudoResources } from "../pseudo";

declare global {
  interface Window {
    fake: FakeGateway;
  }
}

const query = new URLSearchParams(window.location.search);
const pseudo = query.has("pseudo");
const language = pseudo ? "en" : ((query.get("lang") ?? "tr") as Language);
const state = inLanguage(scenarios[(query.get("scenario") ?? "ready") as ScenarioName], language);
const gateway = new FakeGateway(
  { ...state, preferences: { ...state.preferences, theme: (query.get("theme") ?? "system") as ThemePreference } },
  { surface: query.get("surface") === "settings" ? "settings" : "panel" },
);
window.fake = gateway;

const app = await createApp(gateway, {
  ...(pseudo && { catalogs: pseudoResources }),
  direction: query.has("rtl") ? "rtl" : "ltr",
});
createRoot(document.getElementById("root")!).render(app);
