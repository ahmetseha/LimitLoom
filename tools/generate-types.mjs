// Writes the TypeScript contract, or fails with `--check` if it is out of date.
import { execFileSync } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";
import { cargoEnvironment, root } from "./environment.mjs";

const target = `${root}/src/bridge/contract.ts`;
const generated = execFileSync(
  "cargo",
  ["run", "--quiet", "--locked", "-p", "limitloom-core", "--example", "export-types"],
  { cwd: `${root}/src-tauri`, env: cargoEnvironment(), encoding: "utf8" },
);
if (!process.argv.includes("--check")) {
  writeFileSync(target, generated);
} else if (readFileSync(target, "utf8").replaceAll("\r\n", "\n") !== generated) {
  console.error("src/bridge/contract.ts is out of date. Run `npm run types`.");
  process.exit(1);
}
