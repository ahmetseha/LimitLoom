import { existsSync } from "node:fs";
import { delimiter } from "node:path";
import { fileURLToPath } from "node:url";

export const root = fileURLToPath(new URL("..", import.meta.url)).replace(/\\/g, "/").replace(/\/$/, "");

/** Uses the project-local toolchain if there is one, otherwise the installed Rust. */
export function cargoEnvironment() {
  const local = `${root}/.toolchain`;
  if (!existsSync(`${local}/cargo`)) return process.env;
  const pathKey = Object.keys(process.env).find((key) => key.toLowerCase() === "path") ?? "PATH";
  return {
    ...process.env,
    RUSTUP_HOME: `${local}/rustup`,
    CARGO_HOME: `${local}/cargo`,
    [pathKey]: [`${local}/cargo/bin`, `${local}/mingw64/bin`, process.env[pathKey]].join(delimiter),
  };
}
