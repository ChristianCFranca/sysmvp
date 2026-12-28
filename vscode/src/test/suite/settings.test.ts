import * as assert from "assert";
import * as vscode from "vscode";
import { getSetting } from "../../settings";

const KEYS = ["views.theme", "kparLibraryPaths"];
const SECTIONS = ["sysmvp", "spec42"];

async function set(section: string, key: string, value: unknown): Promise<void> {
  await vscode.workspace
    .getConfiguration(section)
    .update(key, value, vscode.ConfigurationTarget.Global);
}

describe("settings under their current and former names", () => {
  afterEach(async () => {
    for (const section of SECTIONS) {
      for (const key of KEYS) await set(section, key, undefined);
    }
  });

  it("returns the default when neither name is set", () => {
    assert.strictEqual(getSetting("views.theme"), "auto");
    assert.deepStrictEqual(getSetting("kparLibraryPaths"), {});
  });

  it("uses a value set under the former name", async () => {
    await set("spec42", "views.theme", "dark");
    await set("spec42", "kparLibraryPaths", { domain: "/libs/domain" });
    assert.strictEqual(getSetting("views.theme"), "dark");
    assert.deepStrictEqual(getSetting("kparLibraryPaths"), { domain: "/libs/domain" });
  });

  it("lets the current name decide when both are set", async () => {
    await set("spec42", "views.theme", "dark");
    await set("sysmvp", "views.theme", "light");
    assert.strictEqual(getSetting("views.theme"), "light");
  });
});
