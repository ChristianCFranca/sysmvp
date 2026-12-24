// Follow the cursor: which of the model's views show the element at the editor's cursor.
//
// The views' products say which workspace elements each view draws, by the span of the
// element's declared name. The editor's outline (document symbols) says which declarations
// enclose the cursor, by the same span. The innermost declaration any view draws is the element
// followed. The products are read from the server once per model state, only while following
// is on, and the index is thrown away when the model changes.
import * as vscode from "vscode";
import type { LspClientHandles } from "../activation/lspClient";
import {
  DIAGRAM_PRESENTATION_METHOD,
  type DiagramPresentationParams,
  type DiagramPresentationResult,
  type DiagramViewChoice,
} from "../generated/diagram-presentation";
import type { DiagramProduct } from "../generated/diagram-product/DiagramProduct";
import type { ForkViewFollow } from "./forkViewProtocol";
import { followedElement, shownElements, ShownIndex, type Declaration } from "./viewPicker";

/** Views read at once while indexing. */
const PARALLEL_READS = 3;
/** Quiet time after a model change before the views are read again, so typing does not
 * re-read every view on each keystroke. */
const REINDEX_DELAY_MS = 800;
const CURSOR_DELAY_MS = 150;

function canonicalUri(uri: string): string {
  return vscode.Uri.parse(uri).toString();
}

function isModelDocument(document: vscode.TextDocument | undefined): document is vscode.TextDocument {
  return !!document && (document.languageId === "sysml" || document.languageId === "kerml");
}

/** The declarations enclosing a position, innermost first. */
function enclosing(symbols: readonly vscode.DocumentSymbol[], position: vscode.Position): vscode.DocumentSymbol[] {
  for (const symbol of symbols) {
    if (symbol.range.contains(position)) return [...enclosing(symbol.children ?? [], position), symbol];
  }
  return [];
}

export class ViewFollower implements vscode.Disposable {
  private enabled = false;
  private readonly disposables: vscode.Disposable[] = [];
  /** The model state the views are read for, and its catalog. */
  private model: { projectUri: string; digest: string; views: DiagramViewChoice[] } | undefined;
  /** The index of `model`, complete or still being read. */
  private index: { digest: string; shown: ShownIndex; done: number; total: number } | undefined;
  private reindexTimer: ReturnType<typeof setTimeout> | undefined;
  private cursorTimer: ReturnType<typeof setTimeout> | undefined;
  private symbols: { uri: string; version: number; symbols: vscode.DocumentSymbol[] } | undefined;
  /** The innermost declaration at the cursor, and those around it, kept while the cursor is in
   * no model document (as while the reader uses the view). */
  private cursor: { uri: string; chain: Declaration[] } | undefined;

  constructor(private readonly handles: LspClientHandles, private readonly publish: (follow: ForkViewFollow) => void) {}

  dispose(): void {
    this.setEnabled(false);
  }

  get isEnabled(): boolean {
    return this.enabled;
  }

  setEnabled(enabled: boolean): void {
    if (enabled === this.enabled) return;
    this.enabled = enabled;
    if (!enabled) {
      this.disposables.splice(0).forEach((disposable) => disposable.dispose());
      if (this.reindexTimer) clearTimeout(this.reindexTimer);
      if (this.cursorTimer) clearTimeout(this.cursorTimer);
      this.index = undefined;
      this.symbols = undefined;
      this.cursor = undefined;
      this.emit();
      return;
    }
    this.disposables.push(
      vscode.window.onDidChangeTextEditorSelection(() => this.scheduleCursor()),
      vscode.window.onDidChangeActiveTextEditor(() => this.scheduleCursor()),
    );
    this.scheduleCursor();
    this.scheduleIndex(0);
  }

  /** The panel drew a model state: its catalog is what is indexed. */
  update(projectUri: string, digest: string, views: DiagramViewChoice[]): void {
    const changed = this.model?.digest !== digest;
    this.model = { projectUri, digest, views };
    if (this.enabled && changed) this.scheduleIndex(this.index ? REINDEX_DELAY_MS : 0);
  }

  /** The model has no views left: nothing is indexed until `update` brings some. */
  clear(): void {
    if (this.reindexTimer) clearTimeout(this.reindexTimer);
    this.model = undefined;
    this.index = undefined;
    if (this.enabled) this.emit();
  }

  private scheduleIndex(delay: number): void {
    if (this.reindexTimer) clearTimeout(this.reindexTimer);
    this.reindexTimer = setTimeout(() => void this.buildIndex(), delay);
  }

  private scheduleCursor(): void {
    if (this.cursorTimer) clearTimeout(this.cursorTimer);
    this.cursorTimer = setTimeout(() => void this.readCursor(), CURSOR_DELAY_MS);
  }

  /** Reads every view's product for the current model state. A newer state abandons it. */
  private async buildIndex(): Promise<void> {
    const model = this.model;
    if (!this.enabled || !model) return;
    const index = { digest: model.digest, shown: new ShownIndex(), done: 0, total: model.views.length };
    this.index = index;
    this.emit();
    const current = () => this.enabled && this.index === index && this.model?.digest === index.digest;
    const queue = [...model.views];
    const worker = async () => {
      for (let view = queue.shift(); view && current(); view = queue.shift()) {
        const product = await this.readProduct(model.projectUri, view, index.digest).catch(() => undefined);
        if (!current()) return;
        if (product) for (const element of shownElements(product)) index.shown.add(canonicalUri(element.uri), element.range, view.handle);
        index.done += 1;
        this.emit();
      }
    };
    await Promise.all(Array.from({ length: PARALLEL_READS }, worker));
  }

  /** One view's product at this model state; `undefined` when the server has moved on. */
  private async readProduct(projectUri: string, view: DiagramViewChoice, digest: string): Promise<DiagramProduct | undefined> {
    const params: DiagramPresentationParams = {
      projectUri,
      selection: { kind: view.kind, reference: view.reference },
      preferredDocumentUri: null,
      expanded: [],
      knownProduct: null,
    };
    const result = await this.handles.client.sendRequest<DiagramPresentationResult>(DIAGRAM_PRESENTATION_METHOD, params);
    if (result.state !== "ready" || result.modelDigest !== digest || result.selectedHandle !== view.handle) return undefined;
    const product = JSON.parse(result.productJson) as DiagramProduct;
    return product.modelDigest === digest ? product : undefined;
  }

  private async readCursor(): Promise<void> {
    const editor = vscode.window.activeTextEditor;
    if (!this.enabled || !editor || !isModelDocument(editor.document)) return;
    const document = editor.document;
    const uri = document.uri.toString();
    if (this.symbols?.uri !== uri || this.symbols.version !== document.version) {
      const symbols = await vscode.commands.executeCommand<Array<vscode.DocumentSymbol | vscode.SymbolInformation> | undefined>(
        "vscode.executeDocumentSymbolProvider",
        document.uri,
      );
      this.symbols = { uri, version: document.version, symbols: (symbols ?? []).filter((symbol): symbol is vscode.DocumentSymbol => "children" in symbol) };
    }
    const chain = enclosing(this.symbols.symbols, editor.selection.active).map((symbol) => ({
      name: symbol.name,
      line: symbol.selectionRange.start.line,
      start: symbol.selectionRange.start.character,
      end: symbol.selectionRange.end.character,
    }));
    this.cursor = { uri: canonicalUri(uri), chain };
    this.emit();
  }

  private emit(): void {
    if (!this.enabled) return this.publish({ enabled: false, element: null, handles: [], indexing: null });
    const index = this.index;
    const indexing = index && index.done < index.total ? { done: index.done, total: index.total } : null;
    const { element, handles } = this.cursor && index ? followedElement(index.shown, this.cursor.uri, this.cursor.chain) : { element: this.cursor?.chain[0]?.name ?? null, handles: [] };
    this.publish({ enabled: true, element, handles, indexing });
  }
}
