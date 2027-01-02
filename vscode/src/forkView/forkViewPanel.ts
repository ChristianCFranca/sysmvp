// The fork's view surfaces: the canonical diagram product of one view and its specification,
// drawn by `view-renderer` (ELK layout, the fork's SVG and design tokens) inside a webview. The
// same host drives the "Views" entry of the SysMVP side bar and the editor panel.
//
// The extension host only asks the server: `sysmvp/diagramPresentation` for the catalog and
// the product, `sysmvp/viewSpecification` for what the view exposes, filters and renders. The
// webview lays the view out and paints it, so the host stays free while ELK runs.
import * as vscode from "vscode";
import type { LspClientHandles } from "../activation/lspClient";
import {
  DIAGRAM_PRESENTATION_METHOD,
  type DiagramPresentationParams,
  type DiagramPresentationResult,
  type DiagramSelection,
  type DiagramViewChoice,
} from "../generated/diagram-presentation";
import type { DiagramProduct } from "../generated/diagram-product/DiagramProduct";
import type { SourceRef } from "../generated/table-columns/SourceRef";
import type { TreeLink } from "../generated/view-specification/TreeLink";
import type { TableColumnsEditParams } from "../generated/table-columns/TableColumnsEditParams";
import type { TableColumnsEditResult } from "../generated/table-columns/TableColumnsEditResult";
import type { TableColumnsParams } from "../generated/table-columns/TableColumnsParams";
import type { TableColumnsResult } from "../generated/table-columns/TableColumnsResult";
import type { TableColumnsText } from "../generated/table-columns/TableColumnsText";
import { TABLE_COLUMNS_EDIT_METHOD, TABLE_COLUMNS_METHOD } from "../generated/table-columns/schemaVersion";
import type { ViewSpecificationParams } from "../generated/view-specification/ViewSpecificationParams";
import type { ViewSpecificationResult } from "../generated/view-specification/ViewSpecificationResult";
import { VIEW_SPECIFICATION_METHOD } from "../generated/view-specification/schemaVersion";
import { SETTINGS_SECTION, getSetting, settingChanged } from "../settings";
import { createViewInEditor } from "./createView";
import { ElementInViews, MODEL_EDIT_METHOD, viewsOf, type ViewedElement } from "./elementInViews";
import { ViewFollower } from "./forkViewFollow";
import type {
  ForkViewCatalog,
  ForkViewHostMessage,
  ForkViewOption,
  ForkViewOrientation,
  ForkViewThemePreference,
  ForkViewWebviewMessage,
} from "./forkViewProtocol";

const PANEL_TYPE = "sysmvp.forkView";
/** The fork's "Views" entry in the SysMVP side bar (package.json `views`). */
export const FORK_VIEW_ID = "sysmvpForkView";
/** `sysmvp.views.theme`: the drawing's theme, `auto` following the editor. */
const THEME_KEY = "views.theme";
/** `sysmvp.views.backgroundGrid`: the dots behind a drawing. */
const BACKGROUND_GRID_KEY = "views.backgroundGrid";
/** Workspace state: the reading direction chosen for each view, by `viewKey`. */
const ORIENTATION_STATE = "sysmvp.forkView.orientation";
/** Workspace state: the views the reader pinned and those opened last, by `viewKey`. */
const PINNED_STATE = "sysmvp.forkView.pinned";
const RECENT_STATE = "sysmvp.forkView.recent";
/** Recently opened views kept: the open one and the five before it. */
const RECENT_VIEWS = 6;
/** Workspace state: whether the picker follows the editor's cursor. */
const FOLLOW_STATE = "sysmvp.forkView.follow";
/** Refreshes a requested view may wait to be listed, as after Create View declared it. */
const PENDING_VIEW_REFRESHES = 4;
/** The JSON-RPC code of an answer that a change of the model overtook (LSP ContentModified). */
const CONTENT_MODIFIED = -32801;
const MODEL_GLOB = "**/*.{sysml,kerml}";

function isModelDocument(document: vscode.TextDocument | undefined): document is vscode.TextDocument {
  return !!document && (document.languageId === "sysml" || document.languageId === "kerml");
}

function optionOf(view: DiagramViewChoice): ForkViewOption {
  return { handle: view.handle, key: viewKey(view), name: view.name, kind: view.kind, namespaces: view.namespaces };
}

/** Where a product node is declared, for navigation; `undefined` when the product names no source. */
export function productNodeSource(product: DiagramProduct, node: number): { uri: string; range: [number, number, number, number] } | undefined {
  const entry = product.projection.nodes[node];
  return entry && productSource(product, entry.source);
}

/** The place `source`, an index into the product's sources, names. */
export function productSource(product: DiagramProduct, index: number): { uri: string; range: [number, number, number, number] } | undefined {
  const source = product.sources[index];
  const document = source ? product.documents[source.document] : undefined;
  return source && document ? { uri: document.uri, range: source.range } : undefined;
}

/** The span of the name of the declaration that spans `declaration`, by the editor's outline. */
function declaredName(symbols: ReadonlyArray<vscode.DocumentSymbol | vscode.SymbolInformation>, declaration: vscode.Range): vscode.Range | undefined {
  for (const symbol of symbols) {
    if (!("children" in symbol) || !symbol.range.contains(declaration)) continue;
    // A view without a name has its whole declaration for a name.
    if (symbol.range.isEqual(declaration)) return symbol.selectionRange.isEqual(declaration) ? undefined : symbol.selectionRange;
    const nested = declaredName(symbol.children, declaration);
    if (nested) return nested;
  }
  return undefined;
}

/** Where a view's chosen direction is kept: its qualified name when it has one, so the choice
 * survives a reload; the session's handle otherwise. */
function viewKey(view: DiagramViewChoice): string {
  return view.reference.kind === "qualified-name" ? `${view.kind}:${view.reference.qualifiedName}` : `${view.kind}:${view.handle}`;
}

function themePreference(): ForkViewThemePreference {
  const value = getSetting<string>(THEME_KEY);
  return value === "light" || value === "dark" ? value : "auto";
}

function backgroundGridShown(): boolean {
  return getSetting<boolean>(BACKGROUND_GRID_KEY) !== false;
}

/** The first line that a change of columns wrote, or the first of the declaration. */
export function changedLine(text: TableColumnsText): number {
  const before = text.before.split("\n");
  const after = text.after.split("\n");
  const first = after.findIndex((line, index) => line !== before[index]);
  return text.line + Math.max(0, first);
}

/** Where the fork's view is shown: a side bar view or an editor panel. */
export interface ForkViewSurface {
  readonly webview: vscode.Webview;
  readonly visible: boolean;
  readonly onDidChangeVisibility: vscode.Event<unknown>;
  readonly onDidDispose: vscode.Event<void>;
  /** Names the shown view, `undefined` before one is drawn. */
  setViewName(name: string | undefined): void;
}

export class ForkViewHost implements vscode.Disposable {
  private readonly disposables: vscode.Disposable[] = [];
  private selection: DiagramSelection | null = null;
  private views: DiagramViewChoice[] = [];
  private product: DiagramProduct | undefined;
  /** The relationships that the specification of the drawn view arranges, with where each is declared. */
  private links: readonly TreeLink[] = [];
  /** The view on screen, as a request about it names it. */
  private address: TableColumnsParams | undefined;
  private ticket = 0;
  private refreshTimer: ReturnType<typeof setTimeout> | undefined;
  /** An analysis finished while the surface was hidden: refresh when it is shown again. */
  private stale = false;
  private ready = false;
  /** When the reader last used this panel, by `performance.now()`. */
  private usedAt = 0;
  /** The element to highlight once the view is drawn. One that was just added is in the model that
   * follows `after`, the digest of the one without it. */
  private pendingFocus: { element: ViewedElement; after?: string } | undefined;
  private pendingView: { qualifiedName: string; refreshes: number } | undefined;
  private disposed = false;
  private readonly follower: ViewFollower;

  constructor(
    private readonly surface: ForkViewSurface,
    private readonly extensionUri: vscode.Uri,
    private readonly state: vscode.Memento,
    private readonly handles: LspClientHandles,
    private readonly onDispose: () => void,
    private readonly onDrop: (host: ForkViewHost) => Promise<void> = async () => undefined,
  ) {
    surface.webview.html = this.html();
    this.follower = new ViewFollower(handles, (follow) => this.post({ type: "follow", follow }));
    this.disposables.push(
      this.follower,
      surface.onDidDispose(() => this.dispose()),
      surface.onDidChangeVisibility(() => {
        if (surface.visible && this.stale) this.scheduleRefresh();
      }),
      surface.webview.onDidReceiveMessage((message: ForkViewWebviewMessage) => void this.receive(message)),
      handles.onAnalysisStatusChanged(() => this.scheduleRefresh()),
      // A file added, removed or renamed outside an editor changes the catalog too.
      vscode.workspace.onDidCreateFiles(() => this.scheduleRefresh()),
      vscode.workspace.onDidDeleteFiles(() => this.scheduleRefresh()),
      vscode.workspace.onDidRenameFiles(() => this.scheduleRefresh()),
      vscode.workspace.onDidChangeConfiguration((event) => {
        if (settingChanged(event, THEME_KEY)) this.post({ type: "theme", theme: themePreference() });
        if (settingChanged(event, BACKGROUND_GRID_KEY)) this.post({ type: "backgroundGrid", shown: backgroundGridShown() });
      }),
    );
  }

  dispose(): void {
    if (this.disposed) return;
    this.disposed = true;
    if (this.refreshTimer) clearTimeout(this.refreshTimer);
    this.disposables.splice(0).forEach((disposable) => disposable.dispose());
    this.onDispose();
  }

  /** Shows the authored view with this qualified name: at once when listed, else once a
   * refresh lists it, as after Create View declared it. */
  showView(qualifiedName: string): void {
    this.usedAt = performance.now();
    this.pendingFocus = undefined;
    this.pendingView = { qualifiedName, refreshes: 0 };
    if (this.ready) this.scheduleRefresh();
  }

  /** What is on screen, or the reader last chose. */
  get shown(): DiagramSelection | null {
    return this.selection;
  }

  /** Shows what another surface shows, or the view that the reader chose for `element`, which is
   * then highlighted. */
  show(selection: DiagramSelection, element?: ViewedElement): void {
    this.selection = selection;
    this.pendingFocus = element && { element };
    if (element) {
      this.usedAt = performance.now();
      this.pendingView = undefined;
    }
    if (this.ready) this.scheduleRefresh();
  }

  get isVisible(): boolean {
    return this.surface.visible;
  }

  get lastUsed(): number {
    return this.usedAt;
  }

  /** The view on screen, when one is drawn. */
  get drawn(): DiagramViewChoice | undefined {
    return this.address && this.views.find((view) => view.handle === this.address?.viewHandle);
  }

  /** Says on the drawing that `element` can be dropped there, or that nothing can. */
  expectDrop(element: ViewedElement | undefined): void {
    this.post({ type: "drag", name: (this.drawn && element?.label) ?? null });
  }

  /** Writes an `expose` of `element` in the view on screen, which then shows where it is. */
  async addElement(element: ViewedElement): Promise<void> {
    const { address, drawn } = this;
    if (!address || !drawn) return;
    try {
      const params = { ...address, target: { kind: "exposeToken", token: element.token }, value: "" };
      const answer = await this.handles.client.sendRequest<{ state: string }>(MODEL_EDIT_METHOD, params);
      if (answer.state !== "applied") return;
      this.pendingFocus = { element, after: address.modelDigest };
      vscode.window.setStatusBarMessage(`Added ${element.label} to ${drawn.name}`, 5000);
      this.scheduleRefresh();
    } catch (error) {
      await this.explainRefusal(error, element, drawn);
    }
  }

  private async explainRefusal(error: unknown, element: ViewedElement, view: DiagramViewChoice): Promise<void> {
    const { code, data, message } = error as { code?: unknown; data?: { code?: unknown }; message?: string };
    if (code === CONTENT_MODIFIED) {
      return void vscode.window.showWarningMessage(`The model changed meanwhile. Add ${element.label} to ${view.name} again.`);
    }
    if (data?.code === "already-exposed") {
      this.pendingFocus = { element };
      vscode.window.setStatusBarMessage(`${view.name} already exposes ${element.label}`, 5000);
      return this.scheduleRefresh();
    }
    const reason = data?.code === "unresolved" ? "The element is not in the project of this view." : message ?? String(error);
    const go = "Go to the View";
    const choice = await vscode.window.showWarningMessage(`${element.label} was not added to ${view.name}. ${reason}`, go);
    if (choice === go) await this.openView(view);
  }

  /** Highlights the element that waits for the view on screen. */
  private async focusPending(): Promise<void> {
    const { pendingFocus: pending, address, drawn } = this;
    if (!pending || !address || !drawn || pending.after === address.modelDigest) return;
    const { element, after } = pending;
    const { modelDigest, views } = await viewsOf(this.handles.client, element, address.viewHandle).catch((error: unknown) => {
      if (this.pendingFocus === pending) this.pendingFocus = undefined;
      throw error;
    });
    // A newer model is drawn next, and its nodes are the ones to find.
    if (this.pendingFocus !== pending || this.address !== address || modelDigest !== address.modelDigest) return;
    this.pendingFocus = undefined;
    const keys = views.flatMap(({ nodes }) => nodes);
    if (keys.length > 0) return this.post({ type: "focus", focus: { handle: address.viewHandle, name: element.label, keys } });
    const go = "Go to the View";
    const message = `${drawn.name} ${after === undefined ? "exposes" : "now exposes"} ${element.label}, but does not draw it.`;
    void vscode.window.showWarningMessage(message, go).then((choice) => (choice === go ? this.openView(drawn) : undefined));
  }

  private scheduleRefresh(): void {
    if (this.refreshTimer) clearTimeout(this.refreshTimer);
    if (!this.surface.visible) {
      this.stale = true;
      return;
    }
    this.refreshTimer = setTimeout(() => void this.refresh(), 150);
  }

  private post(message: ForkViewHostMessage): void {
    void this.surface.webview.postMessage(message);
  }

  private async receive(message: ForkViewWebviewMessage): Promise<void> {
    switch (message.type) {
      case "ready":
        this.ready = true;
        this.follower.setEnabled(this.state.get<boolean>(FOLLOW_STATE, false));
        return this.refresh();
      case "select": {
        const view = this.views.find((candidate) => candidate.handle === message.handle);
        if (!view) return;
        this.pendingView = undefined;
        this.pendingFocus = undefined;
        this.selection = { kind: view.kind, reference: view.reference };
        return this.refresh();
      }
      case "navigate":
        return this.open(this.product && productNodeSource(this.product, message.node));
      case "navigateSource":
        return this.open(this.product && productSource(this.product, message.source));
      case "navigateLink":
        return this.open(this.links[message.link]?.source);
      case "goToDeclaration": {
        const view = this.views.find((candidate) => candidate.handle === message.handle);
        return view && this.openView(view);
      }
      case "exportFile":
        return this.saveFile(message.content, message.name, message.format);
      case "choosePng":
        return this.choosePng();
      case "setOrientation": {
        const view = this.views.find((candidate) => candidate.handle === message.handle);
        if (!view) return;
        const chosen = { ...this.state.get<Record<string, ForkViewOrientation>>(ORIENTATION_STATE, {}), [viewKey(view)]: message.orientation };
        await this.state.update(ORIENTATION_STATE, chosen);
        return;
      }
      case "pin": {
        const pinned = this.state.get<string[]>(PINNED_STATE, []).filter((key) => key !== message.key);
        await this.state.update(PINNED_STATE, message.pinned ? [...pinned, message.key] : pinned);
        return this.post({ type: "catalog", catalog: this.catalog() });
      }
      case "setFollow":
        await this.state.update(FOLLOW_STATE, message.enabled);
        this.follower.setEnabled(message.enabled);
        return;
      case "setTheme":
        await vscode.workspace.getConfiguration(SETTINGS_SECTION).update(THEME_KEY, message.theme, vscode.ConfigurationTarget.Global);
        return;
      case "setBackgroundGrid":
        await vscode.workspace.getConfiguration(SETTINGS_SECTION).update(BACKGROUND_GRID_KEY, message.shown, vscode.ConfigurationTarget.Global);
        return;
      case "columns":
        return this.sendColumns(message.handle);
      case "columnsEdit":
        return this.editColumns(message);
      case "goToColumn": {
        const answer = await this.requestColumns();
        const column = "result" in answer && answer.result.state === "ready" ? answer.result.columns.declared[message.index] : undefined;
        return column && this.open(column.source);
      }
      case "openSource":
        return this.open(message.source);
      case "used":
        this.usedAt = performance.now();
        return;
      case "drop":
        this.usedAt = performance.now();
        return this.onDrop(this);
      case "focusMissing":
        void vscode.window.showInformationMessage(`${message.name} is in this view, but nothing on screen stands for it now.`);
        return;
      case "error":
        void vscode.window.showErrorMessage(`SysMVP view: ${message.text}`);
        return;
    }
  }

  private async requestColumns(): Promise<{ result: TableColumnsResult } | { error: string } | { overtaken: true }> {
    if (!this.address) return { overtaken: true };
    return this.ask<TableColumnsResult>(TABLE_COLUMNS_METHOD, this.address);
  }

  /** An answer about the table on screen. One that a change of the model overtook is dropped: the
   * table is drawn again from the new model, and the window asks again. */
  private async ask<T>(method: string, params: object): Promise<{ result: T } | { error: string } | { overtaken: true }> {
    try {
      return { result: await this.handles.client.sendRequest<T>(method, params) };
    } catch (error) {
      if ((error as { code?: unknown } | undefined)?.code === CONTENT_MODIFIED) return { overtaken: true };
      return { error: error instanceof Error ? error.message : String(error) };
    }
  }

  private async sendColumns(handle: string): Promise<void> {
    if (this.address?.viewHandle !== handle) return;
    const answer = await this.requestColumns();
    if (!("overtaken" in answer)) this.post({ type: "columns", handle, answer });
  }

  private async editColumns({ ticket, scope, columns, apply }: Extract<ForkViewWebviewMessage, { type: "columnsEdit" }>): Promise<void> {
    const params: TableColumnsEditParams | undefined = this.address && { ...this.address, scope, columns, apply };
    const answer = params ? await this.ask<TableColumnsEditResult>(TABLE_COLUMNS_EDIT_METHOD, params) : { overtaken: true as const };
    if ("overtaken" in answer) {
      if (apply) this.post({ type: "columnsEdit", ticket, answer: { error: "The model changed meanwhile. Check the columns and apply again." } });
      return;
    }
    this.post({ type: "columnsEdit", ticket, answer });
    if ("result" in answer && answer.result.edit.state === "applied") {
      // The keyboard goes to the text, so that Ctrl+Z takes the change back.
      const line = changedLine(answer.result.edit.text);
      await this.open({ uri: answer.result.edit.text.uri, range: [line, 0, line, 0] });
    }
  }

  private catalog(): ForkViewCatalog {
    return {
      views: this.views.map(optionOf),
      pinned: this.state.get<string[]>(PINNED_STATE, []),
      recent: this.state.get<string[]>(RECENT_STATE, []),
    };
  }

  /** The view just drawn goes first among the recent ones. */
  private async remember(view: DiagramViewChoice): Promise<void> {
    const key = viewKey(view);
    const recent = this.state.get<string[]>(RECENT_STATE, []);
    if (recent[0] === key) return;
    await this.state.update(RECENT_STATE, [key, ...recent.filter((candidate) => candidate !== key)].slice(0, RECENT_VIEWS));
  }

  private async anchorUri(): Promise<string | undefined> {
    const active = vscode.window.activeTextEditor?.document;
    if (isModelDocument(active)) return active.uri.toString();
    const open = vscode.workspace.textDocuments.find(isModelDocument);
    if (open) return open.uri.toString();
    const found = await vscode.workspace.findFiles(MODEL_GLOB, "**/node_modules/**", 1);
    return found[0]?.toString();
  }

  /** The selection a pending Show View asks for, once the catalog lists it. */
  private takePendingView(views: readonly DiagramViewChoice[], selectedHandle: string): DiagramSelection | undefined {
    const pending = this.pendingView;
    if (!pending) return undefined;
    const listed = views.find((view) => view.reference.kind === "qualified-name" && view.reference.qualifiedName === pending.qualifiedName);
    if (listed) {
      this.pendingView = undefined;
      return listed.handle === selectedHandle ? undefined : { kind: listed.kind, reference: listed.reference };
    }
    pending.refreshes += 1;
    if (pending.refreshes >= PENDING_VIEW_REFRESHES) this.pendingView = undefined;
    return undefined;
  }

  private async refresh(): Promise<void> {
    const ticket = ++this.ticket;
    const current = () => ticket === this.ticket;
    this.stale = false;
    try {
      await this.handles.clientReadyPromise;
      const projectUri = await this.anchorUri();
      if (!current()) return;
      if (!projectUri) return this.showEmpty("This workspace has no SysML files.");
      this.post({ type: "status", text: "Updating view…", busy: true });
      const active = vscode.window.activeTextEditor?.document;
      const params: DiagramPresentationParams = {
        projectUri,
        selection: this.selection,
        preferredDocumentUri: isModelDocument(active) ? active.uri.toString() : null,
        expanded: [],
        knownProduct: null,
      };
      const result = await this.handles.client.sendRequest<DiagramPresentationResult>(DIAGRAM_PRESENTATION_METHOD, params);
      if (!current()) return;
      switch (result.state) {
        case "updating":
        case "unchanged":
          return; // The analysis wake asks again.
        case "superseded":
          return this.scheduleRefresh();
        case "failed":
        case "unavailable":
          return this.post({ type: "status", text: result.message, busy: false });
        case "cancelled":
          return this.post({ type: "status", text: "Analysis cancelled.", busy: false });
        case "empty":
          return this.showEmpty("The model declares no views SysMVP can draw.");
        case "view-failed":
        case "ready": {
          const requested = this.takePendingView(result.views, result.selectedHandle);
          if (requested) {
            this.selection = requested;
            return this.refresh();
          }
          const selected = result.views.find((view) => view.handle === result.selectedHandle);
          if (result.state === "view-failed") {
            this.views = result.views;
            this.selection = result.selection;
            this.product = undefined;
            this.links = [];
            this.address = undefined;
            this.pendingFocus = undefined;
            this.surface.setViewName(selected?.name);
            this.follower.update(projectUri, result.modelDigest, result.views);
            return this.post({
              type: "failed",
              catalog: this.catalog(),
              selectedHandle: result.selectedHandle,
              text: `SysMVP could not draw this view: ${result.message}`,
            });
          }
          const product = JSON.parse(result.productJson) as DiagramProduct;
          if (!selected || product.modelDigest !== result.modelDigest) throw new Error("The diagram presentation response is incoherent.");
          const specification = await this.handles.client.sendRequest<ViewSpecificationResult>(VIEW_SPECIFICATION_METHOD, {
            modelUri: selected.source.uri,
            handle: result.selectedHandle,
            expectedModelDigest: result.modelDigest,
          } satisfies ViewSpecificationParams);
          if (!current()) return;
          if (specification.modelDigest !== result.modelDigest) return this.scheduleRefresh();
          this.views = result.views;
          this.selection = result.selection;
          this.product = product;
          this.links = specification.specification?.tree?.links ?? [];
          this.address = { projectUri, modelDigest: result.modelDigest, viewHandle: result.selectedHandle };
          this.surface.setViewName(selected.name);
          this.follower.update(projectUri, result.modelDigest, result.views);
          await this.remember(selected);
          if (!current()) return;
          this.post({
            type: "render",
            catalog: this.catalog(),
            selectedHandle: result.selectedHandle,
            input: { product, specification: specification.specification, specificationError: specification.error },
            orientation: this.state.get<Record<string, ForkViewOrientation>>(ORIENTATION_STATE, {})[viewKey(selected)] ?? null,
          });
          // Awaited, so that the `catch` below says what goes wrong.
          await this.focusPending();
          return;
        }
      }
    } catch (error) {
      if (current()) this.post({ type: "status", text: error instanceof Error ? error.message : String(error), busy: false });
    }
  }

  /** No view is left to draw: nothing of the last one stays, on the surface or here. The
   * selection does, so a view that comes back, as after an undo, is the one shown again. */
  private showEmpty(text: string): void {
    this.views = [];
    this.product = undefined;
    this.links = [];
    this.address = undefined;
    this.pendingFocus = undefined;
    this.surface.setViewName(undefined);
    this.follower.clear();
    this.post({ type: "empty", text });
  }

  private async open(source: ReturnType<typeof productSource> | SourceRef): Promise<void> {
    if (!source) return;
    const [startLine, startCharacter, endLine, endCharacter] = source.range;
    const document = await vscode.workspace.openTextDocument(vscode.Uri.parse(source.uri));
    const range = new vscode.Range(startLine, startCharacter, endLine, endCharacter);
    await vscode.window.showTextDocument(document, { viewColumn: vscode.ViewColumn.One, selection: range, preserveFocus: false });
  }

  /** Shows where a view is declared, its name selected as a clicked element's is. */
  private async openView(view: DiagramViewChoice): Promise<void> {
    const { startLine, startCharacter, endLine, endCharacter } = view.source.range;
    const uri = vscode.Uri.parse(view.source.uri);
    const document = await vscode.workspace.openTextDocument(uri);
    const symbols = await vscode.commands.executeCommand<Array<vscode.DocumentSymbol | vscode.SymbolInformation> | undefined>(
      "vscode.executeDocumentSymbolProvider",
      uri,
    );
    const declaration = new vscode.Range(startLine, startCharacter, endLine, endCharacter);
    // The text can have changed since the view was drawn: then no declaration has this span.
    const selection = declaredName(symbols ?? [], declaration) ?? new vscode.Range(declaration.start, declaration.start);
    await vscode.window.showTextDocument(document, { viewColumn: vscode.ViewColumn.One, selection, preserveFocus: false });
  }

  /** PNG: keep the view's background, or leave it transparent for a slide or page of another colour. */
  private async choosePng(): Promise<void> {
    const choice = await vscode.window.showQuickPick(
      [
        { label: "PNG", description: "Twice the drawn size, with the view's background", transparent: false },
        { label: "PNG, transparent background", description: "Twice the drawn size; element fills are kept", transparent: true },
      ],
      { title: "Export view as PNG" },
    );
    if (choice) this.post({ type: "exportPng", transparent: choice.transparent });
  }

  private async saveFile(content: string, name: string, format: "csv" | "svg" | "png"): Promise<void> {
    const folder = vscode.workspace.workspaceFolders?.[0]?.uri;
    const filters: Record<string, string[]> = { [format.toUpperCase()]: [format] };
    const file = await vscode.window.showSaveDialog({
      defaultUri: folder ? vscode.Uri.joinPath(folder, `${name}.${format}`) : undefined,
      filters,
    });
    if (!file) return;
    const bytes = format === "png" ? Buffer.from(content, "base64") : new TextEncoder().encode(content);
    await vscode.workspace.fs.writeFile(file, bytes);
    void vscode.window.showInformationMessage(`Saved ${vscode.workspace.asRelativePath(file)}.`);
  }

  private html(): string {
    const webview = this.surface.webview;
    const media = vscode.Uri.joinPath(this.extensionUri, "media", "fork-view");
    const script = webview.asWebviewUri(vscode.Uri.joinPath(media, "fork-view.js"));
    const style = webview.asWebviewUri(vscode.Uri.joinPath(media, "fork-view.css"));
    const fonts = webview.asWebviewUri(vscode.Uri.joinPath(media, "fonts"));
    const nonce = Array.from({ length: 4 }, () => Math.random().toString(36).slice(2)).join("");
    const csp = [
      "default-src 'none'",
      `img-src ${webview.cspSource} data:`,
      `font-src ${webview.cspSource} data:`,
      `style-src ${webview.cspSource} 'unsafe-inline'`,
      `connect-src ${webview.cspSource}`,
      `script-src 'nonce-${nonce}'`,
    ].join("; ");
    return `<!DOCTYPE html><html lang="en"><head><meta charset="UTF-8">
<meta http-equiv="Content-Security-Policy" content="${csp}">
<meta name="viewport" content="width=device-width, initial-scale=1.0">
<link rel="stylesheet" href="${style}">
<title>View</title></head>
<body data-fonts="${fonts}" data-theme-preference="${themePreference()}" data-background-grid="${backgroundGridShown() ? "on" : "off"}">
<header class="fv-toolbar">
  <button id="fv-picker" class="fv-picker" title="Go to view (/)" aria-haspopup="dialog" aria-expanded="false"></button>
  <button id="fv-follow" class="fv-icon" aria-pressed="false"></button>
  <button id="fv-declaration" class="fv-icon"></button>
  <span class="fv-spacer"></span>
  <button id="fv-fit" title="Fit the view to the window">Fit</button>
  <button id="fv-actual" title="Actual size">1:1</button>
  <button id="fv-orientation" class="fv-icon" title="Switch layout direction" aria-label="Switch layout direction"></button>
  <button id="fv-event-names" title="Show the names of all the events" aria-pressed="false" hidden>Event names</button>
  <button id="fv-phases" title="Close or open all the phases" hidden>Collapse all</button>
  <button id="fv-isolate" title="Show only the messages of the selected lifeline" hidden>Isolate lifeline</button>
  <button id="fv-background-grid" class="fv-icon"></button>
  <button id="fv-theme" class="fv-icon" title="Switch theme" aria-label="Switch theme"></button>
  <button id="fv-columns" title="Choose the columns of the table" aria-expanded="false" aria-controls="fv-columns-window" hidden>Columns</button>
  <button id="fv-csv" title="Export the table as CSV" hidden>CSV</button>
  <button id="fv-export" title="Export SVG with embedded fonts">SVG</button>
  <button id="fv-png" title="Export PNG at twice the size">PNG</button>
</header>
<div id="fv-status" class="fv-status" role="status"></div>
<main id="fv-canvas" class="fv-canvas" tabindex="0"><div id="fv-stage" class="fv-stage"></div></main>
<div id="fv-drop" class="fv-drop" hidden></div>
<div id="fv-about" class="fv-about" aria-live="polite" hidden></div>
<main id="fv-grid" hidden></main>
<section id="fv-columns-window" class="fv-columns" role="dialog" aria-label="Columns" hidden></section>
<div id="fv-popover" class="fv-popover" role="dialog" aria-label="Go to view" hidden>
  <input id="fv-search" class="fv-search" type="search" placeholder="Search views by name, package or kind" aria-controls="fv-list" autocomplete="off" spellcheck="false">
  <div id="fv-follow-note" class="fv-note" hidden></div>
  <div id="fv-list" class="fv-list" role="listbox" aria-label="Views"></div>
</div>
<script nonce="${nonce}" src="${script}"></script></body></html>`;
  }
}

function webviewOptions(extensionUri: vscode.Uri): vscode.WebviewOptions {
  return { enableScripts: true, localResourceRoots: [vscode.Uri.joinPath(extensionUri, "media", "fork-view")] };
}

/** The "Views" entry of the SysMVP side bar, drawn by the fork's renderer. */
class ForkSideBarView implements vscode.WebviewViewProvider, vscode.Disposable {
  private host: ForkViewHost | undefined;
  /** What to show once the view is opened for the first time. */
  private pending: ((host: ForkViewHost) => void) | undefined;

  constructor(
    private readonly extensionUri: vscode.Uri,
    private readonly state: vscode.Memento,
    private readonly handles: LspClientHandles,
    private readonly onDrop: (host: ForkViewHost) => Promise<void>,
  ) {}

  resolveWebviewView(view: vscode.WebviewView): void {
    view.webview.options = webviewOptions(this.extensionUri);
    const surface: ForkViewSurface = {
      webview: view.webview,
      get visible() {
        return view.visible;
      },
      onDidChangeVisibility: view.onDidChangeVisibility,
      onDidDispose: view.onDidDispose,
      setViewName: (name) => (view.description = name),
    };
    this.host = new ForkViewHost(surface, this.extensionUri, this.state, this.handles, () => (this.host = undefined), this.onDrop);
    this.pending?.(this.host);
    this.pending = undefined;
  }

  get panel(): ForkViewHost | undefined {
    return this.host;
  }

  get shown(): DiagramSelection | null {
    return this.host?.shown ?? null;
  }

  async open(act?: (host: ForkViewHost) => void): Promise<void> {
    if (this.host) act?.(this.host);
    else if (act) this.pending = act;
    await vscode.commands.executeCommand(`${FORK_VIEW_ID}.focus`);
  }

  dispose(): void {
    this.host?.dispose();
  }
}

/** Registers the Views side bar and its commands: `sysmvp.forkView.open` and `sysmvp.diagram.open`
 * (the side bar), `sysmvp.diagram.showView` (the side bar on one view, the command the server's
 * Create View refactoring runs), `sysmvp.createView` (Create View at the editor's cursor) and
 * `sysmvp.forkView.openInEditor` (one editor panel, revealed again when it is open). Returns what
 * the Model tree does with the views. */
export function registerForkView(context: vscode.ExtensionContext, handles: LspClientHandles): ElementInViews {
  const onDrop = (host: ForkViewHost): Promise<void> => elements.drop(host);
  const sideBar = new ForkSideBarView(context.extensionUri, context.workspaceState, handles, onDrop);
  const all = (): ForkViewHost[] => [sideBar.panel, panel?.host].filter((host): host is ForkViewHost => host !== undefined);
  const elements = new ElementInViews(
    {
      all,
      current: () => all().filter((host) => host.isVisible && host.drawn).sort((a, b) => b.lastUsed - a.lastUsed)[0],
      show: async (view, element) => {
        // A view that is on screen stays where it is.
        const shown = all().find((host) => host.isVisible && host.drawn?.handle === view.handle);
        const show = (host: ForkViewHost) => host.show({ kind: view.kind, reference: view.reference }, element);
        return shown ? show(shown) : sideBar.open(show);
      },
    },
    handles,
  );
  let panel: { reveal(): void; host: ForkViewHost } | undefined;
  context.subscriptions.push(
    sideBar,
    vscode.window.registerWebviewViewProvider(FORK_VIEW_ID, sideBar, { webviewOptions: { retainContextWhenHidden: true } }),
    vscode.commands.registerCommand("sysmvp.forkView.open", () => sideBar.open()),
    vscode.commands.registerCommand("sysmvp.diagram.open", () => sideBar.open()),
    vscode.commands.registerCommand("sysmvp.diagram.showView", (qualifiedName: unknown) =>
      sideBar.open(typeof qualifiedName === "string" ? (host) => host.showView(qualifiedName) : undefined)),
    vscode.commands.registerCommand("sysmvp.createView", () => createViewInEditor()),
    vscode.commands.registerCommand("sysmvp.forkView.openInEditor", () => {
      // The view of the side bar, where the button is, not the one last remembered.
      const { shown } = sideBar;
      if (panel) {
        if (shown) panel.host.show(shown);
        return panel.reveal();
      }
      const webviewPanel = vscode.window.createWebviewPanel(PANEL_TYPE, "View", vscode.ViewColumn.Beside, {
        ...webviewOptions(context.extensionUri),
        retainContextWhenHidden: true,
      });
      const surface: ForkViewSurface = {
        webview: webviewPanel.webview,
        get visible() {
          return webviewPanel.visible;
        },
        onDidChangeVisibility: webviewPanel.onDidChangeViewState,
        onDidDispose: webviewPanel.onDidDispose,
        setViewName: (name) => (webviewPanel.title = name ? `View: ${name}` : "View"),
      };
      const host = new ForkViewHost(surface, context.extensionUri, context.workspaceState, handles, () => {
        panel = undefined;
        webviewPanel.dispose();
      }, onDrop);
      if (shown) host.show(shown);
      panel = { reveal: () => webviewPanel.reveal(vscode.ViewColumn.Beside), host };
    }),
    { dispose: () => panel?.host.dispose() },
  );
  return elements;
}
