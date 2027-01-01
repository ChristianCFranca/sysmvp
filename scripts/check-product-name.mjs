#!/usr/bin/env node
/**
 * The product has one name, `sysmvp`. Fails when the name of the project it started from comes
 * back in a tracked path or file, other than as credit, history or a link to an upstream issue.
 */
import { execFileSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const FORMER_NAME = /spec42/i;

/** Credit, history and comparisons: files that speak about the former project. */
const ABOUT_THE_FORMER_PROJECT = [
  "AGENTS.md",
  "CHANGELOG.md",
  "FORK.md",
  "LICENSE",
  "README.md",
  "docs/README.md",
  "docs/history/",
  "docs/testing/TOOL-COMPARISON.md",
  "scripts/check-product-name.mjs",
  "vendor/sysml-v2-parser/CHANGELOG.md",
  "vendor/sysml-v2-parser/docs/",
  "vscode/README.md",
];

/** A reference to the upstream repository, such as `elan8/spec42#176` or one of its pages. */
const UPSTREAM_REFERENCE = /\belan8\/spec42\b/g;

const tracked = execFileSync("git", ["ls-files", "-z"], { cwd: root, maxBuffer: 1 << 28 })
  .toString()
  .split("\0")
  .filter((file) => file && fs.existsSync(path.join(root, file)));

const problems = [];
for (const file of tracked) {
  const allowed = ABOUT_THE_FORMER_PROJECT.some((entry) =>
    entry.endsWith("/") ? file.startsWith(entry) : file === entry
  );
  if (allowed) continue;
  if (FORMER_NAME.test(file)) problems.push(`${file}: former name in the path`);
  if (!fs.statSync(path.join(root, file)).isFile()) continue;
  const text = fs.readFileSync(path.join(root, file), "latin1");
  if (!FORMER_NAME.test(text)) continue;
  text.split("\n").forEach((line, index) => {
    if (FORMER_NAME.test(line.replace(UPSTREAM_REFERENCE, ""))) {
      problems.push(`${file}:${index + 1}: ${line.trim().slice(0, 160)}`);
    }
  });
}

if (problems.length > 0) {
  console.error(`The former product name is back in ${problems.length} place(s); use sysmvp:`);
  for (const problem of problems) console.error(`  ${problem}`);
  process.exit(1);
}
console.log("Product name check passed.");
