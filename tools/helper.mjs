import { execFileSync } from "node:child_process";
import { copyFileSync, mkdirSync } from "node:fs";
import { root } from "./environment.mjs";

/** Builds the Claude Code helper and puts it where Tauri expects bundled programs. */
export function prepareHelper(env, release) {
  const cwd = `${root}/src-tauri`;
  execFileSync("cargo", ["build", "--locked", "-p", "claude-bridge", ...(release ? ["--release"] : [])], { cwd, env, stdio: "inherit" });
  const host = /host: (\S+)/.exec(execFileSync("rustc", ["-vV"], { cwd, env, encoding: "utf8" }))[1];
  mkdirSync(`${cwd}/binaries`, { recursive: true });
  copyFileSync(`${cwd}/target/${release ? "release" : "debug"}/limitloom-claude-bridge.exe`, `${cwd}/binaries/limitloom-claude-bridge-${host}.exe`);
}
