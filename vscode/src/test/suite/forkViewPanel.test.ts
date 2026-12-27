import * as assert from "assert";
import * as vscode from "vscode";
import type { LspClientHandles } from "../../activation/lspClient";
import { ForkViewHost, productNodeSource, productSource, type ForkViewSurface } from "../../forkView/forkViewPanel";
import type { ForkViewHostMessage, ForkViewWebviewMessage } from "../../forkView/forkViewProtocol";
import type { DiagramProduct } from "../../generated/diagram-product/DiagramProduct";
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
function openPanel(answer: () => DiagramPresentationResult) {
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
        const result = answer();
        if (method !== DIAGRAM_PRESENTATION_METHOD) {
          return { modelDigest: result.state === "ready" ? result.modelDigest : "", specification: null, error: null };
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
  return { host, messages, requests, names, open: () => shown(() => received.fire({ type: "ready" })), analysed: () => shown(() => analysis.fire()) };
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
