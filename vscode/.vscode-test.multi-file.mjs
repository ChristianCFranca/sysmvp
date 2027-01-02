import { defineConfig } from "@vscode/test-cli";
import path from "path";
import { fileURLToPath } from "url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const vscodeTestVersion = process.env.VSCODE_TEST_VERSION || "1.106.0";
const mochaTimeout = process.env.CI ? 60000 : 45000;
const serverBinary = path.resolve(
  __dirname,
  "..",
  "target",
  "debug",
  process.platform === "win32" ? "sysmvp.exe" : "sysmvp"
);

export default defineConfig({
  files: [
    "out/test/suite/multiFile.multifile.test.js",
  ],
  extensionDevelopmentPath: __dirname,
  workspaceFolder: path.resolve(__dirname, "testFixture", "workspaces", "multi-file"),
  version: vscodeTestVersion,
  env: {
    SYSMVP_SERVER_PATH: process.env.SYSMVP_SERVER_PATH || serverBinary,
  },
  mocha: {
    timeout: mochaTimeout,
    ui: "bdd",
  },
});
