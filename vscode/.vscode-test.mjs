import { defineConfig } from "@vscode/test-cli";
import path from "path";
import { fileURLToPath } from "url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const vscodeTestVersion = process.env.VSCODE_TEST_VERSION || "1.106.0";
const serverBinary = path.resolve(
  __dirname,
  "..",
  "target",
  "debug",
  process.platform === "win32" ? "sysmvp.exe" : "sysmvp"
);

export default defineConfig({
  files: [
    "out/test/suite/extension.test.js",
    "out/test/suite/placeholder.test.js",
    "out/test/suite/messageHandlers.test.js",
  ],
  extensionDevelopmentPath: __dirname,
  workspaceFolder: path.resolve(__dirname, "testFixture", "workspaces", "single-file"),
  version: vscodeTestVersion,
  env: {
    SYSMVP_SERVER_PATH: process.env.SYSMVP_SERVER_PATH || serverBinary,
  },
  mocha: {
    timeout: process.env.CI ? 60000 : 45000,
    ui: "bdd",
  },
});
