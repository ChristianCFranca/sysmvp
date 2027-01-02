// Messages between the fork's view panel (extension host) and its webview. Kept free of the
// `vscode` module so the webview bundle and its typecheck can share it.
import type { DiagramProduct } from "../generated/diagram-product/DiagramProduct";
import type { ViewKind } from "../generated/diagram-product/ViewKind";
import type { SourceRef } from "../generated/table-columns/SourceRef";
import type { TableColumnChoice } from "../generated/table-columns/TableColumnChoice";
import type { TableColumnsEditResult } from "../generated/table-columns/TableColumnsEditResult";
import type { TableColumnsResult } from "../generated/table-columns/TableColumnsResult";
import type { TableColumnsScope } from "../generated/table-columns/TableColumnsScope";
import type { ViewSpecificationDocument } from "../generated/view-specification/ViewSpecificationDocument";

/** One entry of the view picker. `key` names the view across sessions (pins, recents, the
 * chosen direction); `handle` only in this model state. `namespaces` are the namespaces that own
 * it, outermost first, as the server reports them. */
export type ForkViewOption = {
  handle: string;
  key: string;
  name: string;
  kind: ViewKind;
  namespaces: Array<{ name: string; qualifiedName: string }>;
};

/** The views to pick from, with the reader's pinned and recently opened ones (keys, the most
 * recent first). */
export type ForkViewCatalog = { views: ForkViewOption[]; pinned: string[]; recent: string[] };

/** Follow the cursor: the element at the editor's cursor and the views that show it.
 * `element: null`: the cursor is on no element any view could show. `indexing`: the views are
 * still being read; `handles` lists those found so far. */
export type ForkViewFollow = {
  enabled: boolean;
  element: string | null;
  handles: string[];
  indexing: { done: number; total: number } | null;
};

/** The renderer's input as the panel sends it: the shape `sysmvp diagram --format view-input` writes. */
export type ForkViewInput = {
  product: DiagramProduct;
  specification: ViewSpecificationDocument | null;
  specificationError: string | null;
};

/** `sysmvp.views.theme`: follow the editor, or draw in one theme whatever the editor uses. */
export type ForkViewThemePreference = "auto" | "light" | "dark";

/** The reading direction a reader chose for a view; `null` keeps the view kind's own. */
export type ForkViewOrientation = "horizontal" | "vertical";

/** An element of the model to point out in the view of `handle`: `name` is what the reader knows
 * it by, `keys` the `presentationKey` of each node that stands for it. */
export type ForkViewFocus = { handle: string; name: string; keys: string[] };

/** What the panel tells the webview. */
export type ForkViewHostMessage =
  | { type: "render"; catalog: ForkViewCatalog; selectedHandle: string; input: ForkViewInput; orientation: ForkViewOrientation | null }
  /** The model has no view to draw: the last drawing and its name go, `text` says why. */
  | { type: "empty"; text: string }
  /** The selected view could not be drawn: the picker names it, the last drawing goes and `text`
   * says why. */
  | { type: "failed"; catalog: ForkViewCatalog; selectedHandle: string; text: string }
  | { type: "catalog"; catalog: ForkViewCatalog }
  | { type: "follow"; follow: ForkViewFollow }
  | { type: "focus"; focus: ForkViewFocus }
  /** The reader took this element from the Model tree and can drop it on the view; `null`: what was
   * taken cannot be dropped. */
  | { type: "drag"; name: string | null }
  | { type: "status"; text: string; busy: boolean }
  | { type: "theme"; theme: ForkViewThemePreference }
  /** `sysmvp.views.backgroundGrid`: whether the dots behind a drawing show. */
  | { type: "backgroundGrid"; shown: boolean }
  /** The reader chose a PNG export; `transparent` leaves the canvas unpainted. */
  | { type: "exportPng"; transparent: boolean }
  /** What the columns of the table of `handle` are and could be. */
  | { type: "columns"; handle: string; answer: { result: TableColumnsResult } | { error: string } }
  /** The answer to the `columnsEdit` of the same `ticket`. */
  | { type: "columnsEdit"; ticket: number; answer: { result: TableColumnsEditResult } | { error: string } };

/** What the webview asks of the panel. `node` is an index into the product's nodes, `source` into
 * its sources: what a line without a node of its own is declared with. */
export type ForkViewWebviewMessage =
  | { type: "ready" }
  | { type: "select"; handle: string }
  | { type: "navigate"; node: number }
  | { type: "navigateSource"; source: number }
  /** Shows where a relationship is declared: `link` is an index into the links of the view
   * specification's tree. */
  | { type: "navigateLink"; link: number }
  /** Shows where the view is declared; the drawing stays. */
  | { type: "goToDeclaration"; handle: string }
  /** An exported file: CSV (a Grid View's table) and SVG as text, PNG as base64. */
  | { type: "exportFile"; content: string; name: string; format: "csv" | "svg" | "png" }
  /** The PNG button: the panel asks about the background, then sends `exportPng`. */
  | { type: "choosePng" }
  | { type: "setTheme"; theme: "light" | "dark" }
  | { type: "setBackgroundGrid"; shown: boolean }
  | { type: "setOrientation"; handle: string; orientation: ForkViewOrientation }
  | { type: "pin"; key: string; pinned: boolean }
  | { type: "setFollow"; enabled: boolean }
  /** The Columns window opened on this table, or its model changed. */
  | { type: "columns"; handle: string }
  /** What the chosen columns would write or, with `apply`, writing it. */
  | { type: "columnsEdit"; ticket: number; scope: TableColumnsScope; columns: TableColumnChoice[]; apply: boolean }
  /** Shows where the declared column at `index` is, counted among the declared ones. */
  | { type: "goToColumn"; index: number }
  | { type: "openSource"; source: SourceRef }
  /** The reader turned to this panel. */
  | { type: "used" }
  /** What was taken from the Model tree was dropped on the view. */
  | { type: "drop" }
  /** Nothing on screen stands for the element that `focus` named. */
  | { type: "focusMissing"; name: string }
  | { type: "error"; text: string };
