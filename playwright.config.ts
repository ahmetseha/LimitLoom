import { defineConfig } from "@playwright/test";

/** Browser tests of the production components on a fake core. The packaged app is checked separately (docs/testing.md). */
export default defineConfig({
  testDir: "tests/e2e",
  fullyParallel: true,
  forbidOnly: !!process.env.CI,
  reporter: "list",
  // Fonts and text rendering belong to Windows, so there is one set of references.
  snapshotPathTemplate: "{testDir}/references/{arg}{ext}",
  expect: { toHaveScreenshot: { maxDiffPixelRatio: 0.002, animations: "disabled" } },
  use: { baseURL: "http://localhost:5317", viewport: { width: 360, height: 560 }, timezoneId: "Europe/Istanbul", locale: "en-US" },
  webServer: { command: "npm run dev", url: "http://localhost:5317/harness.html", reuseExistingServer: !process.env.CI },
});
