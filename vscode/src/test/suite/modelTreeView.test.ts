import * as assert from "assert";
import * as vscode from "vscode";
import { LSPErrorCodes, ResponseError } from "vscode-languageclient/node";
import type { LspClientHandles } from "../../activation/lspClient";
import type { ModelTreeParams } from "../../generated/model-tree/ModelTreeParams";
import type { ModelTreePath } from "../../generated/model-tree/ModelTreePath";
import type { ModelTreePathParams } from "../../generated/model-tree/ModelTreePathParams";
import type { ModelTreeProject } from "../../generated/model-tree/ModelTreeProject";
import type { ModelTreeRow } from "../../generated/model-tree/ModelTreeRow";
import type { ModelTreeRowsParams } from "../../generated/model-tree/ModelTreeRowsParams";
import type { ModelTreeSearchParams } from "../../generated/model-tree/ModelTreeSearchParams";
import type { ModelTreeSearchResult } from "../../generated/model-tree/ModelTreeSearchResult";
import { MODEL_TREE_ELEMENT_METHOD, MODEL_TREE_METHOD, MODEL_TREE_PATH_METHOD, MODEL_TREE_SEARCH_METHOD } from "../../generated/model-tree/schemaVersion";
import { FOLLOW_DELAY_MS, MAX_OPENED, MODEL_TREE_VIEW_ID, ModelTreeDrag, ModelTreeView, REFRESH_DELAY_MS, type ModelTreeItem } from "../../modelTree/modelTreeView";
import { TREE_DRAG_TYPE } from "../../forkView/viewFocus";

const PENDING = new ResponseError(LSPErrorCodes.ContentModified, "content modified");

function row(label: string, more: Partial<ModelTreeRow> = {}): ModelTreeRow {
  return {
    token: label, kind: "PartUsage", role: null, label, detail: null, shortName: null, types: [], isNamed: true, isReference: false,
    isMessage: false, view: null, hasMembers: false, isContext: false, source: { uri: "file:///w/kettle/m.sysml", range: [3, 0, 3, 1] }, extent: [3, 0, 3, 1], ...more,
  };
}

function project(name: string, rows: ModelTreeRow[], hasLibraries = false): ModelTreeProject {
  return { projectUri: `file:///w/${name}`, modelDigest: "1", rows, hasLibraries, files: [] };
}

/** The tree over a server that answers what `server` holds, or throws it. */
function openTree(
  server: {
    top: ModelTreeProject[] | Error;
    problems?: string[];
    /** What the next answer about the top waits for. */
    delay?: Promise<void>;
    rows: (params: ModelTreeRowsParams) => ModelTreeRow[];
    path?: (params: ModelTreePathParams) => ModelTreePath | null;
    /** What the next answer about a path waits for. */
    pathDelay?: Promise<void>;
    search?: (params: ModelTreeSearchParams) => ModelTreeSearchResult;
    /** The `doc` of the element a token names. */
    doc?: (token: string) => string | null;
    name?: (token: string) => string | null;
  },
  visible = true,
) {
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
          const { top, problems = [], delay } = server;
          await delay;
          if (top instanceof Error) throw top;
          return { projects: top, problems };
        }
        if (method === MODEL_TREE_PATH_METHOD) {
          const path = server.path?.(params as ModelTreePathParams) ?? null;
          await server.pathDelay;
          return { path };
        }
        if (method === MODEL_TREE_SEARCH_METHOD) return server.search!(params as ModelTreeSearchParams);
        if (method === MODEL_TREE_ELEMENT_METHOD) {
          const { token } = params as { token: string };
          return { documentation: server.doc?.(token) ?? null, qualifiedName: server.name?.(token) ?? null };
        }
        return { modelDigest: "1", rows: server.rows(params as ModelTreeRowsParams) };
      },
    },
    clientReadyPromise: Promise.resolve(),
    onAnalysisStatusChanged: analysis.event,
  } as unknown as LspClientHandles);
  /** The ids from the top to each row the tree went to. */
  const revealed: string[][] = [];
  const view = {
    visible,
    selection: [] as ModelTreeItem[],
    message: undefined as string | undefined,
    onDidChangeVisibility: visibility.event,
    reveal: async (item: ModelTreeItem, options: { select?: boolean; focus?: boolean; expand?: boolean | number }) => {
      assert.deepStrictEqual(options, { select: true, focus: false, expand: false });
      const ids: string[] = [];
      for (let at: ModelTreeItem | undefined = item; at; at = tree.getParent(at)) ids.unshift(tree.getTreeItem(at).id!.replace("file:///w/", ""));
      revealed.push(ids);
      view.selection = [item];
    },
  };
  tree.attach(view as unknown as vscode.TreeView<ModelTreeItem>);
  let refreshes = 0;
  tree.onDidChangeTreeData(() => (refreshes += 1));
  const settle = () => new Promise((resolve) => setTimeout(resolve, REFRESH_DELAY_MS * 2));
  const shown = async (item?: ModelTreeItem) => (await tree.getChildren(item)).map((child) => tree.getTreeItem(child));
  return {
    tree, view, asked, saved, settle, shown, revealed,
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

  it("reads the tree again when the model changed during a request, even if it was hidden since", async () => {
    let answer!: () => void;
    const server = { top: [project("kettle", [row("old")])], delay: new Promise<void>((resolve) => (answer = resolve)) as Promise<void> | undefined, rows: () => [] };
    const panel = openTree(server);
    await panel.settle();
    server.top = [project("kettle", [row("new")])];
    server.delay = undefined;
    const ended = panel.analysisEnds();
    answer();
    await new Promise((resolve) => setTimeout(resolve));
    await panel.setVisible(false);
    await ended;
    assert.strictEqual(panel.asked.length, 1);
    assert.strictEqual(panel.refreshes(), 0, "the answer is about the model before the change");
    await panel.setVisible(true);
    assert.deepStrictEqual((await panel.shown()).map(({ label }) => label), ["new"]);
    panel.tree.dispose();
  });

  it("says why a project is missing beside the others", async () => {
    const server = { top: [project("kettle", [row("a")])], problems: ["car/sysmvp.toml is not valid"], rows: () => [] };
    const panel = openTree(server);
    await panel.settle();
    assert.strictEqual(panel.view.message, "car/sysmvp.toml is not valid");
    assert.deepStrictEqual((await panel.shown()).map(({ label }) => label), ["a"]);
    server.problems = [];
    await panel.analysisEnds();
    assert.strictEqual(panel.view.message, undefined);
    panel.tree.dispose();
  });

  it("asks nothing more once it is disposed", async () => {
    let asked = 0;
    const panel = openTree({
      top: [project("kettle", [row("P", { hasMembers: true })])],
      rows: () => {
        asked += 1;
        throw PENDING;
      },
    });
    const [item] = await panel.tree.getChildren();
    const level = panel.tree.getChildren(item);
    await panel.settle();
    assert.ok(asked > 1, "an analysis in progress is waited for");
    panel.tree.dispose();
    assert.deepStrictEqual(await level, []);
    const before = asked;
    await panel.settle();
    assert.strictEqual(asked, before);
  });

  it("sorts and filters as the reader chose, and remembers it", async () => {
    const panel = openTree({ top: [project("kettle", [row("b"), row("a")])], rows: () => [] });
    assert.deepStrictEqual((await panel.shown()).map(({ label }) => label), ["b", "a"]);
    await panel.tree.choose("alphabetical", true);
    assert.deepStrictEqual((await panel.shown()).map(({ label }) => label), ["a", "b"]);
    await panel.tree.show({ everything: true, kinds: [] });
    await panel.settle();
    assert.deepStrictEqual(panel.asked.map(({ content }) => content), [{ everything: false, kinds: [] }, { everything: true, kinds: [] }]);
    assert.deepStrictEqual([...panel.saved.values()], [true, { everything: true, kinds: [] }]);
    panel.tree.dispose();
  });

  it("says what the filter leaves and opens the way to it", async () => {
    const server = { top: [project("kettle", [row("P", { hasMembers: true }), row("jug", { hasMembers: true })], true)], problems: ["car is not valid"], rows: () => [] };
    const panel = openTree(server);
    await panel.settle();
    assert.strictEqual(panel.view.message, "car is not valid");
    const [closed] = await panel.shown();
    server.top = [project("kettle", [row("P", { hasMembers: true, isContext: true }), row("jug", { hasMembers: true })], true)];
    await panel.tree.show({ everything: false, kinds: ["parts"] });
    await panel.settle();
    assert.strictEqual(panel.view.message, "car is not valid\nOnly parts.");
    const [way, jug] = await panel.shown();
    const { Collapsed, Expanded } = vscode.TreeItemCollapsibleState;
    assert.deepStrictEqual([closed, way, jug].map(({ collapsibleState }) => collapsibleState), [Collapsed, Expanded, Collapsed]);
    assert.notStrictEqual(closed.id, way.id, "VS Code would keep it closed");
    server.top = [project("kettle", Array.from({ length: MAX_OPENED + 1 }, (_, index) => row(`P${index}`, { hasMembers: true, isContext: true })))];
    await panel.tree.show({ everything: false, kinds: ["parts"] });
    await panel.settle();
    assert.ok((await panel.shown()).every(({ collapsibleState }) => collapsibleState === Collapsed), "a long level stays closed");
    server.top = [project("kettle", [], true)];
    await panel.tree.show({ everything: false, kinds: ["ports", "flows"] });
    await panel.settle();
    assert.strictEqual(panel.view.message, "car is not valid\nOnly ports and flows: the model has none.");
    panel.tree.dispose();
  });

  it("offers in the menu of a row what it can do with it", async () => {
    const panel = openTree({
      top: [project("kettle", [
        row("jug"), row("a to b", { kind: "ConnectionUsage", isNamed: false }), row("v", { kind: "ViewUsage", view: "P::v" }),
        row("text", { kind: "Comment", isNamed: false }),
      ], true)],
      rows: () => [row("SI", { kind: "LibraryPackage" })],
      name: (token) => (token === "jug" ? "P::'Hot Jug'" : null),
    });
    const items = await panel.tree.getChildren();
    const libraries = items.at(-1)!;
    const [library] = await panel.tree.getChildren(libraries);
    assert.deepStrictEqual([...items, library].map((item) => panel.tree.getTreeItem(item).contextValue), [
      "element named traced viewable", "element traced viewable", "element named traced view", "element", undefined, "element named traced",
    ]);
    await vscode.env.clipboard.writeText("before");
    await panel.tree.copyQualifiedName(items[1]);
    assert.strictEqual(await vscode.env.clipboard.readText(), "before");
    await panel.tree.copyQualifiedName(items[0]);
    assert.strictEqual(await vscode.env.clipboard.readText(), "P::'Hot Jug'");
    panel.tree.dispose();
  });

  it("gives the element of a dragged row to the views, and its file to an editor", async () => {
    // VS Code names what a drag carries after the tree it is from.
    assert.strictEqual(TREE_DRAG_TYPE, `application/vnd.code.tree.${MODEL_TREE_VIEW_ID.toLowerCase()}`);
    const panel = openTree({ top: [project("kettle", [row("jug"), row("v", { kind: "ViewUsage", view: "P::v" })], true)], rows: () => [] });
    const dragged: unknown[] = [];
    const drag = new ModelTreeDrag((element) => dragged.push(element));
    const files: Array<string | undefined> = [];
    for (const item of await panel.tree.getChildren()) {
      const data = new vscode.DataTransfer();
      drag.handleDrag([item], data);
      files.push(await data.get("text/uri-list")?.asString());
    }
    // What no view can show takes the place of the element that was dragged before it.
    assert.deepStrictEqual(dragged, [{ projectUri: "file:///w/kettle", token: "jug", label: "jug" }, undefined, undefined]);
    assert.deepStrictEqual(files, ["file:///w/kettle/m.sysml", "file:///w/kettle/m.sysml", undefined]);
    panel.tree.dispose();
  });

  it("says in the tooltip what the element is and what its doc reads, once the pointer rests on it", async () => {
    const docs: Record<string, string | null | Error> = { quick: "It shall be\nquick.\n\nReally.", plain: null, lost: new Error("No") };
    const asked: string[] = [];
    const panel = openTree({
      top: [project("kettle", [row("quick", { kind: "RequirementUsage", shortName: "R-1" }), row("plain"), row("lost")], true)],
      rows: () => [],
      doc: (token) => {
        asked.push(token);
        const doc = docs[token];
        if (doc instanceof Error) throw doc;
        return doc;
      },
    });
    const items = await panel.tree.getChildren();
    const shown = items.map((item) => panel.tree.getTreeItem(item));
    // VS Code asks for the rest of an item only while it has no tooltip.
    assert.ok(shown.every(({ tooltip }) => tooltip === undefined));
    assert.deepStrictEqual(asked, []);
    const tooltips: unknown[] = [];
    for (const [index, item] of items.entries()) tooltips.push((await panel.tree.resolveTreeItem(shown[index], item, new vscode.CancellationTokenSource().token)).tooltip);
    assert.deepStrictEqual(tooltips, [
      "R-1  quick\nrequirement usage, m.sysml:4\n\nIt shall be quick.\n\nReally.",
      "plain\npart usage, m.sysml:4",
      "lost\npart usage, m.sysml:4",
      undefined,
    ]);
    panel.tree.dispose();
  });

  it("stops asking for the doc of a row the pointer left", async () => {
    let asked = 0;
    const panel = openTree({ top: [project("kettle", [row("jug")])], rows: () => [], doc: () => { asked += 1; throw PENDING; } });
    const [item] = await panel.tree.getChildren();
    const pointer = new vscode.CancellationTokenSource();
    const resolved = panel.tree.resolveTreeItem(panel.tree.getTreeItem(item), item, pointer.token);
    await panel.settle();
    assert.ok(asked > 1, "an analysis in progress is waited for");
    pointer.cancel();
    await resolved;
    const before = asked;
    await panel.settle();
    assert.strictEqual(asked, before);
    panel.tree.dispose();
  });

  it("finds elements of a project the tree has still to read", async () => {
    const server = {
      top: [project("kettle", [row("P")])],
      delay: undefined as Promise<void> | undefined,
      rows: () => [],
      search: () => ({ matches: [{ projectUri: "file:///w/car", isLibrary: false, rows: [row("wheel")] }], total: 1 }),
    };
    const panel = openTree(server);
    await panel.settle();
    await panel.setVisible(false);
    await panel.analysisEnds();
    server.top = [...server.top, project("car", [row("wheel")])];
    let read = () => {};
    server.delay = new Promise((resolve) => (read = resolve));
    await panel.setVisible(true);
    const answer = panel.tree.search("wheel", () => true);
    await panel.settle();
    read();
    assert.deepStrictEqual((await answer)?.items.map(({ row: found }) => found.label), ["wheel"]);
    panel.tree.dispose();
  });

  it("finds elements with what they are below, in the project that declares them", async () => {
    let isPending = true;
    const queries: ModelTreeSearchParams[] = [];
    const panel = openTree({
      top: [project("kettle", [row("P")]), project("car", [row("P")], true)],
      rows: () => [],
      search: (params) => {
        queries.push(params);
        if (isPending) throw PENDING;
        return {
          matches: [
            { projectUri: "file:///w/car", isLibrary: false, rows: [row("P"), row("jug")] },
            { projectUri: "file:///w/car", isLibrary: true, rows: [row("SI")] },
            { projectUri: "file:///w/closed", isLibrary: false, rows: [row("jug")] },
          ],
          total: 7,
        };
      },
    });
    const answer = panel.tree.search("jug", () => true);
    await panel.settle();
    isPending = false;
    const found = await answer;
    assert.ok(queries.length > 1, "an analysis in progress is waited for");
    assert.deepStrictEqual(queries.at(-1), { query: "jug", content: { everything: false, kinds: [] } });
    assert.strictEqual(found?.total, 7);
    assert.strictEqual(found.items.length, 2);
    for (const item of found.items) await panel.tree.select(item);
    assert.deepStrictEqual(panel.revealed, [["car", "car#P", "car#jug"], ["car", "car#libraries", "car#SI"]]);
    isPending = true;
    assert.strictEqual(await panel.tree.search("lid", () => queries.at(-1)?.query !== "lid"), undefined, "nobody waits for it any more");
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
        assert.strictEqual(/\bview\b/.test(shown.contextValue!), item.view !== null);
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

  it("makes the editor of a view the active one before the view is drawn", async () => {
    const folder = vscode.workspace.workspaceFolders![0].uri;
    const [first, second] = ["model-tree-a.sysml", "model-tree-b.sysml"].map((name) => vscode.Uri.joinPath(folder, name));
    for (const file of [first, second]) await vscode.workspace.fs.writeFile(file, Buffer.from("package P { view v; }\n"));
    const view = row("v", { kind: "ViewUsage", view: "P::v", source: { uri: second.toString(), range: [0, 17, 0, 18] } });
    let panel: ReturnType<typeof openTree> | undefined;
    const active = () => vscode.window.activeTextEditor?.document.uri.toString();
    try {
      await vscode.window.showTextDocument(second, { viewColumn: vscode.ViewColumn.Two, preview: false });
      await vscode.window.showTextDocument(first, { viewColumn: vscode.ViewColumn.One, preview: false });
      panel = openTree({
        top: [project("kettle", [view])],
        rows: () => [],
        path: ({ modelUri }) => (modelUri === second.toString() ? { projectUri: "file:///w/kettle", isLibrary: false, rows: [view] } : null),
      });
      const [item] = await panel.tree.getChildren();
      await panel.tree.open(item);
      assert.strictEqual(active(), first.toString(), "a click leaves the reader where they are");
      await panel.tree.choose("following", true);
      await panel.tree.open(item, false);
      assert.strictEqual(active(), second.toString());
      await new Promise((resolve) => setTimeout(resolve, FOLLOW_DELAY_MS * 3));
      assert.deepStrictEqual(panel.revealed, [["kettle#v"]], "the button does not select its row");
    } finally {
      panel?.tree.dispose();
      await vscode.commands.executeCommand("workbench.action.closeAllEditors");
      for (const file of [first, second]) await vscode.workspace.fs.delete(file);
    }
  });

  describe("following the cursor", () => {
    const TEXT = "package P {\n  part jug { port a; }\n  part lid;\n}\n";
    const wait = () => new Promise((resolve) => setTimeout(resolve, FOLLOW_DELAY_MS * 3));
    let file: vscode.Uri;
    let editor: vscode.TextEditor;

    beforeEach(async () => {
      file = vscode.Uri.joinPath(vscode.workspace.workspaceFolders![0].uri, "model-tree-follow.sysml");
      await vscode.workspace.fs.writeFile(file, Buffer.from(TEXT));
      editor = await vscode.window.showTextDocument(file);
    });

    afterEach(async () => {
      await vscode.commands.executeCommand("workbench.action.closeAllEditors");
      await vscode.workspace.fs.delete(file);
    });

    const place = async (line: number, character: number) => {
      editor.selection = new vscode.Selection(line, character, line, character);
      await wait();
    };

    /** A server that knows the lines of `TEXT`. */
    function follower(projects = ["kettle"], visible = true) {
      const cursors: string[] = [];
      const P = row("P", { kind: "Package", hasMembers: true });
      const jug = row("jug", { hasMembers: true, source: { uri: file.toString(), range: [1, 7, 1, 10] } });
      const server: Parameters<typeof openTree>[0] = {
        top: projects.map((name) => project(name, [P], true)),
        rows: () => [],
        path: ({ line, character }) => {
          cursors.push(`${line}:${character}`);
          const rows = [[P], [P, jug], [P, row("lid")]][line];
          return rows ? { projectUri: "file:///w/kettle", isLibrary: false, rows } : null;
        },
      };
      return { ...openTree(server, visible), server, cursors, jug };
    }

    it("goes to the row of what is at the cursor, once for each row", async () => {
      await place(1, 8);
      const panel = follower();
      await panel.settle();
      await wait();
      assert.deepStrictEqual(panel.revealed, [["kettle#P", "kettle#jug"]]);
      await place(1, 9);
      assert.strictEqual(panel.revealed.length, 1, "the reader may have closed the row meanwhile");
      await place(2, 0);
      assert.deepStrictEqual(panel.revealed.at(-1), ["kettle#P", "kettle#lid"]);
      assert.strictEqual(panel.cursors.at(-1), "2:2", "the indentation belongs to the declaration");
      await place(4, 0);
      assert.strictEqual(panel.revealed.length, 2, "nothing is declared there");
      assert.strictEqual(vscode.window.activeTextEditor, editor);
      panel.tree.dispose();
    });

    it("finds a row below its project, and one of a library below the libraries", async () => {
      await place(1, 8);
      const panel = follower(["kettle", "car"]);
      await panel.settle();
      await wait();
      assert.deepStrictEqual(panel.revealed, [["kettle", "kettle#P", "kettle#jug"]]);
      panel.tree.dispose();
      const library = openTree({
        top: [project("kettle", [], true)],
        rows: () => [],
        path: () => ({ projectUri: "file:///w/kettle", isLibrary: true, rows: [row("SI"), row("kg")] }),
      });
      await library.settle();
      await wait();
      assert.deepStrictEqual(library.revealed, [["kettle#libraries", "kettle#SI", "kettle#kg"]]);
      library.tree.dispose();
    });

    it("is led by a search while it is open, and goes back to where it was after it", async () => {
      await place(1, 8);
      const panel = follower();
      await panel.settle();
      await wait();
      const search = panel.tree.openSearch();
      await wait();
      const [top] = await panel.tree.getChildren();
      await panel.tree.select({ kind: "element", project: top.project, parent: top, row: row("lid"), isRoot: false, isLibrary: false });
      await panel.analysisEnds();
      await wait();
      assert.deepStrictEqual(panel.revealed.at(-1), ["kettle#P", "kettle#lid"]);
      await vscode.commands.executeCommand("workbench.action.closeQuickOpen");
      await search;
      await wait();
      assert.deepStrictEqual(panel.revealed.at(-1), ["kettle#P", "kettle#jug"]);
      const moves = panel.revealed.length;
      const untouched = panel.tree.openSearch();
      await wait();
      await vscode.commands.executeCommand("workbench.action.closeQuickOpen");
      await untouched;
      await wait();
      assert.strictEqual(panel.revealed.length, moves);
      panel.tree.dispose();
    });

    it("has the row of the cursor again once the filter that hid it is gone", async () => {
      await place(1, 8);
      const panel = follower();
      const { path } = panel.server;
      await panel.settle();
      await wait();
      const [top] = await panel.tree.getChildren();
      await panel.tree.open({ kind: "element", project: top.project, parent: top, row: panel.jug, isRoot: false, isLibrary: false });
      const P = row("P", { kind: "Package", hasMembers: true });
      const filter = async (kinds: ModelTreeParams["content"]["kinds"], found: typeof path) => {
        panel.server.path = found;
        panel.view.selection = [];
        await panel.tree.show({ everything: false, kinds });
        await panel.settle();
        await wait();
        const [left] = panel.view.selection;
        return left?.kind === "element" ? left.row.label : undefined;
      };
      assert.strictEqual(await filter(["ports"], () => ({ projectUri: "file:///w/kettle", isLibrary: false, rows: [P] })), "P");
      assert.strictEqual(await filter([], path), "jug");
      assert.strictEqual(await filter(["views"], () => null), undefined);
      assert.strictEqual(await filter([], path), "jug");
      panel.tree.dispose();
    });

    it("gives back a row the reader chose away from the cursor", async () => {
      await place(1, 8);
      const panel = follower();
      await panel.settle();
      await wait();
      assert.deepStrictEqual(panel.revealed.at(-1), ["kettle#P", "kettle#jug"]);
      const [top] = await panel.tree.getChildren();
      const item = (label: string): ModelTreeItem & { kind: "element" } => ({ kind: "element", project: top.project, parent: top, row: row(label), isRoot: false, isLibrary: false });
      for (const preview of [undefined, "spout", "jug"]) {
        // The arrow keys select a row and leave the cursor where it is.
        panel.view.selection = [item("lid")];
        const search = panel.tree.openSearch();
        await wait();
        if (preview) await panel.tree.select(item(preview));
        await vscode.commands.executeCommand("workbench.action.closeQuickOpen");
        await search;
        await wait();
        const [left] = panel.view.selection;
        assert.ok(left.kind === "element" && left.row.label === "lid", `after ${preview}`);
      }
      await place(2, 3);
      await place(1, 8);
      assert.deepStrictEqual(panel.revealed.at(-1), ["kettle#P", "kettle#jug"], "and the cursor still leads");
      panel.tree.dispose();
    });

    it("stays while it is hidden or told not to follow", async () => {
      await place(1, 8);
      const panel = follower(["kettle"], false);
      await place(2, 3);
      assert.deepStrictEqual(panel.cursors, []);
      await panel.setVisible(true);
      await wait();
      assert.deepStrictEqual(panel.revealed, [["kettle#P", "kettle#lid"]]);
      await panel.tree.choose("following", false);
      await place(1, 8);
      assert.strictEqual(panel.cursors.length, 1);
      assert.strictEqual(panel.saved.get("sysmvp.modelTree.following"), false);
      await panel.tree.choose("following", true);
      await wait();
      assert.deepStrictEqual(panel.revealed.at(-1), ["kettle#P", "kettle#jug"]);
      panel.tree.dispose();
    });

    it("does not move when a click in it moves the cursor", async () => {
      await place(2, 8);
      const panel = follower();
      await panel.settle();
      await wait();
      const before = { cursors: panel.cursors.length, revealed: panel.revealed.length };
      const [top] = await panel.tree.getChildren();
      await panel.tree.open({ kind: "element", project: top.project, parent: top, row: panel.jug, isRoot: false, isLibrary: false });
      await wait();
      assert.strictEqual(vscode.window.activeTextEditor?.selection.active.line, 1);
      assert.deepStrictEqual({ cursors: panel.cursors.length, revealed: panel.revealed.length }, before);
      editor = vscode.window.activeTextEditor!;
      await place(0, 9);
      assert.deepStrictEqual(panel.revealed.at(-1), ["kettle#P"]);
      panel.tree.dispose();
    });

    it("drops what the cursor asked for before a click", async () => {
      await place(0, 9);
      const panel = follower();
      await panel.settle();
      await wait();
      const [top] = await panel.tree.getChildren();
      const jug: ModelTreeItem = { kind: "element", project: top.project, parent: top, row: panel.jug, isRoot: false, isLibrary: false };
      const before = panel.revealed.length;
      // A request on its way.
      let answer!: () => void;
      panel.server.pathDelay = new Promise((resolve) => (answer = resolve));
      await place(2, 8);
      assert.strictEqual(panel.cursors.at(-1), "2:8");
      await panel.tree.open(jug);
      answer();
      await wait();
      assert.strictEqual(panel.revealed.length, before);
      // A cursor that has just moved, in an editor beside the one the click opens.
      panel.server.pathDelay = undefined;
      const beside = vscode.Uri.joinPath(file, "..", "model-tree-beside.sysml");
      await vscode.workspace.fs.writeFile(beside, Buffer.from(TEXT));
      try {
        const other = await vscode.window.showTextDocument(beside, { viewColumn: vscode.ViewColumn.Two, preview: false });
        await wait();
        await panel.tree.open(jug);
        await wait();
        const settled = panel.revealed.length;
        other.selection = new vscode.Selection(2, 8, 2, 8);
        await new Promise((resolve) => setTimeout(resolve, FOLLOW_DELAY_MS / 3));
        await panel.tree.open(jug);
        await wait();
        assert.strictEqual(vscode.window.activeTextEditor?.document.uri.toString(), beside.toString());
        assert.strictEqual(panel.revealed.length, settled);
      } finally {
        panel.tree.dispose();
        await vscode.commands.executeCommand("workbench.action.closeAllEditors");
        await vscode.workspace.fs.delete(beside);
      }
    });

    it("goes again to a row it could not show", async () => {
      await place(0, 9);
      const panel = follower();
      await panel.settle();
      await wait();
      const { reveal } = panel.view;
      panel.view.reveal = async () => { throw new Error("The view is hidden"); };
      await place(1, 8);
      panel.view.reveal = reveal;
      await place(1, 9);
      assert.deepStrictEqual(panel.revealed.at(-1), ["kettle#P", "kettle#jug"]);
      panel.tree.dispose();
    });
  });
});
