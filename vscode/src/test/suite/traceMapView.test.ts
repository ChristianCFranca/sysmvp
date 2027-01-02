import * as assert from "assert";
import * as vscode from "vscode";
import { LSPErrorCodes, ResponseError } from "vscode-languageclient/node";
import type { LspClientHandles } from "../../activation/lspClient";
import type { TraceFocusParams } from "../../generated/traceability-map/TraceFocusParams";
import type { TraceFocusResult } from "../../generated/traceability-map/TraceFocusResult";
import { TRACE_FOCUS_METHOD } from "../../generated/traceability-map/schemaVersion";
import { SYNC_DELAY_MS, TraceMapView } from "../../traceMap/traceMapView";
import type { TraceMapHostMessage, TraceMapWebviewMessage } from "../../traceMap/traceMapProtocol";

const TEXT = "package P {\n  part first;\n  part second;\n  part third;\n}\n";

/** The panel on a document whose server names the element of each line. */
async function openPanel(
  answer?: (params: TraceFocusParams) => TraceFocusResult | Promise<TraceFocusResult>,
  /** What happens before the panel is ready. */
  before?: (map: TraceMapView, file: vscode.Uri) => Promise<void>,
) {
  const document = await vscode.workspace.openTextDocument({ language: "sysml", content: TEXT });
  const editor = await vscode.window.showTextDocument(document);
  editor.selection = new vscode.Selection(1, 7, 1, 7);
  const uri = document.uri.toString();
  const element = (token: string, line: number): TraceFocusResult => ({
    modelDigest: "1",
    focus: {
      element: {
        token, kind: "part", name: token, shortName: null, types: [], doc: null, owners: ["P"], isPackage: false, isOrigin: false,
        source: { uri, range: [line, 7, line, 7 + token.length] },
      },
      relation: null,
      why: { rows: [], omitted: 0, gaps: [] },
      how: { rows: [], omitted: 0, gaps: [] },
      related: [],
      generals: [],
    },
  });
  const names = ["", "first", "second", "third"];
  const byLine = ({ at }: TraceFocusParams): TraceFocusResult => {
    const line = at.by === "position" ? at.line : names.indexOf(at.token);
    return names[line] ? element(names[line], line) : { modelDigest: "1", focus: null };
  };
  const requests: TraceFocusParams[] = [];
  const messages: TraceMapHostMessage[] = [];
  const received = new vscode.EventEmitter<TraceMapWebviewMessage>();
  const visibility = new vscode.EventEmitter<void>();
  const analysis = new vscode.EventEmitter<void>();
  const view = {
    visible: true,
    webview: {
      html: "",
      options: {},
      cspSource: "test-webview",
      asWebviewUri: (resource: vscode.Uri) => resource,
      onDidReceiveMessage: received.event,
      postMessage: (message: TraceMapHostMessage) => {
        messages.push(message);
        return Promise.resolve(true);
      },
    },
    onDidChangeVisibility: visibility.event,
    onDidDispose: () => new vscode.Disposable(() => undefined),
  };
  const map = new TraceMapView(vscode.Uri.file("/extension"), {
    client: {
      sendRequest: async (method: string, params: TraceFocusParams) => {
        if (method !== TRACE_FOCUS_METHOD) return { modelDigest: "1", levels: [] };
        requests.push(params);
        return (answer ?? byLine)(params);
      },
    },
    clientReadyPromise: Promise.resolve(),
    onAnalysisStatusChanged: analysis.event,
  } as unknown as LspClientHandles);
  map.resolveWebviewView(view as unknown as vscode.WebviewView);
  const settle = () => new Promise((resolve) => setTimeout(resolve, SYNC_DELAY_MS * 3));
  const send = async (message: TraceMapWebviewMessage) => {
    received.fire(message);
    await settle();
  };
  const moveTo = async (line: number) => {
    editor.selection = new vscode.Selection(line, 7, line, 7);
    await settle();
  };
  const setVisible = async (visible: boolean) => {
    view.visible = visible;
    visibility.fire();
    await settle();
  };
  const modelChanged = async () => {
    analysis.fire();
    await settle();
  };
  const shown = () => messages.flatMap((message) => (message.type === "focus" ? [`${message.cause} ${message.focus.element.token}`] : []));
  await before?.(map, document.uri);
  await send({ type: "ready" });
  return { map, document, editor, requests, messages, shown, send, moveTo, setVisible, modelChanged, byLine };
}

describe("TraceMapView", () => {
  let panel: Awaited<ReturnType<typeof openPanel>> | undefined;
  afterEach(async () => {
    panel?.map.dispose();
    panel = undefined;
    await vscode.commands.executeCommand("workbench.action.closeAllEditors");
  });

  it("follows the cursor, and keeps the last element over blank space", async () => {
    panel = await openPanel();
    await panel.moveTo(2);
    await panel.moveTo(0);
    assert.deepStrictEqual(panel.shown(), ["cursor first", "cursor second"]);
  });

  it("asks nothing while hidden, and catches up when shown", async () => {
    panel = await openPanel();
    await panel.setVisible(false);
    const before = panel.requests.length;
    await panel.moveTo(2);
    await panel.moveTo(3);
    await panel.modelChanged();
    assert.strictEqual(panel.requests.length, before);
    await panel.setVisible(true);
    assert.deepStrictEqual(panel.shown(), ["cursor first", "cursor third"]);
    await panel.setVisible(false);
    await panel.setVisible(true);
    assert.strictEqual(panel.requests.length, before + 1);
  });

  it("stays on its element when it opens another one's code", async () => {
    panel = await openPanel();
    await panel.send({ type: "open", source: { uri: panel.document.uri.toString(), range: [3, 7, 3, 12] }, name: true });
    assert.strictEqual(panel.document.getText(vscode.window.activeTextEditor?.selection), "third");
    assert.deepStrictEqual(panel.shown(), ["cursor first"]);
    await panel.moveTo(2);
    assert.deepStrictEqual(panel.shown(), ["cursor first", "cursor second"]);
  });

  it("centres on an element the reader asks for, and shows its code", async () => {
    panel = await openPanel();
    await panel.send({ type: "trace", token: "third" });
    assert.deepStrictEqual(panel.shown(), ["cursor first", "panel third"]);
    assert.strictEqual(vscode.window.activeTextEditor?.selection.active.line, 3);
  });

  it("goes back to the cursor's element when the cursor returns to it", async () => {
    panel = await openPanel();
    await panel.send({ type: "trace", token: "third" });
    await panel.moveTo(1);
    assert.deepStrictEqual(panel.shown(), ["cursor first", "panel third", "cursor first"]);
  });

  it("stays on the element asked for when the model changes and the cursor does not move", async () => {
    panel = await openPanel();
    const beside = await vscode.workspace.openTextDocument({ language: "sysml", content: TEXT });
    await vscode.window.showTextDocument(beside, { viewColumn: vscode.ViewColumn.Beside, preserveFocus: true });
    await panel.send({ type: "trace", token: "third" });
    await panel.modelChanged();
    assert.deepStrictEqual(panel.shown(), ["cursor first", "panel third", "model third"]);
  });

  it("shows the element another view asks for, also while pinned, and then follows the cursor", async () => {
    panel = await openPanel();
    const anchor = { modelUri: panel.document.uri.toString(), projectUri: "file:///w" };
    await panel.map.showElement(anchor, "third");
    assert.deepStrictEqual(panel.shown(), ["cursor first", "cursor third"]);
    assert.deepStrictEqual(panel.requests.at(-1), { ...anchor, at: { by: "element", token: "third" } });
    assert.strictEqual(vscode.window.activeTextEditor?.selection.active.line, 3);
    await panel.moveTo(1);
    await panel.send({ type: "pin", pinned: true });
    await panel.map.showElement(anchor, "second");
    assert.deepStrictEqual(panel.shown().slice(2), ["cursor first", "cursor second"]);
  });

  it("shows the element another view asked for before the panel was open", async () => {
    panel = await openPanel();
    await panel.setVisible(false);
    await panel.map.showElement({ modelUri: panel.document.uri.toString() }, "third");
    assert.deepStrictEqual(panel.shown(), ["cursor first"]);
    await panel.setVisible(true);
    assert.deepStrictEqual(panel.shown(), ["cursor first", "cursor third"]);
  });

  it("shows the element another view asked for when the cursor was not read before", async () => {
    panel = await openPanel(undefined, (map, file) => map.showElement({ modelUri: file.toString() }, "third"));
    assert.deepStrictEqual(panel.shown(), ["cursor third"]);
    await panel.setVisible(false);
    // A move right before the command, and then the panel opens.
    panel.editor.selection = new vscode.Selection(1, 7, 1, 7);
    await panel.map.showElement({ modelUri: panel.document.uri.toString() }, "second");
    await panel.setVisible(true);
    assert.deepStrictEqual(panel.shown(), ["cursor third", "cursor second"]);
    await panel.moveTo(1);
    assert.strictEqual(panel.shown().at(-1), "cursor first");
  });

  it("names the element asked for that is no longer declared", async () => {
    panel = await openPanel((params) => (params.at.by === "element" ? { modelDigest: "1", focus: null } : (panel?.byLine ?? (() => ({ modelDigest: "1", focus: null })))(params)));
    await panel.moveTo(2);
    await panel.send({ type: "trace", token: "third" });
    assert.deepStrictEqual(panel.messages[panel.messages.length - 1], { type: "missing", token: "third" });
  });

  it("does not follow the cursor while pinned", async () => {
    panel = await openPanel();
    await panel.send({ type: "pin", pinned: true });
    await panel.moveTo(2);
    assert.deepStrictEqual(panel.shown(), ["cursor first"]);
    await panel.modelChanged();
    assert.deepStrictEqual(panel.shown(), ["cursor first", "model first"]);
    await panel.send({ type: "pin", pinned: false });
    assert.deepStrictEqual(panel.shown(), ["cursor first", "model first", "cursor second"]);
  });

  it("asks again once an analysis in progress ends", async () => {
    let pending = true;
    panel = await openPanel((params) => {
      if (pending) throw new ResponseError(LSPErrorCodes.ContentModified, "analysing");
      return (panel as NonNullable<typeof panel>).byLine(params);
    });
    assert.deepStrictEqual(panel.messages, [{ type: "waiting", waiting: true }]);
    pending = false;
    await panel.modelChanged();
    assert.deepStrictEqual(panel.messages[1], { type: "waiting", waiting: false });
    assert.deepStrictEqual(panel.shown(), ["cursor first"]);
  });

  it("says when its element is gone, and finds it again", async () => {
    let declared = true;
    panel = await openPanel((params) =>
      params.at.by === "element" && !declared ? { modelDigest: "2", focus: null } : (panel?.byLine ?? (() => ({ modelDigest: "1", focus: null })))(params),
    );
    await panel.moveTo(2);
    declared = false;
    await panel.modelChanged();
    assert.strictEqual(panel.messages[panel.messages.length - 1].type, "gone");
    declared = true;
    await panel.modelChanged();
    assert.deepStrictEqual(panel.shown(), ["cursor second", "model second"]);
  });
});
