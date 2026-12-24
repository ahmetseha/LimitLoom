import { expect, test } from "@playwright/test";
import { expectAccessible, expectNoOverflow, open } from "./open";

test.use({ viewport: { width: 760, height: 620 } });

const LONG = { pseudo: "" };

test("every settings page is accessible and fits", async ({ page }) => {
  for (const query of [{ theme: "black", lang: "tr" }, { theme: "light", lang: "de" }]) {
    await open(page, { surface: "settings", ...query });
    for (const section of await page.locator("nav button").all()) {
      await section.click();
      await expect(section).toHaveAttribute("aria-current", "page");
      await expectNoOverflow(page);
      await expectAccessible(page);
    }
  }
});

test("settings with long texts fit into the smallest window", async ({ page }) => {
  await page.setViewportSize({ width: 560, height: 480 });
  await open(page, { surface: "settings", theme: "black", ...LONG });
  for (const section of await page.locator("nav button").all()) {
    await section.click();
    await expectNoOverflow(page);
  }
});

test("first run is accessible", async ({ page }) => {
  await open(page, { surface: "settings", scenario: "firstRun", theme: "light", lang: "tr" });
  await expect(page).toHaveScreenshot("first-run.png");
  await expectAccessible(page);
});

test("connections that wait for the user are accessible", async ({ page }) => {
  for (const [state, theme] of [["installed", "black"], ["foreign", "light"]] as const) {
    await open(page, { surface: "settings", scenario: "connecting", theme, lang: "tr" });
    await page.evaluate((found) => Object.assign((window as unknown as { fake: object }).fake, { statusLine: found }), state);
    await page.locator("nav button").nth(1).click();
    for (const summary of await page.locator("summary").all()) await summary.click();
    await expectNoOverflow(page);
    await expectAccessible(page);
  }
  await page.setViewportSize({ width: 560, height: 480 });
  await expectNoOverflow(page);
});

test("the connection list", async ({ page }) => {
  await open(page, { surface: "settings", scenario: "connecting", theme: "black", lang: "tr" });
  await page.locator("nav button").nth(1).click();
  await expect(page).toHaveScreenshot("connections.png");
});

test("the development catalog renders all component states", async ({ page }) => {
  await page.setViewportSize({ width: 780, height: 1400 });
  await page.goto("/catalog.html");
  await expect(page.getByRole("meter").first()).toBeVisible();
  await expect(page).toHaveScreenshot("catalog.png", { fullPage: true });
});
