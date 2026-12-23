// Renders every icon from one path definition. Run `node tools/generate-icons.mjs` after
// changing the mark. The results are committed, so builds do not need a browser.
import { mkdirSync, writeFileSync } from "node:fs";
import { chromium } from "@playwright/test";

const MARK = '<path d="M6 3v11h9M18 21V10H9" transform="skewX(-10)" transform-origin="12 12"/>';
const TRAY_SIZES = [16, 20, 24, 32, 48];
const TASKBARS = { dark: "#FFFFFF", light: "#182022" };
// The level is carried by the shape of the badge. Color only supports it.
const BADGES = {
  normal: "",
  low: { dark: "#EEB76F", light: "#875200", shape: '<circle cx="19" cy="5" r="3.6"/>' },
  critical: { dark: "#FF8D87", light: "#B33432", shape: '<path d="M18 0l6 6-6 6-6-6z"/>' },
};

const traySvg = (size, taskbar, level) => {
  const badge = BADGES[level];
  const width = size <= 20 ? 3 : 2.6;
  // A gap around the badge separates it from the mark at every size.
  const mask = badge
    ? `<mask id="m"><rect width="24" height="24" fill="#fff"/><g fill="#000" stroke="#000" stroke-width="3">${badge.shape}</g></mask>`
    : "";
  return `<svg xmlns="http://www.w3.org/2000/svg" width="${size}" height="${size}" viewBox="0 0 24 24">${mask}
    <g fill="none" stroke="${TASKBARS[taskbar]}" stroke-width="${width}" ${badge ? 'mask="url(#m)"' : ""}>${MARK}</g>
    ${badge ? `<g fill="${badge[taskbar]}">${badge.shape}</g>` : ""}</svg>`;
};

const appSvg = (size) => `<svg xmlns="http://www.w3.org/2000/svg" width="${size}" height="${size}" viewBox="0 0 48 48">
  <rect x="2" y="2" width="44" height="44" rx="10" fill="#101214"/>
  <g transform="translate(10.5 10.5) scale(1.125)" fill="none" stroke="#80D7CB" stroke-width="${size <= 24 ? 3.4 : 2.8}">${MARK}</g></svg>`;

const browser = await chromium.launch();
const page = await browser.newPage();
const render = async (svg, size) => {
  await page.setViewportSize({ width: size, height: size });
  await page.setContent(`<style>*{margin:0}svg{display:block}</style>${svg}`);
  return page.screenshot({ omitBackground: true });
};

const icons = new URL("../src-tauri/icons/", import.meta.url);
mkdirSync(new URL("tray/", icons), { recursive: true });
for (const size of TRAY_SIZES)
  for (const taskbar of Object.keys(TASKBARS))
    for (const level of Object.keys(BADGES))
      writeFileSync(new URL(`tray/${level}-${taskbar}-${size}.png`, icons), await render(traySvg(size, taskbar, level), size));

const images = [];
for (const size of [16, 20, 24, 32, 48, 64, 128, 256]) images.push([size, await render(appSvg(size), size)]);
await browser.close();
writeFileSync(new URL("icon.png", icons), images.at(-1)[1]);

// ICO container with PNG entries.
const header = Buffer.alloc(6 + images.length * 16);
header.writeUInt16LE(1, 2);
header.writeUInt16LE(images.length, 4);
let offset = header.length;
images.forEach(([size, png], index) => {
  const entry = 6 + index * 16;
  header.writeUInt8(size % 256, entry);
  header.writeUInt8(size % 256, entry + 1);
  header.writeUInt16LE(1, entry + 4);
  header.writeUInt16LE(32, entry + 6);
  header.writeUInt32LE(png.length, entry + 8);
  header.writeUInt32LE(offset, entry + 12);
  offset += png.length;
});
writeFileSync(new URL("icon.ico", icons), Buffer.concat([header, ...images.map(([, png]) => png)]));
