// The Grid View in the fork's view panel: a table, not a drawing (SysML v2 9.2.20.2.5 arranges a
// Grid View's elements and relationships in a rectangular grid and gives it no graphical
// notation). Rows and columns are grouped by element type, and one click isolates a relationship
// with the types that take part in it. Headers stay in place while the table scrolls; the reader
// can search, sort and keep only the rows and columns without a trace. Hovering a cell lights its
// row and column; clicking a name or a mark opens its declaration. The content
// comes from `buildGrid` (view-renderer); this module only presents it. Its styles are its own,
// injected once, with colours from the design tokens of the drawing's theme.
import {
  countRelationships,
  markKindOf,
  markFace,
  markText,
  TOKENS,
  filteredKinds,
  gridFilters,
  groupByType,
  isContradicted,
  nothingUntraced,
  participants,
  shownRelationships,
  untracedAxes,
  visibleMarks,
  type GridEntry,
  type GridMark,
  type GridModel,
  type GridSelection,
  type RelationshipMatrix,
  type ElementTable,
  type ThemeName,
} from "../../view-renderer/src/index.ts";

type Order = "model" | "asc" | "desc";

export interface TableOrder {
  by: string;
  title: string;
  order: Order;
}

const MODEL_ORDER: TableOrder = { by: "name", title: "Name", order: "model" };
/** A column whose longest text is shorter takes only the width it needs. */
const SHORT_TEXT = 32;
const DECLARATION = '<svg viewBox="0 0 16 16" width="13" height="13" aria-hidden="true"><path d="M6 3 2 8l4 5M10 3l4 5-4 5" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/></svg>';

/** What the reader chose for one view; kept while the panel shows other views. */
interface GridState {
  query: string;
  /** The relationships isolated by the reader; empty shows all of them. */
  filters: Set<string>;
  gapsOnly: boolean;
  /** Matrix rows: by name, or by trace count. */
  rowOrder: { by: "name" | "count"; order: Order };
  /** Table rows: by the column of this key, called `title` when it was last on screen. */
  tableOrder: TableOrder;
  columnOrder: Order;
}

const STYLE = `
.fg-root { display: flex; flex-direction: column; flex: 1; min-height: 0; margin: 0 6px 6px; padding: 6px; gap: 6px; background: var(--fg-canvas); color: var(--fg-text); border: 1px solid var(--vscode-panel-border, var(--vscode-widget-border, transparent)); border-radius: 6px; font-family: '${TOKENS.font.sans}', var(--vscode-font-family), sans-serif; }
.fg-root[hidden] { display: none; }
.fg-head { color: var(--fg-muted); font-size: 11.5px; line-height: 1.45; padding: 2px 2px 0; }
.fg-head .fg-title { color: var(--fg-header-text); font-size: 12.5px; }
.fg-head .fg-title b { font-weight: 600; }
.fg-head code { font-family: '${TOKENS.font.mono}', var(--vscode-editor-font-family), monospace; font-size: 11px; color: var(--fg-text); }
.fg-head .fg-warning { color: var(--fg-gap-text); background: var(--fg-gap-fill); border-radius: 3px; padding: 1px 6px; margin-top: 2px; }
.fg-bar { display: flex; flex-wrap: wrap; align-items: center; gap: 6px; }
.fg-bar input { flex: 0 1 16em; min-width: 8em; background: var(--fg-fill); color: var(--fg-text); border: 1px solid var(--fg-rule); border-radius: 2px; padding: 3px 6px; font: inherit; font-size: 12px; }
.fg-tools { display: contents; }
.fg-bar input::placeholder { color: var(--fg-muted); }
.fg-bar input:focus { outline: 1px solid var(--vscode-focusBorder); outline-offset: -1px; }
.fg-chip { display: inline-flex; align-items: center; gap: 5px; border: 1px solid var(--fg-rule); background: var(--fg-fill); color: var(--fg-chip, var(--fg-text)); border-radius: 5px; padding: 1px 8px; font: inherit; font-size: 11.5px; cursor: pointer; line-height: 18px; }
.fg-chip .fg-n { color: var(--fg-muted); font-weight: 400; }
.fg-chip:hover:not(:disabled) { border-color: var(--fg-strong-rule); }
.fg-chip[aria-pressed="true"] { background: color-mix(in srgb, var(--fg-chip, var(--fg-text)) 14%, var(--fg-fill)); border-color: var(--fg-chip, var(--fg-text)); font-weight: 600; }
.fg-filters { display: inline-flex; flex-wrap: wrap; gap: 5px; }
.fg-chip.fg-gaps[aria-pressed="true"] { background: var(--fg-gap-fill); color: var(--fg-gap-text); border-color: transparent; }
.fg-chip:disabled { cursor: default; opacity: 0.4; }
.fg-chip:focus-visible { outline: 1px solid var(--vscode-focusBorder); }
.fg-summary { color: var(--fg-muted); font-size: 11.5px; }
.fg-summary .fg-gap-count { color: var(--fg-gap-text); background: var(--fg-gap-fill); border-radius: 3px; padding: 0 5px; }
.fg-scroll { position: relative; flex: 1; min-height: 0; overflow: auto; border: 1px solid var(--fg-rule); border-radius: 4px; background: var(--fg-canvas); }
.fg-empty { display: flex; flex-wrap: wrap; align-items: center; gap: 10px; padding: 16px; color: var(--fg-muted); font-size: 12px; }
table.fg-table { border-collapse: separate; border-spacing: 0; font-size: 11.5px; color: var(--fg-text); background: var(--fg-fill); }
.fg-table th, .fg-table td { border-right: 1px solid var(--fg-rule); border-bottom: 1px solid var(--fg-rule); padding: 0; }
.fg-table thead th { position: sticky; top: 0; z-index: 2; background: var(--fg-header-fill); color: var(--fg-header-text); font-weight: 500; border-bottom-color: var(--fg-strong-rule); }
.fg-table tfoot td, .fg-table tfoot th { position: sticky; bottom: 0; z-index: 2; background: var(--fg-header-fill); color: var(--fg-muted); border-top: 1px solid var(--fg-strong-rule); }
.fg-table tbody th, .fg-table tfoot th { position: sticky; left: 0; z-index: 1; background: var(--fg-fill); text-align: left; font-weight: 400; border-right-color: var(--fg-strong-rule); }
.fg-table tfoot th { z-index: 3; background: var(--fg-header-fill); }
.fg-table thead th.fg-corner { left: 0; z-index: 4; vertical-align: bottom; text-align: left; border-right-color: var(--fg-strong-rule); }
.fg-table.fg-element tbody tr:nth-child(even) td { background: var(--fg-stripe); }
.fg-name { display: flex; gap: 8px; align-items: baseline; padding: 5px 10px; white-space: nowrap; max-width: 320px; overflow: hidden; text-overflow: ellipsis; cursor: pointer; border-radius: 3px; }
.fg-name:hover .fg-label { text-decoration: underline; }
.fg-id { font-family: '${TOKENS.font.mono}', monospace; font-size: 11px; color: var(--fg-id-text); }
.fg-label { color: var(--fg-header-text); overflow: hidden; text-overflow: ellipsis; }
.fg-matrix tbody th, .fg-matrix tfoot th, .fg-matrix thead th.fg-corner { border-right: 0; }
.fg-matrix thead tr:first-child th { height: 22px; }
.fg-matrix thead tr:nth-child(2) th { top: 23px; }
.fg-table thead th.fg-type { color: var(--fg-muted); font-size: 11px; text-align: center; padding: 0 6px; white-space: nowrap; border-bottom-color: var(--fg-rule); }
.fg-matrix .fg-first { border-left: 2px solid var(--fg-strong-rule); }
.fg-table tbody .fg-band th { height: 22px; background: var(--fg-header-fill); color: var(--fg-muted); font-size: 11px; font-weight: 500; }
.fg-band span { position: sticky; left: 0; padding: 0 10px; }
.fg-col { min-width: 44px; vertical-align: bottom; }
.fg-col .fg-name { writing-mode: vertical-rl; transform: rotate(180deg); max-height: 220px; max-width: none; padding: 8px 0; margin: 0 auto; gap: 6px; display: flex; }
.fg-sort { background: none; border: none; color: var(--fg-muted); font: inherit; font-size: 11px; padding: 6px 10px; cursor: pointer; text-align: left; white-space: nowrap; }
.fg-sort:hover { color: var(--fg-hover-text); }
.fg-sort[data-active="true"] { color: var(--fg-hover-text); }
.fg-count { text-align: center; color: var(--fg-muted); min-width: 38px; }
.fg-cell { height: 28px; }
.fg-stack { display: flex; flex-direction: column; gap: 2px; box-sizing: border-box; height: 100%; min-height: 28px; padding: 2px; }
.fg-mark { display: flex; flex: 1 0 24px; align-items: center; justify-content: center; gap: 4px; box-sizing: border-box; padding: 0 6px; font-size: 11px; font-weight: 600; color: var(--fg-chip); background: color-mix(in srgb, var(--fg-chip) 17%, var(--fg-fill)); cursor: pointer; white-space: nowrap; }
.fg-mark:hover { background: color-mix(in srgb, var(--fg-chip) 30%, var(--fg-fill)); }
.fg-mark.fg-negated { background: var(--fg-fill); box-shadow: inset 0 0 0 1.5px var(--fg-chip); }
.fg-mark.fg-unmet { color: var(--fg-unmet-text); background: var(--fg-unmet-fill); }
.fg-mark.fg-unmet:hover { filter: brightness(1.12); }
.fg-arrow { width: 0; height: 0; border: 4px solid transparent; }
.fg-arrow[data-to="row"] { border-left-width: 0; border-right: 5px solid currentColor; }
.fg-arrow[data-to="column"] { border-top-width: 0; border-bottom: 5px solid currentColor; }
.fg-summary .fg-unmet-count { color: var(--fg-unmet-text); background: var(--fg-unmet-fill); border-radius: 3px; padding: 0 5px; }
.fg-table .fg-focused { outline: 2px solid var(--fv-focus); outline-offset: -2px; background: var(--fv-focus-fill); }
.fg-table .fg-gap { background: var(--fg-gap-fill); }
.fg-gap .fg-label, .fg-gap .fg-id, td.fg-count.fg-gap, tfoot td.fg-gap { color: var(--fg-gap-text); }
.fg-table .fg-hot-row td, .fg-table .fg-hot-row th, .fg-table .fg-hot-col { background: var(--fg-cross); }
.fg-table td.fg-hot-cell { background: var(--fg-hover); box-shadow: inset 0 0 0 1px var(--fg-hover-text); }
.fg-table thead th.fg-hot-col .fg-label, .fg-table .fg-hot-row th .fg-label { color: var(--fg-hover-text); font-weight: 600; }
.fg-table.fg-element td { padding: 5px 10px; vertical-align: top; }
.fg-table.fg-element td.fg-text { white-space: pre-wrap; max-width: 46em; }
.fg-table.fg-element td.fg-long { min-width: 16em; }
.fg-table.fg-element .fg-fixed { position: sticky; z-index: 1; }
.fg-table.fg-element thead .fg-fixed { z-index: 3; }
.fg-table.fg-element tbody td.fg-fixed { background: var(--fg-fill); }
.fg-table.fg-element tbody tr:nth-child(even) td.fg-fixed { background: var(--fg-stripe); }
.fg-table.fg-element tbody tr:hover td.fg-fixed { background: var(--fg-cross); }
.fg-table.fg-element .fg-fixed.fg-last { border-right-color: var(--fg-strong-rule); }
.fg-heading { display: flex; align-items: center; }
.fg-go { display: inline-flex; flex: none; background: none; border: none; border-radius: 3px; color: var(--fg-muted); padding: 4px; margin-right: 6px; cursor: pointer; opacity: 0.6; }
.fg-go:hover, .fg-go:focus-visible { color: var(--fg-hover-text); opacity: 1; }
.fg-notice { display: flex; align-items: center; gap: 10px; border-radius: 4px; padding: 5px 10px; font-size: 12px; background: var(--fg-cross); color: var(--fg-text); }
.fg-notice span { flex: 1; }
.fg-notice[hidden] { display: none; }
.fg-notice button { background: none; border: none; font: inherit; color: var(--fg-hover-text); text-decoration: underline; cursor: pointer; padding: 2px 4px; }
.fg-table.fg-element td.fg-id-cell { font-family: '${TOKENS.font.mono}', monospace; font-size: 11px; color: var(--fg-id-text); white-space: nowrap; cursor: pointer; }
.fg-table.fg-element td.fg-name-cell { color: var(--fg-header-text); white-space: nowrap; cursor: pointer; }
.fg-table.fg-element td.fg-name-cell:hover, .fg-table.fg-element td.fg-id-cell:hover { text-decoration: underline; }
.fg-table.fg-element thead th { padding: 0; text-align: left; }
.fg-table.fg-element tbody tr:hover td { background: var(--fg-cross); }
`;

const VARIABLES: Record<string, keyof (typeof TOKENS)["themes"]["light"]["grid"]> = {
  "--fg-fill": "fill",
  "--fg-header-fill": "headerFill",
  "--fg-header-text": "headerText",
  "--fg-id-text": "idText",
  "--fg-text": "text",
  "--fg-muted": "muted",
  "--fg-rule": "rule",
  "--fg-strong-rule": "strongRule",
  "--fg-stripe": "stripe",
  "--fg-hover": "hover",
  "--fg-cross": "cross",
  "--fg-hover-text": "hoverText",
  "--fg-gap-fill": "gapFill",
  "--fg-gap-text": "gapText",
  "--fg-unmet-fill": "unmetFill",
  "--fg-unmet-text": "unmetText",
};

const ARROWS: Record<Order, string> = { model: "", asc: " ▲", desc: " ▼" };

function element<K extends keyof HTMLElementTagNameMap>(tag: K, className?: string, text?: string): HTMLElementTagNameMap[K] {
  const created = document.createElement(tag);
  if (className) created.className = className;
  if (text !== undefined) created.textContent = text;
  return created;
}

function nextOrder(order: Order): Order {
  return order === "model" ? "asc" : order === "asc" ? "desc" : "model";
}

export class GridTable {
  private readonly head = element("div", "fg-head");
  private readonly notice = element("div", "fg-notice");
  private readonly bar = element("div", "fg-bar");
  private readonly scroll = element("div", "fg-scroll");
  private readonly search = element("input");
  /** Everything in the bar after the search box. The box itself never leaves the page, so it
   * keeps the focus while the reader types. */
  private readonly tools = element("span", "fg-tools");
  private model: GridModel | undefined;
  private key = "";
  private readonly states = new Map<string, GridState>();
  private theme: ThemeName = "light";
  /** The selection the table shows now, for export. */
  private shown: GridSelection = { rows: [] };
  private hot: { cell?: HTMLElement; row?: HTMLElement; cells: HTMLElement[] } = { cells: [] };

  /** The nodes that `focus` pointed out. */
  private focused: ReadonlySet<number> = new Set();

  private readonly root: HTMLElement;
  private readonly navigate: (node: number) => void;
  private readonly goToColumn: (key: string) => void;

  constructor(root: HTMLElement, navigate: (node: number) => void, goToColumn: (key: string) => void) {
    this.root = root;
    this.navigate = navigate;
    this.goToColumn = goToColumn;
    this.notice.setAttribute("role", "status");
    this.notice.hidden = true;
    if (!document.getElementById("fg-style")) {
      const style = element("style");
      style.id = "fg-style";
      style.textContent = STYLE;
      document.head.appendChild(style);
    }
    root.classList.add("fg-root");
    this.search.type = "search";
    this.search.placeholder = "Search names and IDs";
    this.search.setAttribute("aria-label", "Search the grid");
    this.search.addEventListener("input", () => {
      this.state().query = this.search.value;
      this.renderBody();
    });
    this.bar.replaceChildren(this.search, this.tools);
    root.replaceChildren(this.head, this.notice, this.bar, this.scroll);
    this.scroll.addEventListener("pointerover", (event) => this.hover(event.target as Element));
    this.scroll.addEventListener("pointerleave", () => this.clearHot());
    this.scroll.addEventListener("click", (event) => {
      const target = (event.target as Element).closest<HTMLElement>("[data-node]");
      const index = target ? Number(target.dataset.node) : NaN;
      if (Number.isInteger(index)) this.navigate(index);
    });
  }

  /** Shows a grid. The same view keeps the reader's search, sort and filters across edits. */
  show(model: GridModel, key: string): void {
    if (key !== this.key) this.tell(undefined);
    this.model = model;
    this.key = key;
    this.search.value = this.state().query;
    this.renderHead();
    this.renderBody();
  }

  /** Whether the table on screen names the element of `node` or marks its relationship. */
  has(node: number): boolean {
    return this.scroll.querySelector(`[data-node="${node}"]`) !== null;
  }

  /** Points out the rows, columns and marks of `nodes`, and returns them. Only the next `focus`
   * takes the marks away: they stay as the reader sorts and filters. */
  focus(nodes: readonly number[]): HTMLElement[] {
    this.focused = new Set(nodes);
    return this.markFocused();
  }

  private markFocused(): HTMLElement[] {
    const marked: HTMLElement[] = [];
    for (const block of this.scroll.querySelectorAll<HTMLElement>("[data-node]")) {
      const isFocused = this.focused.has(Number(block.dataset.node));
      block.classList.toggle("fg-focused", isFocused);
      if (isFocused) marked.push(block);
    }
    return marked;
  }

  /** Says in one line what happened to the table; `undefined` takes the last one away. */
  tell(text: string | undefined): void {
    this.notice.hidden = text === undefined;
    if (text === undefined) return;
    const done = element("button", undefined, "OK");
    done.addEventListener("click", () => this.tell(undefined));
    this.notice.replaceChildren(element("span", undefined, text), done);
  }

  /** The order of the rows of the table on screen, to give back with `setOrder`. */
  order(): TableOrder {
    return this.state().tableOrder;
  }

  setOrder(order: TableOrder): void {
    this.state().tableOrder = order;
  }

  setTheme(theme: ThemeName): void {
    const changed = theme !== this.theme;
    this.theme = theme;
    const tokens = TOKENS.themes[theme];
    for (const [variable, token] of Object.entries(VARIABLES)) this.root.style.setProperty(variable, tokens.grid[token]);
    this.root.style.setProperty("--fg-canvas", tokens.canvas);
    // Marks and chips carry their kind's colour inline.
    if (changed && this.model) this.renderBody();
  }

  /** The rows, columns and kinds on screen, in screen order. */
  selection(): GridSelection {
    return this.shown;
  }

  private state(): GridState {
    let state = this.states.get(this.key);
    if (!state) {
      state = { query: "", filters: new Set(), gapsOnly: false, rowOrder: { by: "name", order: "model" }, tableOrder: MODEL_ORDER, columnOrder: "model" };
      this.states.set(this.key, state);
    }
    return state;
  }

  private chipColor(token: string): string {
    return (TOKENS.themes[this.theme].grid as Record<string, string>)[token];
  }

  private renderHead(): void {
    const model = this.model!;
    const title = element("div", "fg-title");
    for (const part of model.frame.title) {
      const span = part.role === "frameStrong" ? element("b", undefined, part.text) : element("span", undefined, part.text);
      title.appendChild(span);
    }
    const lines = model.frame.specification.map((line) => {
      const row = element("div");
      for (const part of line) row.appendChild(part.role === "frameCode" ? element("code", undefined, part.text) : element("span", undefined, part.text));
      return row;
    });
    const warnings = model.frame.warnings.map((line) => element("div", "fg-warning", line.map((part) => part.text).join("")));
    this.head.replaceChildren(title, ...lines, ...warnings);
  }

  /** Bar, table and the selection for export, from the model and the reader's state. */
  private renderBody(): void {
    const model = this.model!;
    this.clearHot();
    if (model.content.layout === "matrix") this.renderMatrix(model.content);
    else this.renderTable(model.content);
    this.markFocused();
  }

  private matches(entry: GridEntry, query: string): boolean {
    return entry.text.toLowerCase().includes(query) || entry.keyword.toLowerCase().includes(query);
  }

  private renderMatrix(matrix: RelationshipMatrix): void {
    const state = this.state();
    const kinds = filteredKinds(matrix, state.filters);
    const isolated = gridFilters(matrix).filter((filter) => state.filters.has(filter.key));
    // An isolated relationship is read against the types it relates; the others are not missing it.
    const axes = isolated.length > 0 ? participants(matrix, kinds) : { rows: matrix.rows.map((_, index) => index), columns: matrix.columns.map((_, index) => index) };
    const query = state.query.trim().toLowerCase();
    const allRows = matrix.rows.map((_, row) => row);
    const allColumns = matrix.columns.map((_, column) => column);
    const counts = {
      rows: new Map(allRows.map((row) => [row, countRelationships(allColumns.flatMap((column) => visibleMarks(matrix, row, column, kinds)))])),
      columns: new Map(allColumns.map((column) => [column, countRelationships(allRows.flatMap((row) => visibleMarks(matrix, row, column, kinds)))])),
    };
    const gapRows = axes.rows.filter((row) => (counts.rows.get(row) ?? 0) === 0).length;
    const gapColumns = axes.columns.filter((column) => (counts.columns.get(column) ?? 0) === 0).length;
    const gapsOnly = state.gapsOnly && matrix.complete;

    // Search keeps the matching rows and the matching columns; an axis with no match stays whole.
    const filter = (entries: GridEntry[], axis: number[], count: Map<number, number>) => {
      let kept = axis;
      if (query) {
        const found = kept.filter((index) => this.matches(entries[index], query));
        if (found.length > 0) kept = found;
      }
      // Without whole axes, an element is listed for its relationships: with all of them
      // hidden, it is not listed.
      if (!matrix.complete) kept = kept.filter((index) => (count.get(index) ?? 0) > 0);
      return kept;
    };
    let rows = filter(matrix.rows, axes.rows, counts.rows);
    let columns = filter(matrix.columns, axes.columns, counts.columns);
    const empty = matrix.rows.length === 0 && matrix.columns.length === 0;
    let message: string | undefined;
    if (gapsOnly && !empty) {
      const untraced = untracedAxes({ rows, columns }, counts);
      if (!untraced) message = nothingUntraced(isolated, gapRows + gapColumns > 0 ? state.query.trim() : "");
      ({ rows, columns } = untraced ?? { rows: [], columns: [] });
    }
    const byName = (entries: GridEntry[]) => (a: number, b: number) => entries[a].text.localeCompare(entries[b].text, undefined, { numeric: true });
    const sign = (order: Order) => (order === "desc" ? -1 : 1);
    if (state.rowOrder.order !== "model") {
      const compare = state.rowOrder.by === "count" ? (a: number, b: number) => (counts.rows.get(a) ?? 0) - (counts.rows.get(b) ?? 0) : byName(matrix.rows);
      rows = [...rows].sort((a, b) => sign(state.rowOrder.order) * compare(a, b) || a - b);
    }
    if (state.columnOrder !== "model") {
      columns = [...columns].sort((a, b) => sign(state.columnOrder) * ((counts.columns.get(a) ?? 0) - (counts.columns.get(b) ?? 0)) || a - b);
    }
    // The order chosen above holds inside each group.
    const rowGroups = groupByType(matrix.rows, rows);
    const columnGroups = groupByType(matrix.columns, columns);
    rows = rowGroups.flatMap((group) => group.members);
    columns = columnGroups.flatMap((group) => group.members);
    this.shown = { rows, columns, kinds, message };

    // Bar: search, relationships, gaps, summary.
    const filters = element("span", "fg-filters");
    filters.setAttribute("role", "group");
    filters.setAttribute("aria-label", "Relationships shown");
    const all = element("button", "fg-chip", "All");
    all.setAttribute("aria-pressed", String(isolated.length === 0));
    all.title = "Show every traceability relationship";
    all.addEventListener("click", () => {
      // With no relationship to release, All releases the filter for the missing traces.
      if (isolated.length === 0) state.gapsOnly = false;
      state.filters.clear();
      this.renderBody();
    });
    filters.append(all, ...gridFilters(matrix).map((filter) => {
      const chip = element("button", "fg-chip");
      const active = state.filters.has(filter.key);
      chip.style.setProperty("--fg-chip", this.chipColor(filter.token));
      chip.setAttribute("aria-pressed", String(active));
      chip.title = `Show only ${filter.label} and the elements it relates\nCtrl or Cmd + click to combine relationships`;
      chip.append(element("span", undefined, filter.label), element("span", "fg-n", String(filter.count)));
      chip.addEventListener("click", (event) => {
        const combine = event.ctrlKey || event.metaKey;
        // A click on the only active filter goes back to all of them.
        const remove = active && (combine || state.filters.size === 1);
        if (!combine) state.filters.clear();
        if (remove) state.filters.delete(filter.key);
        else state.filters.add(filter.key);
        this.renderBody();
      });
      return chip;
    }));
    const gaps = element("button", "fg-chip fg-gaps", "Untraced only");
    gaps.setAttribute("aria-pressed", String(gapsOnly));
    gaps.disabled = !matrix.complete;
    gaps.title = matrix.complete ? "Show only the rows and columns without a shown relationship" : "Expose two groups, rows first, to see untraced elements";
    gaps.addEventListener("click", () => {
      state.gapsOnly = !state.gapsOnly;
      this.renderBody();
    });
    const summary = element("span", "fg-summary");
    const count = (shown: number, all: number, word: string) => `${shown === all ? shown : `${shown} of ${all}`} ${word}${all === 1 ? "" : "s"}`;
    summary.append(`${count(rows.length, matrix.rows.length, "row")} × ${count(columns.length, matrix.columns.length, "column")}`);
    if (matrix.complete && (gapRows > 0 || gapColumns > 0)) {
      summary.append(" · ", element("span", "fg-gap-count", `${isolated.length > 0 ? `without ${isolated.map((filter) => filter.label).join(" or ")}` : "untraced"}: ${gapRows} ${gapRows === 1 ? "row" : "rows"}, ${gapColumns} ${gapColumns === 1 ? "column" : "columns"}`));
    } else if (matrix.complete && rows.length > 0 && columns.length > 0) summary.append(" · every row and column traced");
    const contradicted = shownRelationships(matrix, rows, columns, kinds).filter(isContradicted).length;
    if (contradicted > 0) {
      summary.append(" · ", element("span", "fg-unmet-count", `${contradicted} ${contradicted === 1 ? "claim does" : "claims do"} not hold`));
    }
    this.tools.replaceChildren(filters, gaps, summary);

    if (empty) {
      this.scroll.replaceChildren(element("div", "fg-empty", "The view exposes no elements to arrange in a grid."));
      return;
    }
    if (message) {
      const block = element("div", "fg-empty");
      const back = element("button", "fg-chip", "Turn off “Untraced only”");
      back.addEventListener("click", () => {
        state.gapsOnly = false;
        this.renderBody();
      });
      block.append(element("span", undefined, message), back);
      this.scroll.replaceChildren(block);
      return;
    }

    const table = element("table", "fg-table fg-matrix");
    const head = element("thead");
    const typeRow = element("tr");
    const headRow = element("tr");
    const corner = element("th", "fg-corner");
    corner.rowSpan = 2;
    const sortRows = element("button", "fg-sort", `Rows${state.rowOrder.by === "name" ? ARROWS[state.rowOrder.order] : ""}`);
    sortRows.dataset.active = String(state.rowOrder.by === "name" && state.rowOrder.order !== "model");
    sortRows.title = "Sort rows by ID and name";
    sortRows.addEventListener("click", () => {
      state.rowOrder = { by: "name", order: state.rowOrder.by === "name" ? nextOrder(state.rowOrder.order) : "asc" };
      this.renderBody();
    });
    corner.appendChild(sortRows);
    typeRow.appendChild(corner);
    // A thicker rule opens each group of columns, from the header to the footer.
    const opens = new Set(columnGroups.map((group) => group.members[0]));
    for (const group of columnGroups) {
      const th = element("th", "fg-type fg-first", group.type);
      th.colSpan = group.members.length;
      typeRow.appendChild(th);
    }
    const columnCells = new Map<number, HTMLElement[]>();
    const cellsOf = (column: number) => {
      let list = columnCells.get(column);
      if (!list) columnCells.set(column, (list = []));
      return list;
    };
    for (const column of columns) {
      const entry = matrix.columns[column];
      const th = element("th", opens.has(column) ? "fg-col fg-first" : "fg-col");
      th.dataset.c = String(column);
      if (matrix.complete && (counts.columns.get(column) ?? 0) === 0) th.classList.add("fg-gap");
      th.appendChild(this.nameBlock(entry));
      cellsOf(column).push(th);
      headRow.appendChild(th);
    }
    const countHead = element("th", "fg-count");
    countHead.rowSpan = 2;
    const sortCount = element("button", "fg-sort", `Traces${state.rowOrder.by === "count" ? ARROWS[state.rowOrder.order] : ""}`);
    sortCount.dataset.active = String(state.rowOrder.by === "count" && state.rowOrder.order !== "model");
    sortCount.title = "Sort rows by their number of traces";
    sortCount.addEventListener("click", () => {
      state.rowOrder = { by: "count", order: state.rowOrder.by === "count" ? nextOrder(state.rowOrder.order) : "asc" };
      this.renderBody();
    });
    countHead.appendChild(sortCount);
    typeRow.appendChild(countHead);
    head.append(typeRow, headRow);

    const body = element("tbody");
    for (const group of rowGroups) {
      if (rowGroups.length > 1) {
        const band = element("tr", "fg-band");
        const th = element("th");
        th.colSpan = columns.length + 2;
        th.appendChild(element("span", undefined, group.type));
        band.appendChild(th);
        body.appendChild(band);
      }
      for (const row of group.members) {
        const entry = matrix.rows[row];
        const tr = element("tr");
        tr.dataset.r = String(row);
        const th = element("th");
        const gap = matrix.complete && (counts.rows.get(row) ?? 0) === 0;
        if (gap) th.classList.add("fg-gap");
        th.appendChild(this.nameBlock(entry));
        tr.appendChild(th);
        for (const column of columns) {
          const td = element("td", opens.has(column) ? "fg-cell fg-first" : "fg-cell");
          td.dataset.c = String(column);
          const marks = visibleMarks(matrix, row, column, kinds);
          if (marks.length > 0) {
            const stack = element("div", "fg-stack");
            stack.append(...marks.map((mark) => this.markBlock(mark, entry, matrix.columns[column])));
            td.appendChild(stack);
          }
          cellsOf(column).push(td);
          tr.appendChild(td);
        }
        const count = element("td", "fg-count", String(counts.rows.get(row) ?? 0));
        if (gap) count.classList.add("fg-gap");
        tr.appendChild(count);
        body.appendChild(tr);
      }
    }
    const foot = element("tfoot");
    const footRow = element("tr");
    const footLabel = element("th");
    const sortColumns = element("button", "fg-sort", `Traces per column${ARROWS[state.columnOrder]}`);
    sortColumns.dataset.active = String(state.columnOrder !== "model");
    sortColumns.title = "Sort columns by their number of traces";
    sortColumns.addEventListener("click", () => {
      state.columnOrder = nextOrder(state.columnOrder);
      this.renderBody();
    });
    footLabel.appendChild(sortColumns);
    footRow.appendChild(footLabel);
    for (const column of columns) {
      const value = counts.columns.get(column) ?? 0;
      const td = element("td", opens.has(column) ? "fg-count fg-first" : "fg-count", String(value));
      td.dataset.c = String(column);
      if (matrix.complete && value === 0) td.classList.add("fg-gap");
      cellsOf(column).push(td);
      footRow.appendChild(td);
    }
    footRow.appendChild(element("td", "fg-count", String(shownRelationships(matrix, rows, columns, kinds).length)));
    foot.appendChild(footRow);
    table.append(head, body, foot);
    this.columnCells = columnCells;
    this.scroll.replaceChildren(table);
  }

  private columnCells = new Map<number, HTMLElement[]>();

  /** One relationship of a cell: its direction, its abbreviation and its verdict. */
  private markBlock(mark: GridMark, row: GridEntry, column: GridEntry): HTMLElement {
    const kind = markKindOf(mark.kind);
    const face = markFace(mark);
    const block = element("div", "fg-mark");
    if (face.fill === "solid") block.classList.add("fg-unmet");
    else if (face.fill === "outline") block.classList.add("fg-negated");
    block.style.setProperty("--fg-chip", this.chipColor(face.token));
    block.dataset.node = String(mark.origin);
    if (face.arrow) {
      const arrow = element("span", "fg-arrow");
      arrow.dataset.to = face.arrow;
      block.appendChild(arrow);
    }
    block.appendChild(element("span", undefined, face.text));
    if (face.sign) block.appendChild(element("span", undefined, face.sign));
    const [from, to] = mark.forward ? [row, column] : [column, row];
    const reasons = (mark.satisfaction?.reasons ?? []).map((reason) => `\n  ${reason}`).join("");
    block.title = `${from.text}  «${kind.label}»  ${to.text}${reasons}\n${markText(mark)} · click to open its declaration`;
    return block;
  }

  private nameBlock(entry: GridEntry): HTMLElement {
    const block = element("div", "fg-name");
    block.dataset.node = String(entry.node);
    block.title = `${entry.keyword} ${entry.text}\nClick to open its declaration`;
    if (entry.id) block.appendChild(element("span", "fg-id", entry.id));
    block.appendChild(element("span", "fg-label", entry.name));
    return block;
  }

  private renderTable(table: ElementTable): void {
    const state = this.state();
    const query = state.query.trim().toLowerCase();
    let rows = table.rows.map((_, index) => index);
    if (query) rows = rows.filter((index) => table.rows[index].cells.some((cell) => cell.toLowerCase().includes(query)));
    // Without the column that orders them, the rows are back in the order of the model.
    const ordering = table.columns.find((column) => column.key === state.tableOrder.by);
    if (ordering) state.tableOrder = { ...state.tableOrder, title: ordering.title };
    else {
      if (state.tableOrder.order !== "model") this.tell(`The table was sorted by “${state.tableOrder.title}”. That column is gone, so the rows are back in model order.`);
      state.tableOrder = MODEL_ORDER;
    }
    const { order } = state.tableOrder;
    const by = table.columns.findIndex((column) => column.key === state.tableOrder.by);
    if (order !== "model") {
      rows.sort((a, b) => (order === "desc" ? -1 : 1) * table.rows[a].cells[by].localeCompare(table.rows[b].cells[by], undefined, { numeric: true }) || a - b);
    }
    this.shown = { rows };
    const summary = element("span", "fg-summary", query ? `${rows.length} of ${table.rows.length} rows` : `${table.rows.length} ${table.rows.length === 1 ? "row" : "rows"}`);
    this.tools.replaceChildren(summary);
    if (table.rows.length === 0) {
      this.scroll.replaceChildren(element("div", "fg-empty", "The view exposes no elements to list."));
      return;
    }
    const element_ = element("table", "fg-table fg-element");
    const head = element("thead");
    const headRow = element("tr");
    table.columns.forEach((column, position) => {
      const th = element("th");
      const active = by === position && order !== "model";
      const button = element("button", "fg-sort", `${column.title}${active ? ARROWS[order] : ""}`);
      button.dataset.active = String(active);
      button.title = `Sort by ${column.title}`;
      button.addEventListener("click", () => {
        this.tell(undefined);
        state.tableOrder = { by: column.key, title: column.title, order: by === position ? nextOrder(order) : "asc" };
        this.renderBody();
      });
      const heading = element("div", "fg-heading");
      heading.appendChild(button);
      if (column.declared) {
        const go = element("button", "fg-go");
        go.innerHTML = DECLARATION;
        go.title = "Go to the declaration of this column";
        go.setAttribute("aria-label", `Go to the declaration of ${column.title}`);
        go.addEventListener("click", () => this.goToColumn(column.key));
        heading.appendChild(go);
      }
      th.appendChild(heading);
      headRow.appendChild(th);
    });
    head.appendChild(headRow);
    const body = element("tbody");
    const long = table.columns.map((_, position) => table.rows.some((row) => row.cells[position].length > SHORT_TEXT));
    for (const index of rows) {
      const row = table.rows[index];
      const tr = element("tr");
      row.cells.forEach((cell, position) => {
        const role = table.columns[position].role;
        const td = element("td", role === "id" ? "fg-id-cell" : role === "name" ? "fg-name-cell" : long[position] ? "fg-text fg-long" : "fg-text", cell);
        if (role !== "text" && row.node !== null) {
          td.dataset.node = String(row.node);
          td.title = "Click to open its declaration";
        }
        tr.appendChild(td);
      });
      body.appendChild(tr);
    }
    element_.append(head, body);
    this.columnCells = new Map();
    const { scrollLeft, scrollTop } = this.scroll;
    this.scroll.replaceChildren(element_);
    if (rows.length === 0) {
      const none = element("div", "fg-empty", `No row contains “${state.query.trim()}” in the columns shown.`);
      const clear = element("button", "fg-chip", "Clear search");
      clear.addEventListener("click", () => {
        state.query = this.search.value = "";
        this.renderBody();
      });
      none.appendChild(clear);
      this.scroll.appendChild(none);
    }
    this.holdNames(table, element_);
    this.scroll.scrollTo(scrollLeft, scrollTop);
  }

  /** The ID and the name stay in sight while the other columns scroll sideways. */
  private holdNames(table: ElementTable, shown: HTMLTableElement): void {
    const held = table.columns.findIndex((column) => column.role === "text");
    const count = held < 0 ? table.columns.length : held;
    const widths = [...shown.rows[0].cells].slice(0, count).map((cell) => cell.getBoundingClientRect().width);
    // In a narrow panel they would leave no room for what scrolls.
    if (widths.reduce((total, width) => total + width, 0) > this.scroll.clientWidth * 0.6) return;
    let left = 0;
    widths.forEach((width, position) => {
      for (const row of shown.rows) {
        const cell = row.cells[position];
        cell.classList.add("fg-fixed");
        cell.classList.toggle("fg-last", position === count - 1);
        cell.style.left = `${left}px`;
      }
      left += width;
    });
  }

  /** Whether the table is wider than the panel. */
  scrolls(): boolean {
    return !!this.scroll && this.scroll.scrollWidth > this.scroll.clientWidth;
  }

  private clearHot(): void {
    this.hot.row?.classList.remove("fg-hot-row");
    for (const cell of this.hot.cells) cell.classList.remove("fg-hot-col", "fg-hot-cell");
    this.hot = { cells: [] };
  }

  /** Lights the row and the column under the pointer. */
  private hover(target: Element): void {
    const cell = target.closest<HTMLElement>("td, th");
    const row = cell?.closest<HTMLElement>("tbody tr:not(.fg-band)") ?? undefined;
    const column = cell?.dataset.c !== undefined ? Number(cell.dataset.c) : undefined;
    if (cell === this.hot.cell) return;
    this.clearHot();
    this.hot.cell = cell ?? undefined;
    if (row) {
      row.classList.add("fg-hot-row");
      this.hot.row = row;
    }
    if (column !== undefined) {
      const cells = this.columnCells.get(column) ?? [];
      for (const each of cells) each.classList.add("fg-hot-col");
      this.hot.cells = cells;
      if (cell && cell.tagName === "TD" && row) cell.classList.add("fg-hot-cell");
    }
  }
}
