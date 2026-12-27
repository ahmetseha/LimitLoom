import AxeBuilder from "@axe-core/playwright";
import { expect, type Page } from "@playwright/test";

/** Opens the harness at a fixed time and fails on any page error. */
export async function open(page: Page, query: Record<string, string> = {}) {
  page.on("pageerror", (error) => {
    throw error;
  });
  await page.clock.setFixedTime(new Date("2030-01-01T00:00:00Z"));
  await page.goto(`/harness.html?${new URLSearchParams(query)}`);
  await page.locator("h1").waitFor();
  await page.evaluate(() => document.fonts.ready);
}

/** Nothing leaves the window sideways and no area scrolls sideways. Texts for screen readers only are not laid out. */
export async function expectNoOverflow(page: Page) {
  const outside = await page.evaluate(() =>
    [...document.querySelectorAll<HTMLElement>("#root *:not(pre, pre *, svg *, .sr-only)")]
      .filter((element) => {
        const { left, right, width } = element.getBoundingClientRect();
        const scrolls = getComputedStyle(element).overflowY === "auto" && element.scrollWidth > element.clientWidth;
        return width > 0 && (left < -0.5 || right > window.innerWidth + 0.5 || scrolls);
      })
      .map((element) => `${element.tagName} ${element.textContent?.slice(0, 40)}`),
  );
  expect(outside).toEqual([]);
}

export async function expectAccessible(page: Page) {
  const { violations } = await new AxeBuilder({ page }).analyze();
  expect(violations.map(({ id, nodes }) => `${id}: ${nodes.map((node) => node.html).join(" ")}`)).toEqual([]);
}
