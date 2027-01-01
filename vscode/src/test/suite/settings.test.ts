import * as assert from "assert";
import * as vscode from "vscode";
import { getSetting } from "../../settings";

const KEYS = ["views.theme", "kparLibraryPaths"];

async function set(key: string, value: unknown): Promise<void> {
  await vscode.workspace
    .getConfiguration("sysmvp")
    .update(key, value, vscode.ConfigurationTarget.Global);
}

describe("settings", () => {
  afterEach(async () => {
    for (const key of KEYS) await set(key, undefined);
  });

  it("returns the default when the setting is not set", () => {
    assert.strictEqual(getSetting("views.theme"), "auto");
    assert.deepStrictEqual(getSetting("kparLibraryPaths"), {});
  });

  it("uses a value the user set", async () => {
    await set("views.theme", "dark");
    await set("kparLibraryPaths", { domain: "/libs/domain" });
    assert.strictEqual(getSetting("views.theme"), "dark");
    assert.deepStrictEqual(getSetting("kparLibraryPaths"), { domain: "/libs/domain" });
  });

  it("declares every setting under the sysmvp section", () => {
    const extension = vscode.extensions.all.find(
      (candidate) => candidate.packageJSON.name === "sysmvp"
    );
    const declared = Object.keys(
      extension?.packageJSON.contributes.configuration.properties ?? {}
    );
    assert.ok(declared.length > 0);
    assert.deepStrictEqual(declared.filter((key) => !key.startsWith("sysmvp.")), []);
  });
});
