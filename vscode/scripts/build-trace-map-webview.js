#!/usr/bin/env node
// Bundles the Traceability Tree's webview and its stylesheet into media/trace-map/. Its
// relationship colours are the traceability matrix's, from view-renderer/src/tokens.json.
const esbuild = require("esbuild");
const fs = require("fs");
const path = require("path");
const { themes } = require("../view-renderer/src/tokens.json");

const vscodeDir = path.join(__dirname, "..");
const sourceDir = path.join(vscodeDir, "src", "traceMap");
const outDir = path.join(vscodeDir, "media", "trace-map");

const MATRIX_KINDS = ["satisfy", "verify", "derivation", "refinement", "frame", "allocate", "dependency", "gapText"];
/** `perform`, `exhibit` and `include` are not in the matrix. */
const PERFORM = { light: "#166534", dark: "#86EFAC" };
const colours = Object.fromEntries(
  ["light", "dark"].map((theme) => [
    theme,
    { ...Object.fromEntries(MATRIX_KINDS.map((kind) => [kind, themes[theme].grid[kind]])), perform: PERFORM[theme] },
  ]),
);

async function build() {
  fs.rmSync(outDir, { recursive: true, force: true });
  fs.mkdirSync(outDir, { recursive: true });
  await esbuild.build({
    entryPoints: [path.join(sourceDir, "traceMapWebview.ts")],
    outfile: path.join(outDir, "trace-map.js"),
    bundle: true,
    platform: "browser",
    format: "iife",
    target: "es2022",
    minify: true,
    define: { MATRIX_COLOURS: JSON.stringify(colours) },
    logLevel: "info",
  });
  fs.copyFileSync(path.join(sourceDir, "traceMap.css"), path.join(outDir, "trace-map.css"));
}

build().catch((error) => {
  console.error("Traceability Tree webview build failed:", error);
  process.exit(1);
});
