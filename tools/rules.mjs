// Project rules as pure functions, so tests can also prove that they fail when broken.

/** What each source folder may import. Design layers only import lower layers. */
const LAYERS = [
  ["src/design/atoms", ["src/design/cx"]],
  ["src/design/molecules", ["src/design/cx", "src/design/atoms"]],
  ["src/design/organisms", ["src/design/cx", "src/design/atoms", "src/design/molecules"]],
  ["src/design/templates", ["src/design/cx", "src/design/atoms", "src/design/molecules", "src/design/organisms"]],
  ["src/design", []],
  ["src/i18n", ["src/bridge/contract"]],
  ["src/bridge", ["src/brand"]],
  ["src/features", ["src/design", "src/i18n", "src/bridge", "src/brand"]],
  ["src/pages", ["src/features", "src/design", "src/i18n", "src/bridge", "src/brand"]],
  ["src/app", ["src/pages", "src/features", "src/design", "src/i18n", "src/bridge", "src/brand"]],
];
/** Views that must work for any provider without knowing one. */
const PROVIDER_NEUTRAL = ["src/design", "src/features/dashboard", "src/features/measurement", "src/pages"];
const TAURI_ALLOWED = ["src/bridge", "src/app/main.tsx"];

const under = (path, folder) => path === folder || path.startsWith(`${folder}/`) || path.replace(/\.\w+$/, "") === folder;
const withoutComments = (text) => text.replace(/\/\*[\s\S]*?\*\//g, "").replace(/(^|\s)\/\/.*$/gm, "$1");

function resolve(from, specifier) {
  if (specifier.startsWith("@/")) return `src/${specifier.slice(2)}`;
  if (!specifier.startsWith(".")) return null;
  const parts = from.split("/").slice(0, -1);
  for (const part of specifier.split("/")) {
    if (part === "..") parts.pop();
    else if (part !== ".") parts.push(part);
  }
  return parts.join("/");
}

/** @param {Record<string, string>} files path relative to the project -> source */
export function architectureProblems(files) {
  const problems = [];
  const graph = new Map();
  for (const [path, source] of Object.entries(files)) {
    if (path.startsWith("src/test/") || /\.test\.\w+$/.test(path)) continue;
    const text = withoutComments(source);
    const layer = LAYERS.find(([folder]) => under(path, folder));
    if (!layer) {
      problems.push(`${path}: belongs to no known layer`);
      continue;
    }
    const targets = [];
    for (const [, specifier] of text.matchAll(/(?:from|import)\s*\(?\s*"([^"]+)"/g)) {
      if (specifier.startsWith("@tauri-apps/") && !TAURI_ALLOWED.some((folder) => under(path, folder) || path === folder)) {
        problems.push(`${path}: only the bridge may import ${specifier}`);
      }
      const target = resolve(path, specifier);
      if (target === null) continue;
      targets.push(target);
      // Neighbours in the same folder may work together. Features may not reach into each other.
      const home = layer[0] === "src/features" ? path.split("/").slice(0, 3).join("/") : layer[0];
      if (!under(target, home) && !layer[1].some((folder) => under(target, folder))) {
        problems.push(`${path}: must not import ${target}`);
      }
    }
    graph.set(path.replace(/\.tsx?$/, ""), targets);
    if (PROVIDER_NEUTRAL.some((folder) => under(path, folder)) && /["'`][^"'`\n]*(codex|claude)[^"'`\n]*["'`]/i.test(text)) {
      problems.push(`${path}: must not name a provider`);
    }
  }
  return [...problems, ...cycles(graph)];
}

function cycles(graph) {
  const found = [];
  const done = new Set();
  const visit = (node, trail) => {
    if (trail.includes(node)) return void found.push(`Import cycle: ${[...trail.slice(trail.indexOf(node)), node].join(" -> ")}`);
    if (done.has(node) || !graph.has(node)) return;
    for (const next of graph.get(node)) visit(next, [...trail, node]);
    done.add(node);
  };
  for (const node of graph.keys()) visit(node, []);
  return found;
}

function flatten(node, prefix = "") {
  return Object.entries(node).flatMap(([key, value]) => (typeof value === "string" ? [[prefix + key, value]] : flatten(value, `${prefix}${key}.`)));
}

const placeholders = (text) => [...new Set(text.match(/\{+\w+\}+/g) ?? [])].sort().join();

/** @param {Record<string, object>} catalogs language -> catalog */
export function localeProblems(catalogs, sources = null) {
  const problems = [];
  const [[reference, base], ...others] = Object.entries(catalogs);
  const expected = new Map(flatten(base));
  for (const [language, catalog] of [[reference, base], ...others]) {
    const actual = new Map(flatten(catalog));
    for (const key of expected.keys()) if (!actual.has(key)) problems.push(`${language}: missing ${key}`);
    for (const [key, text] of actual) {
      if (!expected.has(key)) problems.push(`${language}: unknown ${key}`);
      else if (placeholders(text) !== placeholders(expected.get(key))) problems.push(`${language}: different placeholders in ${key}`);
      if (text.trim() === "") problems.push(`${language}: empty ${key}`);
    }
    // Every plural form a language uses must exist, not only the English ones.
    const categories = new Intl.PluralRules(language).resolvedOptions().pluralCategories;
    for (const key of actual.keys()) {
      const plural = /^(.*)_other$/.exec(key);
      for (const category of plural ? categories : []) {
        if (!actual.has(`${plural[1]}_${category}`)) problems.push(`${language}: missing plural ${plural[1]}_${category}`);
      }
    }
  }
  if (sources !== null) {
    const used = [...sources.matchAll(/["`]([\w-]+(?:\.[\w-]*)*\.?)(\$\{)?/g)];
    for (const key of expected.keys()) {
      const plain = key.replace(/_(zero|one|two|few|many|other)$/, "");
      const isUsed = used.some(([, literal, dynamic]) => (dynamic ? literal.endsWith(".") && plain.startsWith(literal) : literal === plain));
      if (!isUsed) problems.push(`${reference}: unused ${key}`);
    }
  }
  return problems;
}

function luminance(hex) {
  const [r, g, b] = [1, 3, 5].map((index) => {
    const value = parseInt(hex.slice(index, index + 2), 16) / 255;
    return value <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

export function contrast(first, second) {
  const [light, dark] = [luminance(first), luminance(second)].sort((a, b) => b - a);
  return (light + 0.05) / (dark + 0.05);
}

const TEXT = 4.5;
const GRAPHIC = 3;
const backgrounds = ["canvas", "surface", "surface-raised"];
const PAIRS = [
  ...["text", "text-muted", "accent", "warning", "danger"].flatMap((role) => backgrounds.map((back) => [role, back, TEXT])),
  ["on-accent", "accent", TEXT],
  ...["control-border", "focus"].flatMap((role) => backgrounds.map((back) => [role, back, GRAPHIC])),
  ...["accent", "warning", "danger"].map((role) => [role, "meter-track", GRAPHIC]),
];

/** Resolved semantic roles per theme. */
export function readThemes(css) {
  const block = (selector) => new Map([...(css.split(`${selector} {`)[1]?.split("\n}")[0] ?? "").matchAll(/--([\w-]+):\s*([^;]+);/g)].map(([, name, value]) => [name, value]));
  const primitives = block(":root");
  const names = [...css.matchAll(/^\[data-theme="([\w-]+)"\] \{/gm)].map(([, name]) => name);
  return new Map(
    names.map((name) => {
      const roles = [...block(`[data-theme="${name}"]`)].filter(([role]) => role.startsWith("color-"));
      return [name, new Map(roles.map(([role, value]) => [role.slice(6), primitives.get(/^var\(--([\w-]+)\)$/.exec(value)?.[1])]))];
    }),
  );
}

export function tokenProblems(css) {
  const problems = [];
  const themes = readThemes(css);
  const allRoles = new Set([...themes.values()].flatMap((roles) => [...roles.keys()]));
  for (const [theme, roles] of themes) {
    for (const role of allRoles) if (!roles.get(role)) problems.push(`${theme}: ${role} is missing or does not use a primitive`);
    for (const [front, back, minimum] of PAIRS) {
      if (!roles.get(front) || !roles.get(back)) continue;
      const ratio = contrast(roles.get(front), roles.get(back));
      if (ratio < minimum) problems.push(`${theme}: ${front} on ${back} is ${ratio.toFixed(2)}, needs ${minimum}`);
    }
  }
  return problems;
}
