// Copies the repository's CHANGELOG.md into the extension folder before packaging, so the VSIX
// carries it and the Marketplace shows a Changelog tab. The copy is generated: edit the root file.
const fs = require("node:fs");
const path = require("node:path");

const source = path.join(__dirname, "..", "..", "CHANGELOG.md");
const target = path.join(__dirname, "..", "CHANGELOG.md");
fs.copyFileSync(source, target);
console.log(`Copied ${path.relative(process.cwd(), source)} to ${path.relative(process.cwd(), target)}`);
