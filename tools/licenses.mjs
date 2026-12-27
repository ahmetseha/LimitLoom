// License texts of everything that ships inside the app: Rust crates and npm packages.
import { execFileSync } from "node:child_process";
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { dirname } from "node:path";
import { cargoEnvironment, root } from "./environment.mjs";

const TARGET = "x86_64-pc-windows-msvc";
const LICENSE_FILE = /^(licen[cs]e|copying|notice|unlicense)/i;

function texts(directory) {
  return readdirSync(directory, { withFileTypes: true })
    .filter((entry) => entry.isFile() && LICENSE_FILE.test(entry.name))
    .map((entry) => readFileSync(`${directory}/${entry.name}`, "utf8").replaceAll("\r\n", "\n").trim());
}

/** Crates that are linked into the app. Build tools and other platforms are left out. */
function crates() {
  const output = execFileSync("cargo", ["metadata", "--locked", "--format-version", "1", "--filter-platform", TARGET], {
    cwd: `${root}/src-tauri`,
    env: cargoEnvironment(),
    encoding: "utf8",
    maxBuffer: 1 << 28,
  });
  const { packages, resolve } = JSON.parse(output);
  const nodes = new Map(resolve.nodes.map((node) => [node.id, node]));
  const reached = new Set();
  const visit = (id) => {
    if (reached.has(id)) return;
    reached.add(id);
    for (const { pkg, dep_kinds: kinds } of nodes.get(id).deps) if (kinds.some(({ kind }) => kind === null)) visit(pkg);
  };
  visit(resolve.root);
  return packages
    .filter(({ id, source }) => reached.has(id) && source !== null)
    .map(({ name, version, license, repository, manifest_path: manifest }) => ({ name, version, license, source: repository, texts: texts(dirname(manifest)) }));
}

function npmPackages() {
  const { packages } = JSON.parse(readFileSync(`${root}/package-lock.json`, "utf8"));
  return Object.entries(packages)
    .filter(([path, entry]) => path !== "" && !entry.dev && !entry.optional && !path.includes("/@types/") && existsSync(`${root}/${path}`))
    .map(([path]) => {
      const { name, version, license, repository } = JSON.parse(readFileSync(`${root}/${path}/package.json`, "utf8"));
      return { name, version, license, source: repository?.url ?? repository, texts: texts(`${root}/${path}`) };
    });
}

/** Equal texts appear once, below the list of packages that use them. */
export function format(packages) {
  const sorted = [...packages].sort((a, b) => a.name.localeCompare(b.name, "en") || a.version.localeCompare(b.version, "en"));
  const label = ({ name, version }) => `${name} ${version}`.trim();
  const users = new Map();
  for (const entry of sorted) for (const text of entry.texts) users.set(text, [...(users.get(text) ?? []), label(entry)]);
  const list = sorted.map((entry) => `${label(entry)}: ${entry.license ?? "see source"}${entry.source ? `, ${entry.source}` : ""}`);
  const line = "=".repeat(80);
  return [...users].reduce((result, [text, names]) => `${result}\n${line}\n${names.join(", ")}\n${line}\n\n${text}\n`, `${list.join("\n")}\n`);
}

export function licenses() {
  const own = readFileSync(`${root}/LICENSE`, "utf8").trim();
  const loader = { name: "Microsoft WebView2 loader", version: "", license: "BSD-3-Clause", texts: [readFileSync(`${root}/tools/webview2-loader-license.txt`, "utf8").trim()] };
  return `Limitloom\n\n${own}\n\nLimitloom contains the following software.\n\n${format([...crates(), ...npmPackages(), loader])}`;
}
