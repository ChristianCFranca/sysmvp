// The Traceability Tree: why the element at the editor's cursor exists and what realizes it.
//
// The extension host follows the cursor and asks the server for one element's neighbours
// (`sysmvp/traceFocus`), and for one more level when the reader opens a row
// (`sysmvp/traceLevels`). The webview keeps the tree and draws it. Nothing is asked while the
// panel is hidden or collapsed.
import * as vscode from "vscode";
import { isSysmlDoc } from "../activation/configBridge";
import type { LspClientHandles } from "../activation/lspClient";
import type { SourceRef } from "../generated/traceability-map/SourceRef";
import type { TraceAt } from "../generated/traceability-map/TraceAt";
import type { TraceFocusParams } from "../generated/traceability-map/TraceFocusParams";
import type { TraceFocusResult } from "../generated/traceability-map/TraceFocusResult";
import type { TraceLevelsParams } from "../generated/traceability-map/TraceLevelsParams";
import type { TraceLevelsResult } from "../generated/traceability-map/TraceLevelsResult";
import { TRACE_FOCUS_METHOD, TRACE_LEVELS_METHOD } from "../generated/traceability-map/schemaVersion";
import { logError } from "../logger";
import { isClientNotRunningError, isPendingAnalysisError } from "../providers/lspModelProvider";
import { openDeclaration } from "../providers/openDeclaration";
import { CREATE_TRACE_VIEW_COMMAND } from "../traceView/traceViewPanel";
import type { TraceCause, TraceMapHostMessage, TraceMapWebviewMessage } from "./traceMapProtocol";

/** The view's id in package.json. */
export const TRACE_MAP_VIEW_ID = "sysmvpTraceabilityMap";
/** The command that shows the trace of an element another view names. */
export const SHOW_TRACE_COMMAND = "sysmvp.traceMap.showElement";
/** Quiet time after the cursor moves or the model changes before the server is asked. */
export const SYNC_DELAY_MS = 150;

/** How long an opened row waits for an analysis in progress. */
const ANALYSIS_WAIT_MS = 30_000;

/** The document a trace was read from: what tells the server which project to answer for. */
export type Anchor = Pick<TraceFocusParams, "modelUri" | "projectUri">;
type Wanted = { anchor: Anchor; token: string; cause: TraceCause };

export class TraceMapView implements vscode.WebviewViewProvider, vscode.Disposable {
  private readonly disposables: vscode.Disposable[] = [];
  private view: vscode.WebviewView | undefined;
  private viewDisposables: vscode.Disposable[] = [];
  private ready = false;
  private pinned = false;
  /** The element shown, and the document its trace was read from. */
  private shown: { token: string; anchor: Anchor } | undefined;
  /** The last workspace document: the project a library document is read for. */
  private projectUri: string | undefined;
  /** What the panel has yet to follow. Counted, so a change during a request is not lost. */
  private readonly changes = { cursor: 1, model: 1 };
  private readonly followed = { cursor: 0, model: 0 };
  /** Where the panel itself put a cursor. The map stays as it is until the reader moves it. */
  private placed: string | undefined;
  private placing = 0;
  /** The element the reader asked to trace, until the server answers. */
  private wanted: Wanted | undefined;
  private waiting = false;
  private lastCursor = "";
  private timer: ReturnType<typeof setTimeout> | undefined;
  private request: vscode.CancellationTokenSource | undefined;

  constructor(
    private readonly extensionUri: vscode.Uri,
    private readonly handles: Pick<LspClientHandles, "client" | "clientReadyPromise" | "onAnalysisStatusChanged">,
  ) {
    this.disposables.push(
      vscode.window.onDidChangeTextEditorSelection((event) => {
        if (event.textEditor === vscode.window.activeTextEditor) this.schedule();
      }),
      vscode.window.onDidChangeActiveTextEditor(() => this.schedule()),
      handles.onAnalysisStatusChanged(() => {
        this.changes.model += 1;
        this.schedule();
      }),
    );
  }

  dispose(): void {
    if (this.timer) clearTimeout(this.timer);
    this.cancel();
    this.release();
    this.disposables.splice(0).forEach((disposable) => disposable.dispose());
  }

  resolveWebviewView(view: vscode.WebviewView): void {
    this.release();
    this.view = view;
    const media = vscode.Uri.joinPath(this.extensionUri, "media");
    view.webview.options = { enableScripts: true, localResourceRoots: [media] };
    this.viewDisposables = [
      view.webview.onDidReceiveMessage((message: TraceMapWebviewMessage) => void this.receive(message)),
      view.onDidChangeVisibility(() => {
        if (view.visible) this.schedule(0);
        else this.cancel();
      }),
      view.onDidDispose(() => {
        if (this.view === view) this.release();
      }),
    ];
    view.webview.html = html(view.webview, media);
  }

  private release(): void {
    this.viewDisposables.splice(0).forEach((disposable) => disposable.dispose());
    this.view = undefined;
    this.ready = false;
    this.pinned = false;
    this.waiting = false;
    this.cancel();
  }

  private post(message: TraceMapHostMessage): void {
    void this.view?.webview.postMessage(message);
  }

  private async receive(message: TraceMapWebviewMessage): Promise<void> {
    switch (message.type) {
      case "ready":
        // A new page shows nothing yet, whatever the last one did.
        this.ready = true;
        if (!this.shown && !this.wanted) this.followed.cursor = 0;
        this.followed.model = 0;
        return this.schedule(0);
      case "refresh":
        this.changes.model += 1;
        return this.schedule(0);
      case "pin":
        this.pinned = message.pinned;
        if (message.pinned) return;
        this.placed = undefined;
        this.changes.cursor += 1;
        return this.schedule(0);
      case "open":
        return this.open(message.source, message.name);
      case "trace":
        return this.shown && this.trace({ anchor: this.shown.anchor, token: message.token, cause: "panel" });
      case "levels":
        return this.levels(message);
      case "createView":
        return this.createView(message.token);
    }
  }

  // ---------------------------------------------------------------------------------------------
  // Following
  // ---------------------------------------------------------------------------------------------

  private schedule(delay = SYNC_DELAY_MS): void {
    if (this.timer) clearTimeout(this.timer);
    this.timer = setTimeout(() => {
      this.timer = undefined;
      void this.sync();
    }, delay);
  }

  /** The cursor, unless the panel is moving it. */
  private cursor(): { anchor: Anchor; position: vscode.Position } | undefined {
    const editor = vscode.window.activeTextEditor;
    if (this.placing || !editor || !isSysmlDoc(editor.document)) return undefined;
    const uri = editor.document.uri;
    const position = editor.selection.active;
    if (vscode.workspace.getWorkspaceFolder(uri)) this.projectUri = uri.toString();
    return { anchor: { modelUri: uri.toString(), ...(this.projectUri ? { projectUri: this.projectUri } : {}) }, position };
  }

  /** Reads where the cursor is, and counts a move of it. */
  private noticeCursor(): ReturnType<TraceMapView["cursor"]> {
    const cursor = this.cursor();
    if (cursor) {
      const place = placeOf(cursor.anchor.modelUri, cursor.position);
      if (place !== this.lastCursor && place !== this.placed) {
        this.changes.cursor += 1;
        this.placed = undefined;
      }
      this.lastCursor = place;
    }
    return cursor;
  }

  /** Brings the map up to date with the cursor and the model, if it shows. */
  private async sync(): Promise<void> {
    const cursor = this.noticeCursor();
    if (!this.ready || !this.view?.visible) return;
    const { cursor: moves, model } = this.changes;
    const moved = cursor && !this.pinned && this.followed.cursor !== moves;
    if (this.wanted !== undefined && !moved) return this.trace(this.wanted);
    try {
      if (moved) {
        const { line, character } = cursor.position;
        const result = await this.ask(cursor.anchor, { by: "position", line, character });
        if (!result) return;
        this.followed.cursor = moves;
        if (result.focus) {
          this.followed.model = model;
          this.wanted = undefined;
          return this.show(cursor.anchor, result, "cursor");
        }
        // Over blank space the cursor asks for nothing, and what the reader asked for stands.
        if (this.wanted !== undefined) return this.trace(this.wanted);
      }
      if (this.shown && this.followed.model !== model) {
        const { anchor, token } = this.shown;
        const result = await this.ask(anchor, { by: "element", token });
        if (!result) return;
        this.followed.model = model;
        if (result.focus) this.show(anchor, result, "model");
        else this.post({ type: "gone" });
      }
    } catch (error) {
      this.report(error);
    }
  }

  private show(anchor: Anchor, result: TraceFocusResult, cause: TraceCause): void {
    if (!result.focus) return;
    this.shown = { token: result.focus.element.token, anchor };
    this.post({ type: "focus", digest: result.modelDigest, focus: result.focus, cause });
  }

  private cancel(): void {
    this.request?.cancel();
    this.request?.dispose();
    this.request = undefined;
  }

  /** One question about the focus. A newer one cancels it, and then it answers `undefined`. */
  private async ask(anchor: Anchor, at: TraceAt): Promise<TraceFocusResult | undefined> {
    this.cancel();
    const request = new vscode.CancellationTokenSource();
    this.request = request;
    try {
      await this.handles.clientReadyPromise;
      if (request.token.isCancellationRequested) return undefined;
      const params: TraceFocusParams = { ...anchor, at };
      const result = await this.handles.client.sendRequest<TraceFocusResult>(TRACE_FOCUS_METHOD, params, request.token);
      if (request.token.isCancellationRequested) return undefined;
      this.setWaiting(false);
      return result;
    } catch (error) {
      if (request.token.isCancellationRequested) return undefined;
      throw error;
    } finally {
      if (this.request === request) this.request = undefined;
      request.dispose();
    }
  }

  private setWaiting(waiting: boolean): void {
    if (waiting !== this.waiting) this.post({ type: "waiting", waiting });
    this.waiting = waiting;
  }

  /** While an analysis runs the server has no answer, and its end wakes the panel again. */
  private report(error: unknown): void {
    if (isPendingAnalysisError(error)) return this.setWaiting(true);
    this.setWaiting(false);
    if (isClientNotRunningError(error)) return;
    const text = error instanceof Error ? error.message : String(error);
    if (text.includes("is not admitted")) {
      return this.post({ type: "problem", text: "This file is not in the model. Save it in the project folder to trace it." });
    }
    logError("Traceability Tree request failed", error);
    this.post({ type: "problem", text });
  }

  // ---------------------------------------------------------------------------------------------
  // What the reader asks for
  // ---------------------------------------------------------------------------------------------

  /** Shows the trace of an element that another view names, now or once the panel shows. */
  async showElement(anchor: Anchor, token: string): Promise<void> {
    this.wanted = { anchor, token, cause: "cursor" };
    // The element comes before the cursor, which the reader left for it, a move still unseen too.
    this.noticeCursor();
    this.followed.cursor = this.changes.cursor;
    if (this.ready && this.view?.visible) await this.trace(this.wanted);
  }

  private async trace(wanted: Wanted): Promise<void> {
    const { anchor, token, cause } = wanted;
    const model = this.changes.model;
    this.wanted = wanted;
    try {
      const result = await this.ask(anchor, { by: "element", token });
      if (!result) return;
      this.wanted = undefined;
      if (!result.focus) return this.post({ type: "missing", token });
      this.followed.model = model;
      this.show(anchor, result, cause);
      const { element, relation } = result.focus;
      await this.open(relation?.source ?? element.source, element.name !== null);
    } catch (error) {
      if (!isPendingAnalysisError(error)) this.wanted = undefined;
      this.report(error);
    }
  }

  private async levels({ id, side, elements }: Extract<TraceMapWebviewMessage, { type: "levels" }>): Promise<void> {
    if (!this.shown) return;
    const params: TraceLevelsParams = { ...this.shown.anchor, side, elements };
    const deadline = Date.now() + ANALYSIS_WAIT_MS;
    for (;;) {
      try {
        const { modelDigest, levels } = await this.handles.client.sendRequest<TraceLevelsResult>(TRACE_LEVELS_METHOD, params);
        return this.post({ type: "levels", id, digest: modelDigest, levels });
      } catch (error) {
        if (!isPendingAnalysisError(error) || !this.view?.visible || Date.now() >= deadline) {
          // What stays unread is read when the panel shows again or the analysis ends.
          this.changes.model += 1;
          this.post({ type: "levels", id, digest: "", levels: null });
          return this.report(error);
        }
        await new Promise((resolve) => setTimeout(resolve, SYNC_DELAY_MS));
      }
    }
  }

  private async createView(token: string): Promise<void> {
    if (!this.shown) return;
    const { modelUri, projectUri } = this.shown.anchor;
    await vscode.commands.executeCommand(CREATE_TRACE_VIEW_COMMAND, modelUri, token, projectUri);
  }

  /** Shows a declaration and leaves the keyboard in the panel. */
  private async open(source: SourceRef, name: boolean): Promise<void> {
    this.placing += 1;
    try {
      const { uri, range } = await openDeclaration(source, name);
      this.placed = placeOf(uri.toString(), range.start);
      // The cursor back where it was before is a move, and one the panel left alone is not.
      const active = vscode.window.activeTextEditor;
      if (active) this.lastCursor = placeOf(active.document.uri.toString(), active.selection.active);
    } catch (error) {
      void vscode.window.showErrorMessage(`SysMVP could not open the declaration: ${error instanceof Error ? error.message : String(error)}`);
    } finally {
      this.placing -= 1;
    }
  }
}

function placeOf(uri: string, position: vscode.Position): string {
  return `${uri}#${position.line}:${position.character}`;
}

function html(webview: vscode.Webview, media: vscode.Uri): string {
  const asset = (...path: string[]) => webview.asWebviewUri(vscode.Uri.joinPath(media, ...path)).toString();
  const nonce = Array.from({ length: 4 }, () => Math.random().toString(36).slice(2)).join("");
  const csp = [
    "default-src 'none'",
    `font-src ${webview.cspSource}`,
    `style-src ${webview.cspSource}`,
    `script-src 'nonce-${nonce}'`,
  ].join("; ");
  const button = (id: string, icon: string, label: string, hint = label) =>
    `<button id="${id}" class="tm-tool" title="${hint}" aria-label="${label}"><span class="codicon codicon-${icon}" aria-hidden="true"></span></button>`;
  return `<!DOCTYPE html><html lang="en"><head><meta charset="UTF-8">
<meta http-equiv="Content-Security-Policy" content="${csp}">
<meta name="viewport" content="width=device-width, initial-scale=1.0">
<link rel="stylesheet" href="${asset("codicons", "codicon.css")}">
<link rel="stylesheet" href="${asset("trace-map", "trace-map.css")}">
<title>Traceability Tree</title></head>
<body>
<header class="tm-toolbar" role="toolbar" aria-label="Traceability Tree">
  ${button("tm-back", "arrow-left", "Back", "Back (Alt+Left)")}
  ${button("tm-forward", "arrow-right", "Forward", "Forward (Alt+Right)")}
  <span class="tm-spacer"></span>
  ${button("tm-filter", "filter", "Filter")}
  ${button("tm-expand", "expand-all", "Expand all")}
  ${button("tm-collapse", "collapse-all", "Collapse all")}
  ${button("tm-create-view", "type-hierarchy", "Create a view of this trace")}
  ${button("tm-pin", "pin", "Pin", "Pin: stop following the cursor")}
</header>
<input id="tm-search" class="tm-search" type="search" placeholder="Filter by name, ID or text" aria-label="Filter" autocomplete="off" spellcheck="false" hidden>
<div id="tm-note" class="tm-note" role="status" hidden></div>
<main id="tm-map" class="tm-map"></main>
<script nonce="${nonce}" src="${asset("trace-map", "trace-map.js")}"></script></body></html>`;
}

export function registerTraceMap(context: vscode.ExtensionContext, handles: LspClientHandles): void {
  const map = new TraceMapView(context.extensionUri, handles);
  context.subscriptions.push(
    map,
    vscode.commands.registerCommand(SHOW_TRACE_COMMAND, async (anchor: Anchor, token: string) => {
      await Promise.all([map.showElement(anchor, token), vscode.commands.executeCommand(`${TRACE_MAP_VIEW_ID}.focus`)]);
    }),
    vscode.window.registerWebviewViewProvider(TRACE_MAP_VIEW_ID, map, { webviewOptions: { retainContextWhenHidden: true } }),
  );
}
