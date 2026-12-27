import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { root } from "./environment.mjs";
import { format } from "./licenses.mjs";
import { INSTALLER, buildSettings, tagProblem, updateManifest } from "./release.mjs";

const read = (path) => readFileSync(`${root}/${path}`, "utf8");

test("a tag must name the version of the source", () => {
  assert.equal(tagProblem("v1.2.3", "1.2.3"), null);
  for (const tag of ["1.2.3", "v1.2.4", undefined]) assert.match(tagProblem(tag, "1.2.3"), /does not belong/);
});

test("the published download address stays the same in every place", () => {
  assert.equal(INSTALLER, "Limitloom-Setup.exe");
  const address = `https://github.com/ahmetseha/LimitLoom/releases/latest/download/${INSTALLER}`;
  for (const file of ["README.md", "README.tr.md", "docs/releasing.md"]) assert.ok(read(file).includes(address), file);
});

test("an update points to the installer of exactly its version", () => {
  const manifest = updateManifest("1.2.3", "signature\n", new Date(0));
  assert.deepEqual(manifest.platforms["windows-x86_64"], {
    signature: "signature",
    url: `https://github.com/ahmetseha/LimitLoom/releases/download/v1.2.3/${INSTALLER}`,
  });
  assert.equal(manifest.version, "1.2.3");
  assert.equal(buildSettings("key").plugins.updater.pubkey, "key");
});

test("equal license texts appear once", () => {
  const entry = (name) => ({ name, version: "1", license: "MIT", texts: ["Text"] });
  const text = format([entry("b"), entry("a")]);
  assert.equal(text.split("\nText\n").length, 2);
  assert.match(text, /^a 1: MIT\nb 1: MIT\n/);
  assert.match(text, /\na 1, b 1\n/);
});
