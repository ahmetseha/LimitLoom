// One reproducible check without network services, accounts or secrets.
// `npm run check` runs everything except the browser tests and the installer.
import { spawn } from "node:child_process";
import { readdirSync, readFileSync, realpathSync } from "node:fs";
import { cargoEnvironment, root } from "./environment.mjs";

const env = cargoEnvironment();
// `d:` and `D:` would load modules twice and break the unit tests.
const project = realpathSync.native(root);
const failed = [];

function run(name, command, cwd = project) {
  const started = Date.now();
  return new Promise((resolve) => {
    const child = spawn(command, { cwd, env, shell: true });
    let output = "";
    for (const stream of [child.stdout, child.stderr]) stream.on("data", (data) => (output += data));
    child.on("close", (code) => {
      console.log(`${code === 0 ? "ok  " : "FAIL"} ${name} (${((Date.now() - started) / 1000).toFixed(1)} s)`);
      if (code !== 0) {
        failed.push(name);
        console.log(output);
      }
      resolve();
    });
  });
}

/** Test data and developer pages must never reach users. */
function checkBundle() {
  const files = readdirSync(`${root}/dist`, { recursive: true, encoding: "utf8" });
  const text = files.filter((file) => /\.(js|html|css)$/.test(file)).map((file) => readFileSync(`${root}/dist/${file}`, "utf8")).join("\n");
  const found = ["harness", "catalog.html", "FakeGateway", "experiment-", "2030-01-01"].filter((word) => text.includes(word) || files.some((file) => file.includes(word)));
  console.log(found.length === 0 ? "ok   bundle without test data" : `FAIL bundle contains ${found.join(", ")}`);
  if (found.length > 0) failed.push("bundle");
}

const rust = `${root}/src-tauri`;
await Promise.all([
  // The app embeds the web files. Cargo commands lock their build folder.
  (async () => {
    await run("types and production build", "npm run build");
    if (failed.length > 0) return;
    checkBundle();
    await run("rustfmt", "cargo fmt --all --check", rust);
    await run("clippy", "cargo clippy --locked --workspace --all-targets -- -D warnings", rust);
    await run("cargo test", "cargo test --locked --workspace", rust);
    await run("generated contract", "node tools/generate-types.mjs --check");
  })(),
  run("lint", "npm run lint"),
  run("project rules", "node --test tools/rules.test.mjs tools/release.test.mjs"),
  run("unit tests", "npm test"),
]);

if (failed.length > 0) {
  console.error(`\nFailed: ${failed.join(", ")}`);
  process.exit(1);
}
console.log("\nAll checks passed.");
