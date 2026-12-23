import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import test from "node:test";
import { ESLint } from "eslint";
import { root } from "./environment.mjs";
import { architectureProblems, contrast, localeProblems, readThemes, tokenProblems } from "./rules.mjs";

const read = (path) => readFileSync(`${root}/${path}`, "utf8").replaceAll("\r\n", "\n");
const json = (path) => JSON.parse(read(path));
const list = (folder, pattern) =>
  readdirSync(`${root}/${folder}`, { recursive: true, withFileTypes: true })
    .filter((entry) => entry.isFile() && pattern.test(entry.name))
    .map((entry) => `${entry.parentPath.replaceAll("\\", "/")}/${entry.name}`.slice(root.length + 1));
const catalogs = (folder) => Object.fromEntries(["en", "tr", "de"].map((language) => [language, json(`src/i18n/${folder}/${language}.json`)]));

const sources = Object.fromEntries(list("src", /\.tsx?$/).map((path) => [path, read(path)]));
const production = Object.entries(sources).filter(([path]) => !path.startsWith("src/test/") && !path.includes(".test."));
const css = read("src/design/tokens/tokens.css");

test("layers, provider neutrality and Tauri access", () => assert.deepEqual(architectureProblems(sources), []));
test("texts are complete and used", () => {
  assert.deepEqual(localeProblems(catalogs("locales"), production.map(([, text]) => text).join("\n")), []);
  assert.deepEqual(localeProblems(catalogs("native")), []);
});
test("themes are complete and readable", () => assert.deepEqual(tokenProblems(css), []));

test("native window colors equal the canvas token", () => {
  const surface = read("src-tauri/src/platform/surface.rs");
  for (const [theme, roles] of readThemes(css)) {
    const bytes = roles.get("canvas").slice(1).toUpperCase().match(/../g).map((byte) => `0x${byte}`);
    assert.ok(surface.includes(`${theme.toUpperCase()}_CANVAS: Color = Color(${bytes.join(", ")}, 0xFF)`), theme);
  }
});

test("versions agree", () => {
  const version = json("package.json").version;
  assert.equal(json("src-tauri/tauri.conf.json").version, version);
  assert.match(read("src-tauri/Cargo.toml"), new RegExp(`^version = "${version.replaceAll(".", "\\.")}"$`, "m"));
});

test("the display name is not part of the data or update identity", () => {
  // Changing this identifier separates existing users from their data and updates.
  const identifier = "studio.seha.limitloom";
  const config = json("src-tauri/tauri.conf.json");
  assert.equal(config.identifier, identifier);
  assert.match(read("src-tauri/claude-bridge/src/lib.rs"), new RegExp(`APP_IDENTIFIER: &str = "${identifier}"`));
  assert.equal(config.productName, json("src/brand.json").name);
  // The name reaches Rust in one variable, and only visible titles use it.
  const users = list("src-tauri", /\.rs$/).filter((path) => !path.includes("/target/") && read(path).includes('env!("BRAND_NAME")'));
  assert.deepEqual(users.sort(), ["host", "panel", "settings_window", "tray"].map((name) => `src-tauri/src/platform/${name}.rs`));
});

test("update settings come only from the build environment", () => {
  // The plugin refuses to start without this section, even if everything is set in code.
  assert.deepEqual(json("src-tauri/tauri.conf.json").plugins.updater, { pubkey: "", endpoints: [] });
});

test("the content security policy allows no remote or inline code", () => {
  const { csp } = json("src-tauri/tauri.conf.json").app.security;
  assert.match(csp, /default-src 'none'; script-src 'self';/);
  assert.doesNotMatch(csp, /unsafe|https:|\*/);
});

// The rules themselves: each must fail for a violation.
const broken = (path, text) => architectureProblems({ [path]: text }).join();

test("architecture rules reject violations", () => {
  assert.match(broken("src/design/atoms/A.tsx", 'import { x } from "@/features/dashboard/present";'), /must not import/);
  assert.match(broken("src/design/atoms/A.tsx", 'import { x } from "../molecules/B";'), /must not import/);
  assert.match(broken("src/features/one/A.tsx", 'import { x } from "../two/B";'), /must not import/);
  assert.match(broken("src/pages/A.tsx", 'import { x } from "@/test/fixtures";'), /must not import/);
  assert.match(broken("src/features/one/A.ts", 'import { invoke } from "@tauri-apps/api/core";'), /only the bridge/);
  assert.match(broken("src/features/dashboard/A.tsx", 'if (id === "codex") return null;'), /name a provider/);
  assert.match(architectureProblems({ "src/i18n/a.ts": 'import "./b";', "src/i18n/b.ts": 'import "./a";' }).join(), /cycle/);
});

test("lint rejects visual values outside the tokens", async () => {
  const eslint = new ESLint({ cwd: root });
  const count = async (value) => {
    const [result] = await eslint.lintText(`export const x = ${value};\n`, { filePath: "src/design/atoms/Probe.ts" });
    return result.messages.filter((message) => message.ruleId === "no-restricted-syntax").length;
  };
  for (const value of ['"text-[#ff0000]"', '"p-[13px]"', "`bg-red-500`"]) assert.equal(await count(value), 1, value);
  assert.equal(await count('"bg-canvas text-ink p-4"'), 0);
});

test("locale rules reject violations", () => {
  const english = { a: { x_one: "{{count}} day", x_other: "{{count}} days" }, b: "Text" };
  assert.match(localeProblems({ en: english, tr: { a: { x_one: "gün", x_other: "{{count}} gün" }, b: "" } }).join(), /placeholders in a\.x_one.*empty b/);
  assert.match(localeProblems({ en: english, tr: { a: english.a } }).join(), /missing b/);
  assert.match(localeProblems({ en: english, pl: english }).join(), /missing plural a\.x_few/);
  assert.match(localeProblems({ en: english }, 't("a.x")').join(), /unused b/);
});

test("an extra language or theme is checked without a rule change", () => {
  assert.deepEqual(localeProblems({ ...catalogs("locales"), "en-XA": catalogs("locales").en }), []);
  const black = css.slice(css.indexOf('[data-theme="black"]'), css.indexOf('[data-theme="light"]'));
  assert.deepEqual(tokenProblems(`${css}\n${black.replace("black", "experiment")}`), []);
  assert.match(tokenProblems(css.replace("--color-focus: var(--blue-300);", "")).join(), /focus is missing/);
  assert.match(tokenProblems(css.replace("--ink-300: #b0b7ba", "--ink-300: #444444")).join(), /text-muted on canvas/);
  assert.equal(contrast("#000000", "#ffffff"), 21);
});
