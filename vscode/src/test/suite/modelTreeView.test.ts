import * as assert from "assert";
import * as vscode from "vscode";
import { LSPErrorCodes, ResponseError } from "vscode-languageclient/node";
import type { LspClientHandles } from "../../activation/lspClient";
import type { ModelTreeParams } from "../../generated/model-tree/ModelTreeParams";
import type { ModelTreeProject } from "../../generated/model-tree/ModelTreeProject";
import type { ModelTreeRow } from "../../generated/model-tree/ModelTreeRow";
import type { ModelTreeRowsParams } from "../../generated/model-tree/ModelTreeRowsParams";
import { MODEL_TREE_METHOD } from "../../generated/model-tree/schemaVersion";
import { ModelTreeView, REFRESH_DELAY_MS, type ModelTreeItem } from "../../modelTree/modelTreeView";

const PENDING = new ResponseError(LSPErrorCodes.ContentModified, "content modified");

function row(label: string, more: Partial<ModelTreeRow> = {}): ModelTreeRow {
  return {
    token: label, kind: "PartUsage", role: null, label, detail: null, shortName: null, types: [], isNamed: true, isReference: false,
    isMessage: false, view: null, hasMembers: false, source: { uri: "file:///w/kettle/m.sysml", range: [3, 0, 3, 1] }, ...more,
  };
}

function project(name: string, rows: ModelTreeRow[], hasLibraries = false): ModelTreeProject {
  return { projectUri: `file:///w/${name}`, modelDigest: "1", rows, hasLibraries };
}

/** The tree over a server that answers what `server` holds, or throws it. */
function openTree(server: { top: ModelTreeProject[] | Error; rows: (params: ModelTreeRowsParams) => ModelTreeRow[] }, visible = true) {
  const analysis = new vscode.EventEmitter<void>();
  const visibility = new vscode.EventEmitter<vscode.TreeViewVisibilityChangeEvent>();
  const asked: ModelTreeParams[] = [];
  const saved = new Map<string, unknown>();
  const state = {
    get: (key: string, fallback: unknown) => saved.get(key) ?? fallback,
    update: async (key: string, value: unknown) => void saved.set(key, value),
  } as unknown as vscode.Memento;
  const tree = new ModelTreeView(state, {
    client: {
      sendRequest: async (method: string, params: unknown) => {
        if (method === MODEL_TREE_METHOD) {
          asked.push(params as ModelTreeParams);
          if (server.top instanceof Error) throw server.top;
          return { projects: server.top };
        }
        return { modelDigest: "1", rows: server.rows(params as ModelTreeRowsParams) };
      },
    },
    clientReadyPromise: Promise.resolve(),
    onAnalysisStatusChanged: analysis.event,
  } as unknown as LspClientHandles);
  const view = { visible, message: undefined as string | undefined, onDidChangeVisibility: visibility.event };
  tree.attach(view as unknown as vscode.TreeView<ModelTreeItem>);
  let refreshes = 0;
  tree.onDidChangeTreeData(() => (refreshes += 1));
  const settle = () => new Promise((resolve) => setTimeout(resolve, REFRESH_DELAY_MS * 2));
  const shown = async (item?: ModelTreeItem) => (await tree.getChildren(item)).map((child) => tree.getTreeItem(child));
  return {
    tree, view, asked, saved, settle, shown,
    refreshes: () => refreshes,
    analysisEnds: async () => { analysis.fire(); await settle(); },
    setVisible: async (next: boolean) => { view.visible = next; visibility.fire({ visible: next }); await settle(); },
  };
}

describe("Model tree", () => {
  it("shows one project by what it declares, and its libraries last", async () => {
    const panel = openTree({
      top: [project("kettle", [row("Kettle", { kind: "Package", hasMembers: true }), row("loose", { types: ["Jug"] })], true)],
      rows: ({ below }) => (below.node === "libraries" ? [row("SI"), row("ISQ")] : below.token === "Kettle" ? [row("jug", { types: ["Jug"] })] : []),
    });
    const items = await panel.shown();
    assert.deepStrictEqual(items.map(({ label, description }) => [label, description]), [
      ["Kettle", "m.sysml"], ["loose", ": Jug  m.sysml"], ["Libraries", undefined],
    ]);
    assert.strictEqual(items[0].collapsibleState, vscode.TreeItemCollapsibleState.Collapsed);
    assert.strictEqual(items[1].collapsibleState, vscode.TreeItemCollapsibleState.None);
    const [kettle, , libraries] = await panel.tree.getChildren();
    assert.deepStrictEqual((await panel.shown(kettle)).map(({ label, description }) => [label, description]), [["jug", ": Jug"]]);
    assert.deepStrictEqual((await panel.shown(libraries)).map(({ label }) => label), ["ISQ", "SI"]);
    panel.tree.dispose();
  });

  it("puts several projects under their folders, with ids of their own", async () => {
    const panel = openTree({ top: [project("kettle", [row("P")]), project("car", [row("P")])], rows: () => [] });
    assert.deepStrictEqual((await panel.shown()).map(({ label }) => label), ["kettle", "car"]);
    const ids = await Promise.all((await panel.tree.getChildren()).map(async (item) => (await panel.shown(item))[0].id));
    assert.strictEqual(new Set(ids).size, 2);
    panel.tree.dispose();
  });

  it("keeps the last tree while an analysis runs, and waits for the first one", async () => {
    const server = { top: PENDING as ModelTreeProject[] | Error, rows: () => [] };
    const panel = openTree(server);
    let first: unknown[] | undefined;
    void panel.shown().then((items) => (first = items.map(({ label }) => label)));
    await panel.settle();
    assert.strictEqual(first, undefined, "a tree nobody knows yet is not an empty one");
    server.top = [project("kettle", [row("a")])];
    await panel.analysisEnds();
    assert.deepStrictEqual(first, ["a"]);
    const before = panel.refreshes();
    server.top = PENDING;
    await panel.analysisEnds();
    assert.strictEqual(panel.refreshes(), before);
    assert.deepStrictEqual((await panel.shown()).map(({ label }) => label), ["a"]);
    server.top = new Error("Analysis failed");
    await panel.analysisEnds();
    assert.strictEqual(panel.view.message, "Analysis failed");
    assert.deepStrictEqual((await panel.shown()).map(({ label }) => label), ["a"]);
    server.top = [];
    await panel.analysisEnds();
    assert.strictEqual(panel.view.message, undefined);
    assert.deepStrictEqual(await panel.shown(), []);
    panel.tree.dispose();
  });

  it("asks nothing while it is hidden", async () => {
    const panel = openTree({ top: [], rows: () => [] }, false);
    await panel.analysisEnds();
    assert.strictEqual(panel.asked.length, 0);
    await panel.setVisible(true);
    assert.strictEqual(panel.asked.length, 1);
    await panel.setVisible(false);
    await panel.setVisible(true);
    assert.strictEqual(panel.asked.length, 1, "the model did not change");
    panel.tree.dispose();
  });

  it("sorts and filters as the reader chose, and remembers it", async () => {
    const panel = openTree({ top: [project("kettle", [row("b"), row("a")])], rows: () => [] });
    assert.deepStrictEqual((await panel.shown()).map(({ label }) => label), ["b", "a"]);
    await panel.tree.choose("alphabetical", true);
    assert.deepStrictEqual((await panel.shown()).map(({ label }) => label), ["a", "b"]);
    await panel.tree.choose("everything", true);
    await panel.settle();
    assert.deepStrictEqual(panel.asked.map(({ everything }) => everything), [false, true]);
    assert.deepStrictEqual([...panel.saved.values()], [true, true]);
    panel.tree.dispose();
  });

  it("opens the declaration of any row, in a file no editor shows", async () => {
    const folder = vscode.workspace.workspaceFolders![0].uri;
    const file = vscode.Uri.joinPath(folder, "model-tree-test.sysml");
    await vscode.workspace.fs.writeFile(file, Buffer.from("package P {\n  part jug;\n  connect a to b;\n  view v;\n}\n"));
    try {
      const at = (range: [number, number, number, number], more: Partial<ModelTreeRow>) => row("x", { source: { uri: file.toString(), range }, ...more });
      for (const [item, selected] of [
        [at([1, 7, 1, 10], {}), "1:7-1:10"],
        [at([2, 2, 2, 17], { kind: "ConnectionUsage", isNamed: false }), "2:2-2:2"],
        [at([3, 7, 3, 8], { kind: "ViewUsage", view: "P::v" }), "3:7-3:8"],
      ] as const) {
        await vscode.commands.executeCommand("workbench.action.closeAllEditors");
        const panel = openTree({ top: [project("kettle", [item])], rows: () => [] });
        const [shown] = await panel.shown();
        assert.strictEqual(shown.contextValue, item.view ? "view" : undefined);
        await vscode.commands.executeCommand(shown.command!.command, ...shown.command!.arguments!);
        const editor = vscode.window.activeTextEditor;
        assert.strictEqual(editor?.document.uri.toString(), file.toString());
        const { start, end } = editor.selection;
        assert.strictEqual(`${start.line}:${start.character}-${end.line}:${end.character}`, selected);
        panel.tree.dispose();
      }
    } finally {
      await vscode.commands.executeCommand("workbench.action.closeAllEditors");
      await vscode.workspace.fs.delete(file);
    }
  });
});
