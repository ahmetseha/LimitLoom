// Runs the Tauri CLI with the project's own toolchain.
import { spawnSync } from "node:child_process";
import { cargoEnvironment, root } from "./environment.mjs";

const env = cargoEnvironment();
const [command = "dev", ...rest] = process.argv.slice(2);

const result = spawnSync(process.execPath, [`${root}/node_modules/@tauri-apps/cli/tauri.js`, command, ...rest], { env, cwd: root, stdio: "inherit" });
process.exit(result.status ?? 1);
