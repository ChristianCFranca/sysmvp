#!/usr/bin/env node

const fs = require("fs");
const path = require("path");
const yauzl = require("yauzl");

function usage() {
  console.error("Usage: node scripts/verify-package-layout.js --vsix <path>");
  process.exit(2);
}

const argumentIndex = process.argv.indexOf("--vsix");
if (argumentIndex < 0 || !process.argv[argumentIndex + 1]) {
  usage();
}

const vsixPath = path.resolve(process.argv[argumentIndex + 1]);
if (!fs.existsSync(vsixPath)) {
  throw new Error(`VSIX does not exist: ${vsixPath}`);
}

const requiredEntries = new Set([
  "extension/package.json",
  "extension/media/fork-view/fork-view.js",
  "extension/media/fork-view/fork-view.css",
  "extension/media/fork-view/fonts/ibm-plex-sans-latin-400-normal.woff",
  "extension/media/fork-view/fonts/ibm-plex-sans-latin-400-normal.woff2",
  "extension/media/fork-view/licenses/elkjs-LICENSE.md",
  "extension/media/fork-view/licenses/ibm-plex-sans-LICENSE",
  "extension/media/trace-map/trace-map.js",
  "extension/media/trace-map/trace-map.css",
  "extension/media/trace-view/trace-view.js",
  "extension/media/trace-view/trace-view.css",
]);

yauzl.open(vsixPath, { lazyEntries: true }, (openError, archive) => {
  if (openError) {
    throw openError;
  }

  archive.on("entry", (entry) => {
    requiredEntries.delete(entry.fileName);
    archive.readEntry();
  });
  archive.on("end", () => {
    if (requiredEntries.size > 0) {
      throw new Error(
        `VSIX is missing required entries: ${[...requiredEntries].sort().join(", ")}`,
      );
    }
    console.log(`Verified required assets in ${path.basename(vsixPath)}`);
  });
  archive.readEntry();
});
