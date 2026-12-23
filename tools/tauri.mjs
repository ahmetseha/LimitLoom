// Builds the Claude Code helper, then runs the Tauri CLI.
import { spawnSync } from "node:child_process";
import { cargoEnvironment, root } from "./environment.mjs";
import { prepareHelper } from "./helper.mjs";

const env = cargoEnvironment();
const [command = "dev", ...rest] = process.argv.slice(2);
if (command === "dev" || command === "build") prepareHelper(env, command === "build" && !rest.includes("--debug"));

const result = spawnSync(process.execPath, [`${root}/node_modules/@tauri-apps/cli/tauri.js`, command, ...rest], { env, cwd: root, stdio: "inherit" });
process.exit(result.status ?? 1);
