// The window that declares a view of an element's traceability: how much of Why, How and Related
// it shows. The server says what the whole trace holds (`sysmvp/traceScope`) and writes the view
// (`sysmvp/traceView`); the webview presents the choice.
import * as vscode from "vscode";
import type { LspClientHandles } from "../activation/lspClient";
import type { TraceScopeParams } from "../generated/traceability-map/TraceScopeParams";
import type { TraceScopeResult } from "../generated/traceability-map/TraceScopeResult";
import type { TraceViewParams } from "../generated/traceability-map/TraceViewParams";
import type { TraceViewResult } from "../generated/traceability-map/TraceViewResult";
import { TRACE_SCOPE_METHOD, TRACE_VIEW_METHOD } from "../generated/traceability-map/schemaVersion";
import { logError } from "../logger";
import { isPendingAnalysisError } from "../providers/lspModelProvider";
import { titleOf } from "./traceViewChoice";
import type { TraceViewHostMessage, TraceViewRequest, TraceViewWebviewMessage } from "./traceViewProtocol";

/** The command that opens the window: the server's Create View refactoring and the Traceability
 * Tree run it with the document the element was read from, the element's token and, for a library
 * document, the project it is read for. */
export const CREATE_TRACE_VIEW_COMMAND = "sysmvp.traceability.createView";

/** Quiet time after the model changes before the trace is read again. */
export const REFRESH_DELAY_MS = 150;
/** How long a request waits for an analysis in progress. */
const ANALYSIS_WAIT_MS = 30_000;
const MODEL_CHANGED = "The model changed meanwhile, and so did this trace. Check the choice, then create the view.";

export interface TraceViewSubject {
  modelUri: string;
  projectUri?: string;
  token: string;
}

type Handles = Pick<LspClientHandles, "client" | "clientReadyPromise" | "onAnalysisStatusChanged">;

export class TraceViewWindow implements vscode.Disposable {
  private readonly disposables: vscode.Disposable[] = [];
  private subject: TraceViewSubject;
  private scope: TraceScopeResult | undefined;
  private ready = false;
  private creating = false;
  /** Grows with every reading asked for: the answer to an older one is dropped. */
  private reading = 0;
  /** Whether the window has yet to show the element it was last opened for. */
  private fresh = true;
  private timer: ReturnType<typeof setTimeout> | undefined;
  private disposed = false;

  constructor(
    private readonly panel: vscode.WebviewPanel,
    extensionUri: vscode.Uri,
    private readonly handles: Handles,
    subject: TraceViewSubject,
    private readonly onClosed: () => void,
  ) {
    this.subject = subject;
    this.disposables.push(
      panel.webview.onDidReceiveMessage((message: TraceViewWebviewMessage) => void this.receive(message)),
      panel.onDidDispose(() => this.dispose()),
      handles.onAnalysisStatusChanged(() => this.schedule()),
    );
    panel.webview.html = html(panel.webview, vscode.Uri.joinPath(extensionUri, "media"));
  }

  /** Shows another element, or the same one again with the default choice. */
  retarget(subject: TraceViewSubject): void {
    this.subject = subject;
    this.scope = undefined;
    this.fresh = true;
    if (this.ready) void this.read();
  }

  dispose(): void {
    if (this.disposed) return;
    this.disposed = true;
    this.reading += 1;
    if (this.timer) clearTimeout(this.timer);
    this.disposables.splice(0).forEach((disposable) => disposable.dispose());
    this.onClosed();
    this.panel.dispose();
  }

  private post(message: TraceViewHostMessage): void {
    if (!this.disposed) void this.panel.webview.postMessage(message);
  }

  private async receive(message: TraceViewWebviewMessage): Promise<void> {
    switch (message.type) {
      case "ready":
        this.ready = true;
        this.fresh = true;
        return this.read();
      case "cancel":
        return this.cancel();
      case "create":
        return this.create(message.request);
    }
  }

  /** Closes the window and goes back to the text, which is what the reader came from. The editor
   * that takes its place is there only once the tab has closed. */
  private cancel(): void {
    const closing = vscode.window.tabGroups.onDidChangeTabs(({ closed }) => {
      if (closed.length === 0) return;
      closing.dispose();
      void vscode.commands.executeCommand("workbench.action.focusActiveEditorGroup");
    });
    this.dispose();
  }

  private schedule(): void {
    if (this.timer) clearTimeout(this.timer);
    this.timer = setTimeout(() => {
      this.timer = undefined;
      // What is being created reads the model again itself when it has to.
      if (this.ready && !this.creating) void this.read();
    }, REFRESH_DELAY_MS);
  }

  /** Waits for an analysis in progress: until it ends, the server has no answer. */
  private async ask<Result>(method: string, params: unknown, current: () => boolean): Promise<Result | undefined> {
    const deadline = Date.now() + ANALYSIS_WAIT_MS;
    await this.handles.clientReadyPromise;
    while (current()) {
      try {
        const result = await this.handles.client.sendRequest<Result>(method, params);
        return current() ? result : undefined;
      } catch (error) {
        if (!current()) return undefined;
        if (!isPendingAnalysisError(error) || Date.now() >= deadline) throw error;
        await new Promise((resolve) => setTimeout(resolve, REFRESH_DELAY_MS));
      }
    }
    return undefined;
  }

  private readScope(): Promise<TraceScopeResult | undefined> {
    const mine = ++this.reading;
    const { token, ...anchor } = this.subject;
    const params: TraceScopeParams = { ...anchor, at: { by: "element", token } };
    return this.ask<TraceScopeResult>(TRACE_SCOPE_METHOD, params, () => mine === this.reading && !this.disposed);
  }

  private async read(): Promise<void> {
    try {
      const result = await this.readScope();
      if (result) this.show(result);
    } catch (error) {
      logError("Reading a trace for a view failed", error);
      this.post({ type: "problem", text: textOf(error) });
    }
  }

  private show(result: TraceScopeResult): void {
    this.scope = result;
    if (result.scope) this.panel.title = `Traceability view of ${titleOf(result.scope.element)}`;
    this.post({ type: "scope", scope: result.scope, fresh: this.fresh });
    this.fresh = false;
  }

  /** Declares the view and shows it. A model newer than the one on screen is read first: when the
   * trace is another in it, the reader sees that before anything is written. */
  private async create(request: TraceViewRequest): Promise<void> {
    if (this.creating || !this.scope) return;
    this.creating = true;
    const { subject } = this;
    const current = () => !this.disposed && this.subject === subject;
    const deadline = Date.now() + ANALYSIS_WAIT_MS;
    try {
      for (;;) {
        const { scope, modelDigest } = this.scope;
        const params: TraceViewParams = { ...subject, ...request, modelDigest };
        try {
          const { view } = await this.handles.client.sendRequest<TraceViewResult>(TRACE_VIEW_METHOD, params);
          if (current()) this.dispose();
          await vscode.commands.executeCommand("sysmvp.diagram.showView", view);
          return;
        } catch (error) {
          if (!current()) return;
          if (!isPendingAnalysisError(error) || Date.now() >= deadline) throw error;
        }
        const newer = await this.readScope();
        if (!newer || !current()) return;
        const same = JSON.stringify(newer.scope) === JSON.stringify(scope);
        this.show(newer);
        if (!same) return this.post({ type: "refused", text: newer.scope ? MODEL_CHANGED : "", kept: true });
        await new Promise((resolve) => setTimeout(resolve, REFRESH_DELAY_MS));
      }
    } catch (error) {
      this.post({ type: "refused", text: textOf(error) });
    } finally {
      this.creating = false;
    }
  }
}

function textOf(error: unknown): string {
  if (isPendingAnalysisError(error)) return "The model is still being analysed. Try again when it is done.";
  return error instanceof Error ? error.message : String(error);
}

function html(webview: vscode.Webview, media: vscode.Uri): string {
  const asset = (...path: string[]) => webview.asWebviewUri(vscode.Uri.joinPath(media, "trace-view", ...path)).toString();
  const nonce = Array.from({ length: 4 }, () => Math.random().toString(36).slice(2)).join("");
  const csp = ["default-src 'none'", `style-src ${webview.cspSource}`, `script-src 'nonce-${nonce}'`].join("; ");
  const side = (name: "why" | "how", title: string, hint: string) => `
  <fieldset id="tv-${name}">
    <legend><label><input type="checkbox" id="tv-${name}-shown" aria-describedby="tv-${name}-hint tv-${name}-count"><b>${title}</b></label><span class="tv-hint" id="tv-${name}-hint">${hint}</span><span class="tv-count" id="tv-${name}-count"></span></legend>
    <div class="tv-options">
      <label><input type="radio" name="tv-${name}-depth" id="tv-${name}-all">Everything</label>
      <div class="tv-exact"><label><input type="radio" name="tv-${name}-depth" id="tv-${name}-exact">Exactly</label>
        <span class="tv-step"><button type="button" id="tv-${name}-less" aria-label="${title}: one level less">−</button><input type="text" inputmode="numeric" id="tv-${name}-levels" role="spinbutton" aria-valuemin="1" aria-label="${title}: levels" autocomplete="off"><button type="button" id="tv-${name}-more" aria-label="${title}: one level more">+</button></span>
        <span id="tv-${name}-of"></span></div>
    </div>
  </fieldset>`;
  return `<!DOCTYPE html><html lang="en"><head><meta charset="UTF-8">
<meta http-equiv="Content-Security-Policy" content="${csp}">
<meta name="viewport" content="width=device-width, initial-scale=1.0">
<link rel="stylesheet" href="${asset("trace-view.css")}">
<title>Traceability view</title></head>
<body>
<p id="tv-reading" role="status">Reading the model…</p>
<form id="tv-form" novalidate hidden>
  <h1>Create a traceability view</h1>
  <p class="tv-subject"><span id="tv-keyword"></span> <span id="tv-element"></span></p>
  <p class="tv-doc" id="tv-doc"></p>
  <label class="tv-label" for="tv-name">View name</label>
  <input type="text" id="tv-name" autocomplete="off" spellcheck="false">${side("why", "Why", "where it comes from, above it")}${side("how", "How", "what realizes and verifies it, below it")}
  <fieldset id="tv-related">
    <legend><label><input type="checkbox" id="tv-related-shown" aria-describedby="tv-related-hint tv-related-count"><b>Related</b></label><span class="tv-hint" id="tv-related-hint">other direct links, such as a dependency, beside it</span><span class="tv-count" id="tv-related-count"></span></legend>
  </fieldset>
  <fieldset>
    <label><input type="checkbox" id="tv-brief" aria-describedby="tv-brief-hint">Only names and requirement texts</label>
    <p class="tv-hint tv-under" id="tv-brief-hint">Leaves out attributes, ports, parts and the other compartments.</p>
  </fieldset>
  <footer>
    <div class="tv-size"><div role="status"><strong id="tv-total"></strong> <span id="tv-fit"></span></div>
      <button type="button" id="tv-fit-how" class="tv-link" hidden></button>
      <p id="tv-unnamed" class="tv-hint" hidden></p></div>
    <p id="tv-error" role="alert" hidden></p>
    <div class="tv-buttons"><button type="submit" id="tv-create" class="tv-primary">Create View</button><button type="button" id="tv-cancel">Cancel</button></div>
  </footer>
</form>
<script nonce="${nonce}" src="${asset("trace-view.js")}"></script></body></html>`;
}

export function registerTraceView(context: vscode.ExtensionContext, handles: LspClientHandles): void {
  let open: { window: TraceViewWindow; panel: vscode.WebviewPanel } | undefined;
  context.subscriptions.push(
    vscode.commands.registerCommand(CREATE_TRACE_VIEW_COMMAND, (modelUri: unknown, token: unknown, projectUri?: unknown) => {
      if (typeof modelUri !== "string" || typeof token !== "string") return;
      const subject: TraceViewSubject = { modelUri, token, ...(typeof projectUri === "string" ? { projectUri } : {}) };
      if (open) {
        open.window.retarget(subject);
        return open.panel.reveal();
      }
      const media = vscode.Uri.joinPath(context.extensionUri, "media", "trace-view");
      const panel = vscode.window.createWebviewPanel("sysmvpTraceView", "Traceability view", vscode.ViewColumn.Active, {
        enableScripts: true,
        localResourceRoots: [media],
        retainContextWhenHidden: true,
      });
      const window = new TraceViewWindow(panel, context.extensionUri, handles, subject, () => {
        if (open?.panel === panel) open = undefined;
      });
      open = { window, panel };
    }),
    { dispose: () => open?.window.dispose() },
  );
}
