// The two steps around the installer build of a release (.github/workflows/release.yml):
//   node tools/release.mjs prepare v1.2.3    checks the tag, writes the license file and build settings
//   node tools/release.mjs collect           writes the files of the GitHub release to release/files
import { createHash } from "node:crypto";
import { copyFileSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { pathToFileURL } from "node:url";
import { root } from "./environment.mjs";
import { licenses } from "./licenses.mjs";

/** Part of the public download address. Links on other sites depend on it. */
export const INSTALLER = "Limitloom-Setup.exe";
const REPOSITORY = "https://github.com/ahmetseha/LimitLoom";

const { version } = JSON.parse(readFileSync(`${root}/package.json`, "utf8"));
const output = `${root}/release`;

export function tagProblem(tag, expected) {
  return tag === `v${expected}` ? null : `Tag ${tag} does not belong to version ${expected}`;
}

/** Settings that only a release has. Paths are relative to src-tauri. */
export const buildSettings = (publicKey) => ({
  bundle: { createUpdaterArtifacts: true, resources: { "../release/LICENSES.txt": "LICENSES.txt" } },
  plugins: { updater: { pubkey: publicKey, endpoints: [] } },
});

/** Installed apps read this file to find a new version. */
export const updateManifest = (released, signature, date) => ({
  version: released,
  pub_date: date.toISOString(),
  platforms: { "windows-x86_64": { signature: signature.trim(), url: `${REPOSITORY}/releases/download/v${released}/${INSTALLER}` } },
});

function prepare(tag) {
  const problem = tagProblem(tag, version);
  if (problem) throw new Error(problem);
  const publicKey = process.env.LIMITLOOM_UPDATE_PUBLIC_KEY;
  if (!publicKey || !process.env.TAURI_SIGNING_PRIVATE_KEY) {
    throw new Error("The update key is missing. Without it, people who install this version never get an update. See docs/releasing.md");
  }
  rmSync(output, { recursive: true, force: true });
  mkdirSync(`${output}/files`, { recursive: true });
  writeFileSync(`${output}/LICENSES.txt`, licenses());
  writeFileSync(`${output}/tauri.json`, JSON.stringify(buildSettings(publicKey)));
}

function collect() {
  const built = `${root}/src-tauri/target/release/bundle/nsis/Limitloom_${version}_x64-setup.exe`;
  const files = `${output}/files`;
  const manifest = updateManifest(version, readFileSync(`${built}.sig`, "utf8"), new Date());
  copyFileSync(built, `${files}/${INSTALLER}`);
  const hash = createHash("sha256").update(readFileSync(built)).digest("hex");
  writeFileSync(`${files}/${INSTALLER}.sha256`, `${hash}  ${INSTALLER}\n`);
  writeFileSync(`${files}/latest.json`, `${JSON.stringify(manifest, null, 2)}\n`);
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const [step, tag] = process.argv.slice(2);
  if (step === "prepare") prepare(tag);
  else if (step === "collect") collect();
  else throw new Error("Use: prepare <tag> | collect");
}
