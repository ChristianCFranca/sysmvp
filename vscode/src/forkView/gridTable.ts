// The Grid View in the fork's view panel: a table, not a drawing (SysML v2 9.2.20.2.5 arranges a
// Grid View's elements and relationships in a rectangular grid and gives it no graphical
// notation). Headers stay in place while the table scrolls; the reader can search, sort, choose
// which relationship kinds to show and keep only the rows and columns without a trace. Hovering a
// cell lights its row and column; clicking a name or a mark opens its declaration. The content
// comes from `buildGrid` (view-renderer); this module only presents it. Its styles are its own,
// injected once, with colours from the design tokens of the drawing's theme.
import {
  markKindOf,
  markText,
  TOKENS,
  isContradicted,
  verdictSign,
  visibleMarks,
  type GridEntry,
  type GridModel,
  type GridSelection,
  type RelationshipMatrix,
  type ElementTable,
  type ThemeName,
} from "../../view-renderer/src/index.ts";

type Order = "model" | "asc" | "desc";

/** What the reader chose for one view; kept while the panel shows other views. */
interface GridState {
  query: string;
  kinds: Set<string> | undefined;
  gapsOnly: boolean;
  /** Matrix rows: by name, or by trace count. Table rows: by a column. */
  rowOrder: { by: "name" | "count" | number; order: Order };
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
.fg-chip { display: inline-flex; align-items: center; gap: 5px; border: 1px solid var(--fg-rule); background: var(--fg-fill); color: var(--fg-text); border-radius: 10px; padding: 1px 8px; font: inherit; font-size: 11.5px; cursor: pointer; line-height: 18px; }
.fg-chip .fg-dot { width: 8px; height: 8px; border-radius: 50%; background: var(--fg-chip); }
.fg-chip .fg-n { color: var(--fg-muted); }
.fg-chip[aria-pressed="false"] { opacity: 0.5; }
.fg-chip[aria-pressed="false"] .fg-dot { background: transparent; box-shadow: inset 0 0 0 1.5px var(--fg-chip); }
.fg-chip.fg-gaps[aria-pressed="true"] { background: var(--fg-gap-fill); color: var(--fg-gap-text); border-color: transparent; }
.fg-chip:disabled { cursor: default; opacity: 0.4; }
.fg-chip:focus-visible { outline: 1px solid var(--vscode-focusBorder); }
.fg-summary { color: var(--fg-muted); font-size: 11.5px; }
.fg-summary .fg-gap-count { color: var(--fg-gap-text); background: var(--fg-gap-fill); border-radius: 3px; padding: 0 5px; }
.fg-scroll { position: relative; flex: 1; min-height: 0; overflow: auto; border: 1px solid var(--fg-rule); border-radius: 4px; background: var(--fg-canvas); }
.fg-empty { padding: 16px; color: var(--fg-muted); }
table.fg-table { border-collapse: separate; border-spacing: 0; font-size: 11.5px; color: var(--fg-text); background: var(--fg-fill); }
.fg-table th, .fg-table td { border-right: 1px solid var(--fg-rule); border-bottom: 1px solid var(--fg-rule); padding: 0; }
.fg-table thead th { position: sticky; top: 0; z-index: 2; background: var(--fg-header-fill); color: var(--fg-header-text); font-weight: 500; border-bottom-color: var(--fg-strong-rule); }
.fg-table tfoot td, .fg-table tfoot th { position: sticky; bottom: 0; z-index: 2; background: var(--fg-header-fill); color: var(--fg-muted); border-top: 1px solid var(--fg-strong-rule); }
.fg-table tbody th, .fg-table tfoot th { position: sticky; left: 0; z-index: 1; background: var(--fg-fill); text-align: left; font-weight: 400; border-right-color: var(--fg-strong-rule); }
.fg-table tfoot th { z-index: 3; background: var(--fg-header-fill); }
.fg-table thead th.fg-corner { left: 0; z-index: 4; vertical-align: bottom; text-align: left; border-right-color: var(--fg-strong-rule); }
.fg-table tbody tr:nth-child(even) td, .fg-table tbody tr:nth-child(even) th { background: var(--fg-stripe); }
.fg-name { display: flex; gap: 8px; align-items: baseline; padding: 5px 10px; white-space: nowrap; max-width: 320px; overflow: hidden; text-overflow: ellipsis; cursor: pointer; border-radius: 3px; }
.fg-name:hover .fg-label { text-decoration: underline; }
.fg-id { font-family: '${TOKENS.font.mono}', monospace; font-size: 11px; color: var(--fg-id-text); }
.fg-label { color: var(--fg-header-text); overflow: hidden; text-overflow: ellipsis; }
.fg-col { width: 38px; min-width: 38px; max-width: 38px; vertical-align: bottom; }
.fg-col .fg-name { writing-mode: vertical-rl; transform: rotate(180deg); max-height: 220px; max-width: none; padding: 8px 0; margin: 0 auto; gap: 6px; display: flex; }
.fg-sort { background: none; border: none; color: var(--fg-muted); font: inherit; font-size: 11px; padding: 6px 10px; cursor: pointer; text-align: left; white-space: nowrap; }
.fg-sort:hover { color: var(--fg-hover-text); }
.fg-sort[data-active="true"] { color: var(--fg-hover-text); }
.fg-count { text-align: center; color: var(--fg-muted); min-width: 38px; }
.fg-cell { text-align: center; height: 28px; min-width: 38px; }
.fg-mark { display: inline-block; margin: 1px; padding: 0 4px; border-radius: 3px; font-size: 10px; font-weight: 600; line-height: 16px; color: var(--fg-chip); border: 1px solid var(--fg-chip); background: color-mix(in srgb, var(--fg-chip) 14%, transparent); cursor: pointer; white-space: nowrap; }
.fg-mark:hover { background: color-mix(in srgb, var(--fg-chip) 28%, transparent); }
.fg-mark.fg-unmet { color: var(--fg-unmet-text); background: var(--fg-unmet-fill); border-color: var(--fg-unmet-fill); }
.fg-mark.fg-unmet:hover { background: var(--fg-unmet-fill); filter: brightness(1.12); }
.fg-summary .fg-unmet-count { color: var(--fg-unmet-text); background: var(--fg-unmet-fill); border-radius: 3px; padding: 0 5px; }
.fg-table .fg-gap, .fg-table tbody tr:nth-child(even) th.fg-gap { background: var(--fg-gap-fill); }
.fg-gap .fg-label, .fg-gap .fg-id, td.fg-count.fg-gap, tfoot td.fg-gap { color: var(--fg-gap-text); }
.fg-table .fg-hot-row td, .fg-table .fg-hot-row th, .fg-table .fg-hot-col { background: var(--fg-cross); }
.fg-table td.fg-hot-cell { background: var(--fg-hover); box-shadow: inset 0 0 0 1px var(--fg-hover-text); }
.fg-table thead th.fg-hot-col .fg-label, .fg-table .fg-hot-row th .fg-label { color: var(--fg-hover-text); font-weight: 600; }
.fg-table.fg-element td { padding: 5px 10px; vertical-align: top; }
.fg-table.fg-element td.fg-text { white-space: pre-wrap; min-width: 16em; max-width: 46em; }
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

  private readonly root: HTMLElement;
  private readonly navigate: (node: number) => void;

  constructor(root: HTMLElement, navigate: (node: number) => void) {
    this.root = root;
    this.navigate = navigate;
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
    root.replaceChildren(this.head, this.bar, this.scroll);
    this.scroll.addEventListener("pointerover", (event) => this.hover(event.target as Element));
    this.scroll.addEventListener("pointerleave", () => this.clearHot());
    this.scroll.addEventListener("click", (event) => {
      const target = (event.target as Element).closest<HTMLElement>("[data-node]");
      const index = target ? Number(target.dataset.node) : NaN;
      if (Number.isInteger(index)) this.navigate(index);
    });
  }

  /** Shows a grid. The same view keeps the reader's search, sort and kinds across edits. */
  show(model: GridModel, key: string): void {
    this.model = model;
    this.key = key;
    const state = this.state();
    if (model.content.layout === "matrix" && state.kinds === undefined) {
      state.kinds = new Set(model.content.kinds.filter((kind) => kind.traceability).map((kind) => kind.key));
    }
    this.search.value = state.query;
    this.renderHead();
    this.renderBody();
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
      state = { query: "", kinds: undefined, gapsOnly: false, rowOrder: { by: "name", order: "model" }, columnOrder: "model" };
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
  }

  private matches(entry: GridEntry, query: string): boolean {
    return entry.text.toLowerCase().includes(query) || entry.keyword.toLowerCase().includes(query);
  }

  private renderMatrix(matrix: RelationshipMatrix): void {
    const state = this.state();
    const kinds = state.kinds ?? new Set<string>();
    const query = state.query.trim().toLowerCase();
    const counts = { rows: new Map<number, number>(), columns: new Map<number, number>() };
    matrix.rows.forEach((_, row) => {
      matrix.columns.forEach((_, column) => {
        const marks = visibleMarks(matrix, row, column, kinds).length;
        counts.rows.set(row, (counts.rows.get(row) ?? 0) + marks);
        counts.columns.set(column, (counts.columns.get(column) ?? 0) + marks);
      });
    });
    const gapRows = matrix.rows.filter((_, row) => (counts.rows.get(row) ?? 0) === 0).length;
    const gapColumns = matrix.columns.filter((_, column) => (counts.columns.get(column) ?? 0) === 0).length;
    const gapsOnly = state.gapsOnly && matrix.complete;

    // Search keeps the matching rows and the matching columns; an axis with no match stays whole.
    const filter = (entries: GridEntry[], count: Map<number, number>) => {
      let kept = entries.map((_, index) => index);
      if (query) {
        const found = kept.filter((index) => this.matches(entries[index], query));
        if (found.length > 0) kept = found;
      }
      if (gapsOnly) kept = kept.filter((index) => (count.get(index) ?? 0) === 0);
      // Without whole axes, an element is listed for its relationships: with all of them
      // hidden, it is not listed.
      if (!matrix.complete) kept = kept.filter((index) => (count.get(index) ?? 0) > 0);
      return kept;
    };
    let rows = filter(matrix.rows, counts.rows);
    let columns = filter(matrix.columns, counts.columns);
    if (gapsOnly) {
      // A gap row keeps every column and a gap column every row, so its emptiness shows.
      if (rows.length === 0) rows = matrix.rows.map((_, index) => index);
      if (columns.length === 0) columns = matrix.columns.map((_, index) => index);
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
    this.shown = { rows, columns, kinds };

    // Bar: search, kinds, gaps, summary.
    const chips = matrix.kinds.map((kind) => {
      const chip = element("button", "fg-chip");
      chip.style.setProperty("--fg-chip", this.chipColor(kind.token));
      chip.setAttribute("aria-pressed", String(kinds.has(kind.key)));
      chip.title = `${kinds.has(kind.key) ? "Hide" : "Show"} ${kind.label} relationships`;
      chip.append(element("span", "fg-dot"), element("span", undefined, kind.label), element("span", "fg-n", String(kind.count)));
      chip.addEventListener("click", () => {
        if (kinds.has(kind.key)) kinds.delete(kind.key);
        else kinds.add(kind.key);
        this.renderBody();
      });
      return chip;
    });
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
      summary.append(" · ", element("span", "fg-gap-count", `untraced: ${gapRows} ${gapRows === 1 ? "row" : "rows"}, ${gapColumns} ${gapColumns === 1 ? "column" : "columns"}`));
    } else if (matrix.complete) summary.append(" · every row and column traced");
    const contradicted = rows.reduce((sum, row) => sum + columns.reduce((inRow, column) => inRow + visibleMarks(matrix, row, column, kinds).filter(isContradicted).length, 0), 0);
    if (contradicted > 0) {
      summary.append(" · ", element("span", "fg-unmet-count", `${contradicted} ${contradicted === 1 ? "claim does" : "claims do"} not hold`));
    }
    this.tools.replaceChildren(...chips, gaps, summary);

    if (matrix.rows.length === 0 && matrix.columns.length === 0) {
      this.scroll.replaceChildren(element("div", "fg-empty", "The view exposes no elements to arrange in a grid."));
      return;
    }

    const table = element("table", "fg-table fg-matrix");
    const head = element("thead");
    const headRow = element("tr");
    const corner = element("th", "fg-corner");
    const sortRows = element("button", "fg-sort", `Rows${state.rowOrder.by === "name" ? ARROWS[state.rowOrder.order] : ""}`);
    sortRows.dataset.active = String(state.rowOrder.by === "name" && state.rowOrder.order !== "model");
    sortRows.title = "Sort rows by ID and name";
    sortRows.addEventListener("click", () => {
      state.rowOrder = { by: "name", order: state.rowOrder.by === "name" ? nextOrder(state.rowOrder.order) : "asc" };
      this.renderBody();
    });
    corner.appendChild(sortRows);
    headRow.appendChild(corner);
    const columnCells = new Map<number, HTMLElement[]>();
    const cellsOf = (column: number) => {
      let list = columnCells.get(column);
      if (!list) columnCells.set(column, (list = []));
      return list;
    };
    for (const column of columns) {
      const entry = matrix.columns[column];
      const th = element("th", "fg-col");
      th.dataset.c = String(column);
      if (matrix.complete && (counts.columns.get(column) ?? 0) === 0) th.classList.add("fg-gap");
      th.appendChild(this.nameBlock(entry));
      cellsOf(column).push(th);
      headRow.appendChild(th);
    }
    const countHead = element("th", "fg-count");
    const sortCount = element("button", "fg-sort", `Traces${state.rowOrder.by === "count" ? ARROWS[state.rowOrder.order] : ""}`);
    sortCount.dataset.active = String(state.rowOrder.by === "count" && state.rowOrder.order !== "model");
    sortCount.title = "Sort rows by their number of traces";
    sortCount.addEventListener("click", () => {
      state.rowOrder = { by: "count", order: state.rowOrder.by === "count" ? nextOrder(state.rowOrder.order) : "asc" };
      this.renderBody();
    });
    countHead.appendChild(sortCount);
    headRow.appendChild(countHead);
    head.appendChild(headRow);

    const body = element("tbody");
    for (const row of rows) {
      const entry = matrix.rows[row];
      const tr = element("tr");
      tr.dataset.r = String(row);
      const th = element("th");
      const gap = matrix.complete && (counts.rows.get(row) ?? 0) === 0;
      if (gap) th.classList.add("fg-gap");
      th.appendChild(this.nameBlock(entry));
      tr.appendChild(th);
      for (const column of columns) {
        const td = element("td", "fg-cell");
        td.dataset.c = String(column);
        for (const mark of visibleMarks(matrix, row, column, kinds)) {
          const kind = markKindOf(mark.kind);
          const span = element("span", isContradicted(mark) ? "fg-mark fg-unmet" : "fg-mark", `${mark.forward ? "→" : "←"}${kind.short}${verdictSign(mark)}`);
          span.style.setProperty("--fg-chip", this.chipColor(kind.token));
          span.dataset.node = String(mark.origin);
          const [from, to] = mark.forward ? [entry, matrix.columns[column]] : [matrix.columns[column], entry];
          const reasons = (mark.satisfaction?.reasons ?? []).map((reason) => `\n  ${reason}`).join("");
          span.title = `${from.text}  «${kind.label}»  ${to.text}${reasons}\n${markText(mark)} · click to open its declaration`;
          td.appendChild(span);
        }
        cellsOf(column).push(td);
        tr.appendChild(td);
      }
      const count = element("td", "fg-count", String(counts.rows.get(row) ?? 0));
      if (gap) count.classList.add("fg-gap");
      tr.appendChild(count);
      body.appendChild(tr);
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
    let total = 0;
    for (const column of columns) {
      const value = counts.columns.get(column) ?? 0;
      total += rows.reduce((sum, row) => sum + visibleMarks(matrix, row, column, kinds).length, 0);
      const td = element("td", "fg-count", String(value));
      td.dataset.c = String(column);
      if (matrix.complete && value === 0) td.classList.add("fg-gap");
      cellsOf(column).push(td);
      footRow.appendChild(td);
    }
    footRow.appendChild(element("td", "fg-count", String(total)));
    foot.appendChild(footRow);
    table.append(head, body, foot);
    this.columnCells = columnCells;
    this.scroll.replaceChildren(table);
  }

  private columnCells = new Map<number, HTMLElement[]>();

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
    const { by, order } = state.rowOrder;
    if (typeof by === "number" && order !== "model") {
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
        state.rowOrder = { by: position, order: by === position ? nextOrder(order) : "asc" };
        this.renderBody();
      });
      th.appendChild(button);
      headRow.appendChild(th);
    });
    head.appendChild(headRow);
    const body = element("tbody");
    for (const index of rows) {
      const row = table.rows[index];
      const tr = element("tr");
      row.cells.forEach((cell, position) => {
        const role = table.columns[position].role;
        const td = element("td", role === "id" ? "fg-id-cell" : role === "name" ? "fg-name-cell" : "fg-text", cell);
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
    this.scroll.replaceChildren(element_);
  }

  private clearHot(): void {
    this.hot.row?.classList.remove("fg-hot-row");
    for (const cell of this.hot.cells) cell.classList.remove("fg-hot-col", "fg-hot-cell");
    this.hot = { cells: [] };
  }

  /** Lights the row and the column under the pointer. */
  private hover(target: Element): void {
    const cell = target.closest<HTMLElement>("td, th");
    const row = cell?.closest<HTMLElement>("tbody tr") ?? undefined;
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
