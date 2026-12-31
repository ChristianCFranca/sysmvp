import * as assert from "assert";
import * as vscode from "vscode";
import type { LspClientHandles } from "../../activation/lspClient";
import { changedLine, ForkViewHost, productNodeSource, productSource, type ForkViewSurface } from "../../forkView/forkViewPanel";
import type { ForkViewHostMessage, ForkViewWebviewMessage } from "../../forkView/forkViewProtocol";
import type { DiagramProduct } from "../../generated/diagram-product/DiagramProduct";
import { TABLE_COLUMNS_EDIT_METHOD, TABLE_COLUMNS_METHOD } from "../../generated/table-columns/schemaVersion";
import type { DiagramPresentationParams, DiagramPresentationResult, DiagramViewChoice } from "../../generated/diagram-presentation";
import { DIAGRAM_PRESENTATION_METHOD } from "../../generated/diagram-presentation";

const URI = "file:///model.sysml";
const RANGE = { startLine: 0, startCharacter: 0, endLine: 0, endCharacter: 1 };

function view(name: string): DiagramViewChoice {
  return {
    handle: `h:${name}`,
    kind: "general-view",
    reference: { kind: "qualified-name", document: URI, qualifiedName: `P::${name}`, sourceDomain: "workspace" },
    name,
    namespace: "P",
    namespaces: [{ name: "P", qualifiedName: "P" }],
    source: { uri: URI, range: RANGE },
  };
}

function ready(digest: string, selected: DiagramViewChoice, views = [selected]): DiagramPresentationResult {
  return {
    state: "ready",
    semanticStateVersion: digest,
    modelDigest: digest,
    views,
    nonstandardViews: [],
    selectedHandle: selected.handle,
    selection: { kind: selected.kind, reference: selected.reference },
    productJson: JSON.stringify({ modelDigest: digest }),
    expanded: [],
    durationUs: 1,
  };
}

/** A panel whose server answers with `answer`; `analysed` tells it the model changed. */
function openPanel(answer: () => DiagramPresentationResult, columns?: (method: string, params: unknown) => unknown, specification: unknown = null) {
  const messages: ForkViewHostMessage[] = [];
  const requests: DiagramPresentationParams[] = [];
  const names: Array<string | undefined> = [];
  const received = new vscode.EventEmitter<ForkViewWebviewMessage>();
  const posted = new vscode.EventEmitter<ForkViewHostMessage>();
  const analysis = new vscode.EventEmitter<void>();
  const never = () => new vscode.Disposable(() => undefined);
  const surface = {
    webview: {
      html: "",
      cspSource: "test-webview",
      asWebviewUri: (uri: vscode.Uri) => uri,
      onDidReceiveMessage: received.event,
      postMessage: (message: ForkViewHostMessage) => {
        messages.push(message);
        posted.fire(message);
        return Promise.resolve(true);
      },
    },
    visible: true,
    onDidChangeVisibility: never,
    onDidDispose: never,
    setViewName: (name: string | undefined) => names.push(name),
  } as unknown as ForkViewSurface;
  const state = { get: (_key: string, fallback: unknown) => fallback, update: async () => undefined } as unknown as vscode.Memento;
  const handles = {
    client: {
      sendRequest: async (method: string, params: DiagramPresentationParams) => {
        if (columns && (method === TABLE_COLUMNS_METHOD || method === TABLE_COLUMNS_EDIT_METHOD)) return columns(method, params);
        const result = answer();
        if (method !== DIAGRAM_PRESENTATION_METHOD) {
          return { modelDigest: result.state === "ready" ? result.modelDigest : "", specification, error: null };
        }
        requests.push(params);
        return result;
      },
    },
    clientReadyPromise: Promise.resolve(),
    onAnalysisStatusChanged: analysis.event,
  } as unknown as LspClientHandles;
  const host = new ForkViewHost(surface, vscode.Uri.file("/extension"), state, handles, () => undefined);
  /** The next message that says what the panel shows, after `act`. */
  const shown = (act: () => void) =>
    new Promise<ForkViewHostMessage>((resolve) => {
      const subscription = posted.event((message) => {
        if (message.type !== "render" && message.type !== "empty" && message.type !== "failed") return;
        subscription.dispose();
        resolve(message);
      });
      act();
    });
  const send = (message: ForkViewWebviewMessage) => received.fire(message);
  return { host, messages, requests, names, send, html: () => surface.webview.html, open: () => shown(() => received.fire({ type: "ready" })), analysed: () => shown(() => analysis.fire()) };
}

describe("ForkViewHost", () => {
  before(async () => {
    // The panel asks about the project of an open model.
    await vscode.workspace.openTextDocument({ language: "sysml", content: "package P;" });
  });

  it("takes the drawing and its name off the panel when the last view is deleted", async () => {
    let result = ready("one", view("only"));
    const panel = openPanel(() => result);
    assert.strictEqual((await panel.open()).type, "render");
    assert.strictEqual(panel.names.at(-1), "only");

    result = { state: "empty", semanticStateVersion: "two", modelDigest: "two", nonstandardViews: [] };
    assert.deepStrictEqual(await panel.analysed(), { type: "empty", text: "The model declares no views SysMVP can draw." });
    assert.strictEqual(panel.names.at(-1), undefined);

    // Undone: the panel asks for the same view and draws it again.
    result = ready("three", view("only"));
    assert.strictEqual((await panel.analysed()).type, "render");
    assert.deepStrictEqual(panel.requests.at(-1)?.selection?.reference, view("only").reference);
    assert.strictEqual(panel.names.at(-1), "only");
    panel.host.dispose();
  });

  it("moves to the view the server falls back to when the open one is deleted", async () => {
    const [first, second] = [view("first"), view("second")];
    let result = ready("one", first, [first, second]);
    const panel = openPanel(() => result);
    await panel.open();

    result = ready("two", second);
    const message = await panel.analysed();
    assert.ok(message.type === "render");
    assert.strictEqual(message.selectedHandle, second.handle);
    assert.deepStrictEqual(message.catalog.views.map((option) => option.name), ["second"]);
    assert.strictEqual(panel.names.at(-1), "second");
    panel.host.dispose();
  });

  it("names the view that cannot be drawn and offers the others", async () => {
    const [drawn, broken] = [view("drawn"), view("broken")];
    let result = ready("one", drawn, [drawn, broken]);
    const panel = openPanel(() => result);
    await panel.open();

    result = {
      state: "view-failed",
      semanticStateVersion: "one",
      modelDigest: "one",
      views: [drawn, broken],
      nonstandardViews: [],
      selectedHandle: broken.handle,
      selection: { kind: broken.kind, reference: broken.reference },
      message: "the reason",
    };
    const message = await panel.analysed();
    assert.ok(message.type === "failed");
    assert.strictEqual(message.selectedHandle, broken.handle);
    assert.deepStrictEqual(message.catalog.views.map((option) => option.name), ["drawn", "broken"]);
    assert.match(message.text, /could not draw this view: the reason/);
    assert.strictEqual(panel.names.at(-1), "broken");

    // Fixed: the panel asks for the same view and draws it.
    result = ready("two", broken, [drawn, broken]);
    assert.strictEqual((await panel.analysed()).type, "render");
    assert.deepStrictEqual(panel.requests.at(-1)?.selection?.reference, broken.reference);
    panel.host.dispose();
  });

  it("goes to the name of a view's declaration and keeps the view on screen", async () => {
    const document = await vscode.workspace.openTextDocument({
      language: "sysml",
      content: "package P {\n  view shown : GeneralView;\n  view other : GeneralView {\n  }\n  view : GeneralView;\n}",
    });
    const at = (name: string, startLine: number, endLine: number, endCharacter: number): DiagramViewChoice => ({
      ...view(name),
      source: { uri: document.uri.toString(), range: { startLine, startCharacter: 2, endLine, endCharacter } },
    });
    const symbol = (name: string, range: vscode.Range, selection = range, children: vscode.DocumentSymbol[] = []) => {
      const made = new vscode.DocumentSymbol(name, "", vscode.SymbolKind.Class, range, selection);
      made.children = children;
      return made;
    };
    const outline = vscode.languages.registerDocumentSymbolProvider({ language: "sysml" }, {
      provideDocumentSymbols: () => [
        symbol("P", new vscode.Range(0, 0, 5, 1), new vscode.Range(0, 8, 0, 9), [
          symbol("shown", new vscode.Range(1, 2, 1, 27), new vscode.Range(1, 7, 1, 12)),
          symbol("other", new vscode.Range(2, 2, 3, 3), new vscode.Range(2, 7, 2, 12)),
          symbol("(anonymous view)", new vscode.Range(4, 2, 4, 21)),
        ]),
      ],
    });
    const views = [at("shown", 1, 1, 27), at("other", 2, 3, 3), at("", 4, 4, 21), at("edited", 1, 1, 20)];
    const panel = openPanel(() => ready("one", views[0], views));
    await panel.open();
    const drawn = panel.requests.length;
    const goesTo = async (target: DiagramViewChoice, expected: number[]) => {
      panel.send({ type: "goToDeclaration", handle: target.handle });
      let selected: number[] | undefined;
      for (let wait = 0; wait < 100 && String(selected) !== String(expected); wait += 1) {
        await new Promise((resolve) => setTimeout(resolve, 50));
        const editor = vscode.window.activeTextEditor;
        if (editor?.document !== document) continue;
        const { start, end } = editor.selection;
        selected = [start.line, start.character, end.line, end.character];
      }
      assert.deepStrictEqual(selected, expected);
    };
    try {
      await goesTo(views[1], [2, 7, 2, 12]);
      await goesTo(views[0], [1, 7, 1, 12]);
      // Without a name, or once the text has moved on, the start of the declaration.
      await goesTo(views[2], [4, 2, 4, 2]);
      await goesTo(views[3], [1, 2, 1, 2]);
      assert.strictEqual(panel.requests.length, drawn);
      assert.strictEqual(panel.names.at(-1), "shown");
    } finally {
      outline.dispose();
      panel.host.dispose();
    }
  });

  it("keeps the reader's choice to hide the background grid and tells every panel", async () => {
    const setting = () => vscode.workspace.getConfiguration("sysmvp");
    const [first, second] = [openPanel(() => ready("one", view("only"))), openPanel(() => ready("one", view("only")))];
    const told = async (shown: boolean) => {
      const last = () => [first, second].map((panel) => panel.messages.filter((message) => message.type === "backgroundGrid").at(-1));
      const expected = [{ type: "backgroundGrid", shown }, { type: "backgroundGrid", shown }];
      for (let wait = 0; wait < 100 && JSON.stringify(last()) !== JSON.stringify(expected); wait += 1) {
        await new Promise((resolve) => setTimeout(resolve, 50));
      }
      assert.deepStrictEqual(last(), expected);
    };
    try {
      assert.match(first.html(), /data-background-grid="on"/);
      first.send({ type: "setBackgroundGrid", shown: false });
      await told(false);
      assert.strictEqual(setting().get("views.backgroundGrid"), false);
      const reopened = openPanel(() => ready("one", view("only")));
      assert.match(reopened.html(), /data-background-grid="off"/);
      reopened.host.dispose();
      first.send({ type: "setBackgroundGrid", shown: true });
      await told(true);
    } finally {
      await setting().update("views.backgroundGrid", undefined, vscode.ConfigurationTarget.Global);
      first.host.dispose();
      second.host.dispose();
    }
  });

  it("asks about the columns of the table on screen and goes to the text an Apply wrote", async () => {
    const document = await vscode.workspace.openTextDocument({ language: "sysml", content: "package P {\n  view shown {\n    render a;\n    render b;\n  }\n}" });
    const uri = document.uri.toString();
    const text = { uri, line: 1, before: "view shown {\n  render a;\n}", after: "view shown {\n  render a;\n  render b;\n}", columnLines: [2] };
    const asked: Array<[string, unknown]> = [];
    let overtaken = false;
    const panel = openPanel(() => ready("one", view("only")), (method, params) => {
      asked.push([method, params]);
      if (overtaken) throw Object.assign(new Error("content modified"), { code: -32801 });
      return method === TABLE_COLUMNS_METHOD ? { state: "syntax-error", at: { uri, range: [2, 4, 2, 5] } } : { textCells: null, edit: { state: "applied", text } };
    });
    await panel.open();
    const { handle } = view("only");
    const answered = async (type: "columns" | "columnsEdit", count: number) => {
      const found = () => panel.messages.filter((message) => message.type === type);
      for (let wait = 0; wait < 100 && found().length < count; wait += 1) await new Promise((resolve) => setTimeout(resolve, 20));
      assert.strictEqual(found().length, count);
      return found().at(-1);
    };
    const edit = { type: "columnsEdit" as const, scope: "view" as const, columns: [], apply: true };
    try {
      panel.send({ type: "columns", handle });
      const message = await answered("columns", 1);
      assert.ok(message?.type === "columns" && "result" in message.answer && message.answer.result.state === "syntax-error");
      // The address is that of the table on screen, so the server can tell a stale request.
      assert.deepStrictEqual(Object.keys(asked[0][1] as object).sort(), ["modelDigest", "projectUri", "viewHandle"]);

      panel.send({ ...edit, ticket: 7 });
      const applied = await answered("columnsEdit", 1);
      assert.ok(applied?.type === "columnsEdit" && applied.ticket === 7);
      const line = () => (vscode.window.activeTextEditor?.document === document ? vscode.window.activeTextEditor.selection.start.line : undefined);
      for (let wait = 0; wait < 100 && line() !== 3; wait += 1) await new Promise((resolve) => setTimeout(resolve, 50));
      assert.strictEqual(line(), 3);
      assert.strictEqual(changedLine({ ...text, after: text.before }), 1);

      // Nothing was written: an Apply says so, and a preview waits for the new model.
      overtaken = true;
      panel.send({ ...edit, ticket: 8, apply: false });
      panel.send({ ...edit, ticket: 9 });
      const refused = await answered("columnsEdit", 2);
      assert.ok(refused?.type === "columnsEdit" && refused.ticket === 9 && "error" in refused.answer);
    } finally {
      panel.host.dispose();
    }
  });

  it("opens the line that declares a relationship the view adds", async () => {
    const document = await vscode.workspace.openTextDocument({ language: "sysml", content: "use case u {\n  objective { frame c; }\n}" });
    const link = { upper: 0, lower: 1, kind: "frame", source: { uri: document.uri.toString(), range: [1, 14, 1, 22] } };
    const panel = openPanel(() => ready("one", view("trace")), undefined, { tree: { compartments: false, elements: [], links: [link] } });
    try {
      await panel.open();
      const opened = new Promise<vscode.TextEditor>((resolve) => {
        const subscription = vscode.window.onDidChangeTextEditorSelection(({ textEditor }) => {
          if (textEditor.document !== document || textEditor.selection.isEmpty) return;
          subscription.dispose();
          resolve(textEditor);
        });
      });
      panel.send({ type: "navigateLink", link: 0 });
      const editor = await opened;
      assert.strictEqual(document.getText(editor.selection), "frame c;");
    } finally {
      panel.host.dispose();
    }
  });

  it("finds the declaration of a box and of a succession, which has no box", () => {
    const product = {
      documents: [{ uri: URI }],
      sources: [{ document: 0, range: [1, 0, 1, 9] }, { document: 0, range: [4, 4, 4, 30] }],
      projection: { nodes: [{ source: 1 }] },
    } as unknown as DiagramProduct;
    assert.deepStrictEqual(productNodeSource(product, 0), { uri: URI, range: [4, 4, 4, 30] });
    assert.deepStrictEqual(productSource(product, 0), { uri: URI, range: [1, 0, 1, 9] });
    assert.strictEqual(productNodeSource(product, 7), undefined);
    assert.strictEqual(productSource(product, 7), undefined);
  });
});
