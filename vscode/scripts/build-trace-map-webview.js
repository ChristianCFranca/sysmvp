#!/usr/bin/env node
// Bundles the Traceability Tree's webview into media/trace-map/, and that of the window that
// creates a view of a trace into media/trace-view/, each with its stylesheet. The tree's
// relationship colours are the traceability matrix's, from view-renderer/src/tokens.json.
const esbuild = require("esbuild");
const fs = require("fs");
const path = require("path");
const { themes } = require("../view-renderer/src/tokens.json");

const vscodeDir = path.join(__dirname, "..");
const BUNDLES = [
  { sourceDir: "traceMap", source: "traceMap", outDir: "trace-map" },
  { sourceDir: "traceView", source: "traceView", outDir: "trace-view" },
];

const MATRIX_KINDS = ["satisfy", "verify", "derivation", "refinement", "frame", "allocate", "dependency", "gapText"];
/** `perform`, `exhibit` and `include` are not in the matrix. */
const PERFORM = { light: "#166534", dark: "#86EFAC" };
const colours = Object.fromEntries(
  ["light", "dark"].map((theme) => [
    theme,
    { ...Object.fromEntries(MATRIX_KINDS.map((kind) => [kind, themes[theme].grid[kind]])), perform: PERFORM[theme] },
  ]),
);

async function build(bundle) {
  const sourceDir = path.join(vscodeDir, "src", bundle.sourceDir);
  const outDir = path.join(vscodeDir, "media", bundle.outDir);
  fs.rmSync(outDir, { recursive: true, force: true });
  fs.mkdirSync(outDir, { recursive: true });
  await esbuild.build({
    entryPoints: [path.join(sourceDir, `${bundle.source}Webview.ts`)],
    outfile: path.join(outDir, `${bundle.outDir}.js`),
    bundle: true,
    platform: "browser",
    format: "iife",
    target: "es2022",
    minify: true,
    define: { MATRIX_COLOURS: JSON.stringify(colours) },
    logLevel: "info",
  });
  fs.copyFileSync(path.join(sourceDir, `${bundle.source}.css`), path.join(outDir, `${bundle.outDir}.css`));
}

Promise.all(BUNDLES.map(build)).catch((error) => {
  console.error("Traceability Tree webview build failed:", error);
  process.exit(1);
});
