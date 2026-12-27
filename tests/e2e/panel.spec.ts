import { expect, test } from "@playwright/test";
import { expectAccessible, expectNoOverflow, open } from "./open";

for (const lang of ["tr", "en", "de"]) {
  for (const theme of ["black", "light"]) {
    for (const scenario of ["ready", "missing", "critical"]) {
      test(`${scenario}, ${lang}, ${theme}`, async ({ page }) => {
        await open(page, { lang, theme, scenario });
        await expect(page).toHaveScreenshot(`${scenario}-${lang}-${theme}.png`);
        await expectNoOverflow(page);
        await expectAccessible(page);
      });
    }
  }
}

for (const scenario of ["all", "empty", "connecting", "stale", "reset", "invalid", "loading", "failure", "storage", "unfamiliar", "measuring", "finished"]) {
  test(`state ${scenario} is accessible and fits`, async ({ page }) => {
    for (const theme of ["black", "light"]) {
      await open(page, { scenario, theme, lang: "de" });
      await expectNoOverflow(page);
      await expectAccessible(page);
    }
  });
}

test("system mode follows Windows without a reload", async ({ page }) => {
  await page.emulateMedia({ colorScheme: "light" });
  await open(page, { theme: "system" });
  await expect(page.locator("html")).toHaveAttribute("data-theme", "light");
  await page.emulateMedia({ colorScheme: "dark" });
  await expect(page.locator("html")).toHaveAttribute("data-theme", "black");
});

test("forced colors keep meters and marks visible", async ({ page }) => {
  await page.emulateMedia({ forcedColors: "active" });
  await open(page, { scenario: "measuring", lang: "en" });
  await expect(page).toHaveScreenshot("forced-colors.png");
});

test("text that is 40 % longer still fits", async ({ page }) => {
  for (const scenario of ["measuring", "stale", "failure", "finished"]) {
    await open(page, { pseudo: "", scenario, theme: "black" });
    await expectNoOverflow(page);
  }
  await open(page, { pseudo: "", scenario: "critical", theme: "black" });
  await expect(page).toHaveScreenshot("pseudo.png");
});

test("right to left mirrors the layout and the meters", async ({ page }) => {
  await open(page, { rtl: "", scenario: "measuring", theme: "light", lang: "en" });
  await expectNoOverflow(page);
  const [track, fill] = await Promise.all([page.locator(".meter").first().boundingBox(), page.locator(".meter-fill").first().boundingBox()]);
  expect(fill!.x + fill!.width).toBeCloseTo(track!.x + track!.width, 0);
  await expect(page).toHaveScreenshot("rtl.png");
});

for (const [scale, width] of [["125 %", 288], ["200 %", 220]] as const) {
  test(`enlarged text or a narrow area at ${scale} loses nothing`, async ({ page }) => {
    await page.setViewportSize({ width, height: 420 });
    await open(page, { scenario: "measuring", lang: "de" });
    await expectNoOverflow(page);
    await page.getByRole("meter").last().scrollIntoViewIfNeeded();
    await expect(page.getByRole("meter").last()).toBeInViewport();
  });
}

test("keyboard order follows reading order with a visible focus", async ({ page }) => {
  await open(page, { lang: "en", scenario: "ready", theme: "black" });
  const order: string[] = [];
  for (let step = 0; step < 6; step += 1) {
    await page.keyboard.press("Tab");
    order.push(await page.evaluate(() => document.activeElement?.getAttribute("aria-label") ?? document.activeElement?.textContent ?? ""));
    expect(await page.evaluate(() => getComputedStyle(document.activeElement!).outlineStyle)).toBe("solid");
  }
  expect(order.map((name) => name.slice(0, 6))).toEqual(["CodexP", "Claude", "Connec", "Start ", "Refres", "Settin"]);
  for (let step = 0; step < 4; step += 1) await page.keyboard.press("Shift+Tab");
  await expect(page).toHaveScreenshot("focus.png");
});

test("an experimental theme needs nothing but its token block", async ({ page }) => {
  await open(page, { scenario: "critical", lang: "en" });
  await page.addStyleTag({
    content: `[data-theme="experiment"] { color-scheme: light; --color-canvas: #fbf3e2; --color-surface: #fffaf0; --color-surface-raised: #f3e9d2;
      --color-separator: #d9cba9; --color-control-border: #6d5f3f; --color-text: #221c0d; --color-text-muted: #5b4f33; --color-accent: #5a3fa0;
      --color-on-accent: #ffffff; --color-meter-track: #e5dabd; --color-warning: #7a4a00; --color-danger: #9c1f1f; --color-focus: #0b57b0; }`,
  });
  await page.locator("html").evaluate((element) => (element.dataset.theme = "experiment"));
  await expect(page.locator(".meter-fill").nth(1)).toHaveCSS("background-color", "rgb(90, 63, 160)");
  await expectAccessible(page);
});
