import { defineConfig } from "@vscode/test-cli";
import path from "path";
import { fileURLToPath } from "url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const vscodeTestVersion = process.env.VSCODE_TEST_VERSION || "1.106.0";
const testOut = process.env.SYSMVP_VSCODE_TEST_OUT || "out";

export default defineConfig({
  files: [
    path.join(__dirname, testOut, "test/suite/documentation.test.js"),
    path.join(__dirname, testOut, "test/suite/lspDocumentSelector.test.js"),
    path.join(__dirname, testOut, "test/suite/settings.test.js"),
    path.join(__dirname, testOut, "test/suite/statusBar.test.js"),
    path.join(__dirname, testOut, "test/suite/pendingAnalysis.test.js"),
    path.join(__dirname, testOut, "test/suite/workspaceDiagnostics.test.js"),
    path.join(__dirname, testOut, "test/suite/traceMapView.test.js"),
    path.join(__dirname, testOut, "test/suite/forkViewPanel.test.js"),
    path.join(__dirname, testOut, "test/suite/modelTreeView.test.js"),
  ],
  extensionDevelopmentPath: __dirname,
  workspaceFolder: path.resolve(__dirname, "testFixture", "workspaces", "ux-unit"),
  version: vscodeTestVersion,
  mocha: {
    timeout: 20000,
    ui: "bdd",
  },
});
