import * as assert from "assert";
import * as vscode from "vscode";
import type { LspClientHandles } from "../../activation/lspClient";
import { changedLine, ForkViewHost, productNodeSource, productSource, type ForkViewSurface } from "../../forkView/forkViewPanel";
import type { ForkViewHostMessage, ForkViewWebviewMessage } from "../../forkView/forkViewProtocol";
import type { DiagramProduct } from "../../generated/diagram-product/DiagramProduct";
import { TABLE_COLUMNS_EDIT_METHOD, TABLE_COLUMNS_METHOD } from "../../generated/table-columns/schemaVersion";
import type { DiagramPresentationParams, DiagramPresentationResult, DiagramViewChoice } from "../../generated/diagram-presentation";
import { DIAGRAM_PRESENTATION_METHOD, ELEMENT_VIEWS_METHOD } from "../../generated/diagram-presentation";
import { ElementInViews, MODEL_EDIT_METHOD } from "../../forkView/elementInViews";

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
function openPanel(answer: () => DiagramPresentationResult, other?: (method: string, params: unknown) => unknown, specification: unknown = null, onDrop?: (host: ForkViewHost) => Promise<void>) {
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
        if (other && [TABLE_COLUMNS_METHOD, TABLE_COLUMNS_EDIT_METHOD, ELEMENT_VIEWS_METHOD, MODEL_EDIT_METHOD].includes(method)) return other(method, params);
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
  const host = new ForkViewHost(surface, vscode.Uri.file("/extension"), state, handles, () => undefined, onDrop);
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

  const element = { projectUri: "file:///", token: "t:lid", label: "lid" };
  const settled = async <T>(read: () => T | undefined, what: string): Promise<T> => {
    for (let wait = 0; wait < 100; wait += 1) {
      const found = read();
      if (found !== undefined) return found;
      await new Promise((resolve) => setTimeout(resolve, 20));
    }
    throw new Error(`nothing happened: ${what}`);
  };
  /** Runs `act` while every warning is kept, and dismissed. */
  const warned = async (act: (warnings: string[]) => Promise<void>) => {
    const { showWarningMessage } = vscode.window;
    const warnings: string[] = [];
    (vscode.window as { showWarningMessage: unknown }).showWarningMessage = async (text: string) => void warnings.push(text);
    try {
      await act(warnings);
    } finally {
      (vscode.window as { showWarningMessage: unknown }).showWarningMessage = showWarningMessage;
    }
  };

  it("opens a view on an element, which it points out once the view is drawn", async () => {
    const [first, second] = [view("first"), view("second")];
    let selected = first;
    const asked: unknown[] = [];
    const panel = openPanel(() => ready("one", selected, [first, second]), (_method, params) => {
      asked.push(params);
      return { modelDigest: "one", views: [{ view: second, nodes: ["k1", "k2"] }] };
    });
    try {
      await panel.open();
      assert.deepStrictEqual(asked, [], "nothing waits to be pointed out");
      selected = second;
      panel.host.show({ kind: second.kind, reference: second.reference }, element);
      const focus = await settled(() => panel.messages.find((message) => message.type === "focus"), "focus");
      assert.deepStrictEqual(focus, { type: "focus", focus: { handle: second.handle, name: "lid", keys: ["k1", "k2"] } });
      assert.strictEqual(panel.messages.at(-2)?.type, "render", "the view is on its way before the element");
      assert.deepStrictEqual(asked, [{ projectUri: "file:///", token: "t:lid", viewHandle: second.handle }]);
      // The next drawing of the same view keeps it, and asks nothing.
      await panel.analysed();
      assert.strictEqual(asked.length, 1);
    } finally {
      panel.host.dispose();
    }
  });

  it("adds an element to the view on screen and points it out in the model that has it", async () => {
    let digest = "one";
    const edits: unknown[] = [];
    const panel = openPanel(() => ready(digest, view("only")), (method, params) => {
      if (method === ELEMENT_VIEWS_METHOD) return { modelDigest: digest, views: [{ view: view("only"), nodes: ["k"] }] };
      edits.push(params);
      return { state: "applied" };
    });
    try {
      assert.strictEqual(panel.host.drawn, undefined);
      await panel.open();
      await panel.host.addElement(element);
      const { handle } = view("only");
      assert.deepStrictEqual(edits, [
        { projectUri: panel.requests[0].projectUri, modelDigest: "one", viewHandle: handle, target: { kind: "exposeToken", token: "t:lid" }, value: "" },
      ]);
      // The model that was on screen is drawn once more before the new one is there.
      await panel.analysed();
      const focused = () => panel.messages.find((message) => message.type === "focus");
      await new Promise((resolve) => setTimeout(resolve, 50));
      assert.strictEqual(focused(), undefined);
      digest = "two";
      await panel.analysed();
      await settled(focused, "focus");
    } finally {
      panel.host.dispose();
    }
  });

  it("forgets the element to point out when its view cannot be read or drawn", async () => {
    const [drawn, broken] = [view("drawn"), view("broken")];
    const shows = { kind: drawn.kind, reference: drawn.reference };
    const failed: DiagramPresentationResult = {
      state: "view-failed", semanticStateVersion: "one", modelDigest: "one", views: [drawn, broken], nonstandardViews: [],
      selectedHandle: broken.handle, selection: { kind: broken.kind, reference: broken.reference }, message: "the reason",
    };
    const empty: DiagramPresentationResult = { state: "empty", semanticStateVersion: "one", modelDigest: "one", nonstandardViews: [] };
    for (const first of [new Error("no answer"), failed, empty]) {
      let result = first instanceof Error ? ready("one", drawn) : first;
      let asked = 0;
      const panel = openPanel(() => result, () => {
        asked += 1;
        if (first instanceof Error) throw first;
        return { modelDigest: "one", views: [{ view: drawn, nodes: ["k"] }] };
      });
      try {
        panel.host.show(shows, element);
        await panel.open();
        if (first instanceof Error) await settled(() => panel.messages.find((message) => message.type === "status" && message.text === "no answer"), "the error");
        const before = asked;
        result = ready("two", drawn);
        await panel.analysed();
        await new Promise((resolve) => setTimeout(resolve, 50));
        assert.strictEqual(asked, before);
        assert.ok(!panel.messages.some((message) => message.type === "focus"));
      } finally {
        panel.host.dispose();
      }
    }
  });

  it("says why an element was not added, or that the view does not draw it", async () => {
    let digest = "one";
    let refusal: object | undefined = { code: -32602, message: "The view's filters exclude the element.", data: { code: "filtered" } };
    let nodes: string[] = [];
    const panel = openPanel(() => ready(digest, view("only")), (method) => {
      if (method === ELEMENT_VIEWS_METHOD) return { modelDigest: digest, views: nodes.length > 0 ? [{ view: view("only"), nodes }] : [] };
      if (refusal) throw refusal;
      return { state: "applied" };
    });
    try {
      await panel.open();
      await warned(async (warnings) => {
        await panel.host.addElement(element);
        assert.deepStrictEqual(warnings.splice(0), ["lid was not added to only. The view's filters exclude the element."]);
        refusal = { code: -32602, message: "The element is no longer in the model.", data: { code: "unresolved" } };
        await panel.host.addElement(element);
        assert.match(warnings.splice(0).join(), /not in the project of this view/);
        refusal = { code: -32801, message: "content modified" };
        await panel.host.addElement(element);
        assert.match(warnings.splice(0).join(), /The model changed meanwhile/);

        // It is there already: it is pointed out.
        refusal = { code: -32602, message: "The view already exposes the element.", data: { code: "already-exposed" } };
        nodes = ["k"];
        await panel.host.addElement(element);
        await settled(() => panel.messages.find((message) => message.type === "focus"), "focus");
        assert.deepStrictEqual(warnings, []);

        refusal = undefined;
        nodes = [];
        await panel.host.addElement(element);
        digest = "two";
        await panel.analysed();
        assert.strictEqual(await settled(() => warnings[0], "warning"), "only now exposes lid, but does not draw it.");
      });
    } finally {
      panel.host.dispose();
    }
  });

  it("offers the views that show an element, and adds what is dropped on the panel it is dropped on", async () => {
    const [first, second] = [view("a first"), view("second")];
    let views = [second, first];
    const shown: Array<[string, string]> = [];
    const edits: Array<{ viewHandle: string }> = [];
    const answer = (method: string, params: unknown) => {
      if (method === ELEMENT_VIEWS_METHOD) return { modelDigest: "one", views: views.map((found) => ({ view: found, nodes: ["k"] })) };
      edits.push(params as { viewHandle: string });
      return { state: "applied" };
    };
    let elements: ElementInViews;
    const drop = (host: ForkViewHost) => elements.drop(host);
    const [left, right] = [first, second].map((drawn) => openPanel(() => ready("one", drawn, [first, second]), answer, null, drop));
    elements = new ElementInViews(
      { all: () => [left.host, right.host], current: () => right.host, show: async (chosen, { label }) => void shown.push([chosen.name, label]) },
      { client: { sendRequest: async (method: string, params: unknown) => answer(method, params) }, clientReadyPromise: Promise.resolve() } as unknown as LspClientHandles,
    );
    const window = vscode.window as unknown as Record<"showQuickPick" | "showInformationMessage", unknown>;
    const { showQuickPick, showInformationMessage } = window;
    const offered: string[][] = [];
    const told: unknown[][] = [];
    window.showQuickPick = async (items: Array<{ label: string }>) => {
      offered.push(items.map(({ label }) => label));
      return items[1];
    };
    window.showInformationMessage = async (...parts: unknown[]) => {
      told.push(parts);
      return parts.at(-1);
    };
    const never = async () => assert.fail("no view is created");
    try {
      await left.open();
      await right.open();
      // The one on screen comes first, and then by name.
      await elements.show(element, never);
      assert.deepStrictEqual(offered, [["second", "a first"]]);
      views = [second];
      await elements.show(element, never);
      assert.deepStrictEqual(shown, [["a first", "lid"], ["second", "lid"]]);
      assert.strictEqual(offered.length, 1, "one view needs no choice");

      views = [];
      await elements.show(element, never);
      assert.deepStrictEqual(told, [["No view shows lid.", "Create View...", "Add to Current View"]]);
      assert.deepStrictEqual(edits.map(({ viewHandle }) => viewHandle), [second.handle]);

      elements.drag(element);
      assert.deepStrictEqual([left, right].map((panel) => panel.messages.at(-1)), [{ type: "drag", name: "lid" }, { type: "drag", name: "lid" }]);
      left.send({ type: "drop" });
      await settled(() => edits[1], "drop");
      assert.strictEqual(edits[1].viewHandle, first.handle);
      // Nothing is left of the drag.
      await elements.drop(left.host);
      assert.strictEqual(edits.length, 2);
      // A drag that was let go elsewhere is over once another starts, also of what no view can show.
      elements.drag(element);
      elements.drag(undefined);
      assert.deepStrictEqual([left, right].map((panel) => panel.messages.at(-1)), [{ type: "drag", name: null }, { type: "drag", name: null }]);
      await elements.drop(left.host);
      assert.strictEqual(edits.length, 2);
    } finally {
      Object.assign(window, { showQuickPick, showInformationMessage });
      left.host.dispose();
      right.host.dispose();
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
