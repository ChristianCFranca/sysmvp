// The Columns window of a table: the columns it has on the left, those it could have on the right,
// and the text that declares them behind a tab. The table on screen follows every choice at once;
// the model changes only with Apply, in one edit. What can be chosen and what is written come from
// the server; `columnsModel` keeps the choice, and this module only presents it.
import { DOC_COLUMN, type ElementTable } from "../../view-renderer/src/index.ts";
import type { SourceRef } from "../generated/table-columns/SourceRef";
import type { TableColumnProblem } from "../generated/table-columns/TableColumnProblem";
import type { TableColumnsScope } from "../generated/table-columns/TableColumnsScope";
import type { TableColumnsText } from "../generated/table-columns/TableColumnsText";
import {
  addOption,
  choice,
  describeChanges,
  diffLines,
  filled,
  isChanged,
  isChosen,
  moveColumn,
  openDraft,
  optionDescription,
  optionGroups,
  optionShowing,
  optionTitle,
  putBack,
  rebase,
  removeColumn,
  type ColumnsDraft,
  type DraftColumn,
} from "./columnsModel";
import type { ForkViewHostMessage, ForkViewWebviewMessage } from "./forkViewProtocol";
import type { TableOrder } from "./gridTable.ts";

/** With more columns than this, the window says so when they do not fit side by side. */
const MANY_COLUMNS = 7;
/** An edit is worked out this long after the last change, in milliseconds. */
const PREVIEW_DELAY = 80;

export interface ColumnsWindowHost {
  post(message: ForkViewWebviewMessage): void;
  /** Shows `table` in place of the one of the model; `undefined` goes back to that one. */
  preview(table: ElementTable | undefined): void;
  order(): TableOrder;
  setOrder(order: TableOrder): void;
  /** Whether the table is wider than the panel. */
  scrolls(): boolean;
  /** Says in one line, above the table, what happened to it. */
  tell(text: string | undefined): void;
}

/** What the window keeps of one table while it is open, also while another view is on screen. */
interface Session {
  handle: string;
  draft: ColumnsDraft | undefined;
  /** The order of the rows when the window opened: Cancel gives it back. */
  order: TableOrder;
  tab: "columns" | "sysml";
  query: string;
  /** The person was asked whether to drop the changes. */
  asking: boolean;
  /** The syntax error that keeps the columns from being edited. */
  blocked: SourceRef | undefined;
  /** Why the server gave no answer, or did not write. */
  error: string | undefined;
  problems: TableColumnProblem[];
  text: TableColumnsText | undefined;
  /** The cells of the Doc column beside the chosen ones: `null` without that column, `undefined`
   * before the server says. */
  docCells: Array<string | null> | null | undefined;
  /** The column whose line the SysML tab shows. */
  sought: string | undefined;
  applying: boolean;
}

const icon = (path: string) => `<svg viewBox="0 0 16 16" width="15" height="15" aria-hidden="true"><path d="${path}" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/></svg>`;
const ICONS = {
  go: icon("M6 3 2 8l4 5M10 3l4 5-4 5"),
  grip: icon("M3 5h10M3 8h10M3 11h10"),
  lock: icon("M4 7h8v6H4zM6 7V5a2 2 0 0 1 4 0v2"),
  up: icon("m4 10 4-4 4 4"),
  down: icon("m4 6 4 4 4-4"),
  remove: icon("m4 4 8 8M12 4l-8 8"),
};

function element<K extends keyof HTMLElementTagNameMap>(tag: K, className?: string, ...content: Array<Node | string>): HTMLElementTagNameMap[K] {
  const created = document.createElement(tag);
  if (className) created.className = className;
  created.append(...content);
  return created;
}

function button(className: string, label: string, click: () => void): HTMLButtonElement {
  const created = element("button", className, label);
  created.type = "button";
  created.addEventListener("click", click);
  return created;
}

function iconButton(svg: string, label: string, title: string, click: () => void): HTMLButtonElement {
  const created = button("fc-icon", "", click);
  created.innerHTML = svg;
  created.title = title;
  created.setAttribute("aria-label", label);
  return created;
}

const listed = (names: string[]) => (names.length < 2 ? names.join("") : `${names.slice(0, -1).join(", ")} and ${names.at(-1)}`);
const fileName = (uri: string) => decodeURIComponent(uri.split("/").at(-1) ?? uri);

/** The cells of the Doc column: those the server gave for the choice, or those of the table. */
function docsShown({ columns, rows }: ElementTable, docCells: Session["docCells"]): Array<string | null> | null {
  if (docCells !== undefined) return docCells;
  const position = columns.findIndex(({ key }) => key === DOC_COLUMN.key);
  return position < 0 ? null : rows.map((row) => row.cells[position]);
}

/** The table with the chosen columns: the cells the model gave for each. */
export function previewTable(table: ElementTable, draft: ColumnsDraft, docCells: Session["docCells"]): ElementTable {
  const own = table.columns.map((column, position) => ({ column, cells: table.rows.map((row) => row.cells[position]) }));
  const written = (cells: ReadonlyArray<string | null>) => table.rows.map((_, row) => cells[row] ?? "");
  const docs = docsShown(table, docCells);
  const shown = [
    ...own.filter(({ column }) => !column.declared && column.key !== DOC_COLUMN.key),
    ...(docs ? [{ column: DOC_COLUMN, cells: written(docs) }] : []),
    ...draft.columns.map(({ key, title, option }) => ({
      column: { key, title, role: "text" as const, declared: true },
      cells: own.find(({ column }) => column.key === key)?.cells ?? written(draft.document.options.find(({ id }) => id === option)?.cells ?? []),
    })),
  ];
  return {
    layout: "table",
    columns: shown.map(({ column }) => column),
    rows: table.rows.map(({ node }, row) => ({ node, cells: shown.map(({ cells }) => cells[row]) })),
  };
}

export class ColumnsWindow {
  private readonly root: HTMLElement;
  private readonly toggleButton: HTMLButtonElement;
  private readonly host: ColumnsWindowHost;
  /** The table on screen, as the model has it. */
  private table: { handle: string; name: string; table: ElementTable } | undefined;
  private session: Session | undefined;
  /** Unfinished changes of other tables, by handle. */
  private readonly left = new Map<string, Session>();
  private ticket = 0;
  private timer: ReturnType<typeof setTimeout> | undefined;
  private dragged: string | undefined;
  /** Rows of the list on the left, to update while a title is being typed. */
  private rows = new Map<string, { row: HTMLElement; input: HTMLInputElement; message: HTMLElement }>();
  private footer: HTMLElement | undefined;

  constructor(root: HTMLElement, toggleButton: HTMLButtonElement, host: ColumnsWindowHost) {
    this.root = root;
    this.toggleButton = toggleButton;
    this.host = host;
    toggleButton.addEventListener("click", () => (this.session ? this.askToClose() : this.open()));
  }

  /** The table on screen, drawn from a new state of the model; `undefined` when the view on
   * screen has no columns to choose. */
  show(table: { handle: string; name: string; table: ElementTable } | undefined): void {
    const same = this.table !== undefined && this.table.handle === table?.handle;
    this.table = table;
    this.toggleButton.hidden = !table;
    if (!same) {
      if (this.session?.draft && isChanged(this.session.draft)) this.left.set(this.session.handle, this.session);
      this.session = table && this.left.get(table.handle);
      if (table) this.left.delete(table.handle);
    }
    if (this.session) {
      this.session.applying = false;
      this.host.post({ type: "columns", handle: this.session.handle });
    }
    this.render();
    this.showPreview();
  }

  receive(message: Extract<ForkViewHostMessage, { type: "columns" | "columnsEdit" }>): void {
    const session = this.session;
    if (!session) return;
    if (message.type === "columns") {
      if (message.handle !== session.handle) return;
      this.receiveColumns(session, message.answer);
    } else {
      if (message.ticket !== this.ticket) return;
      this.receiveEdit(session, message.answer);
    }
  }

  /** Goes to where the column of the table on screen is written, or will be. */
  goToColumn(key: string): void {
    const draft = this.session?.draft;
    if (draft) return this.goTo(draft.columns.find((column) => column.key === key));
    const index = this.table?.table.columns.filter((column) => column.declared).findIndex((column) => column.key === key) ?? -1;
    if (index >= 0) this.host.post({ type: "goToColumn", index });
  }

  /** Escape: closes the window, after asking when there are changes. */
  escape(): boolean {
    if (!this.session) return false;
    if (this.session.asking) {
      this.session.asking = false;
      this.render();
    } else this.askToClose();
    return true;
  }

  private open(): void {
    if (!this.table) return;
    this.host.tell(undefined);
    this.session = {
      handle: this.table.handle,
      draft: undefined,
      order: this.host.order(),
      tab: "columns",
      query: "",
      asking: false,
      blocked: undefined,
      error: undefined,
      problems: [],
      text: undefined,
      docCells: undefined,
      sought: undefined,
      applying: false,
    };
    this.host.post({ type: "columns", handle: this.table.handle });
    this.render();
  }

  private askToClose(): void {
    if (!this.session) return;
    if (this.session.draft && isChanged(this.session.draft) && !this.session.blocked) {
      this.session.asking = true;
      this.render();
      return;
    }
    this.cancel();
  }

  private cancel(): void {
    if (this.session) this.host.setOrder(this.session.order);
    this.close();
    this.host.preview(undefined);
    this.host.tell(undefined);
    this.toggleButton.focus();
  }

  private close(): void {
    clearTimeout(this.timer);
    this.ticket += 1;
    this.session = undefined;
    this.render();
  }

  private receiveColumns(session: Session, answer: Extract<ForkViewHostMessage, { type: "columns" }>["answer"]): void {
    if ("error" in answer) {
      session.error = answer.error;
      return this.render();
    }
    session.error = undefined;
    if (answer.result.state === "syntax-error") {
      session.blocked = answer.result.at;
      return this.render();
    }
    session.blocked = undefined;
    const document = answer.result.columns;
    if (!session.draft) session.draft = openDraft(document);
    else {
      const { draft, joined } = rebase(session.draft, document);
      session.draft = draft;
      if (joined.length > 0) {
        this.host.tell(`${listed(joined.map((title) => `“${title}”`))} ${joined.length === 1 ? "was" : "were"} written in the editor and joined this list. Your changes here are kept.`);
      }
    }
    this.changed(0);
  }

  private receiveEdit(session: Session, answer: Extract<ForkViewHostMessage, { type: "columnsEdit" }>["answer"]): void {
    session.applying = false;
    if ("error" in answer) {
      session.error = answer.error;
      return this.renderState();
    }
    const { docCells, edit } = answer.result;
    session.error = undefined;
    const before = JSON.stringify(session.docCells);
    session.docCells = docCells;
    session.problems = edit.state === "problems" ? edit.problems : [];
    if (edit.state !== "problems") session.text = edit.text;
    if (edit.state === "applied") return this.applied(session);
    this.showPreview();
    // The Doc column shows what the chosen ones do not.
    if (session.tab === "sysml" || JSON.stringify(docCells) !== before) this.render();
    else this.renderState();
  }

  /** The model has the columns now, under their titles: the table keeps showing them, in the order
   * its rows have, until it is drawn from the new model. */
  private applied(session: Session): void {
    const order = this.host.order();
    const column = session.draft?.columns.find(({ key }) => key === order.by);
    if (column) this.host.setOrder({ ...order, by: `view:${column.title}`, title: column.title });
    if (this.table && session.draft) {
      const columns = session.draft.columns.map((column) => ({ ...column, key: `view:${column.title}` }));
      const shown = previewTable(this.table.table, session.draft, session.docCells);
      const first = shown.columns.length - columns.length;
      this.host.preview({ ...shown, columns: shown.columns.map((column, position) => (position < first ? column : { ...column, key: columns[position - first].key })) });
    }
    this.close();
  }

  /** After a change of the choice: the table follows it, and the server works out the text. */
  private changed(delay = PREVIEW_DELAY): void {
    this.showPreview();
    this.render();
    this.request(delay);
  }

  private request(delay: number): void {
    clearTimeout(this.timer);
    this.ticket += 1;
    this.timer = setTimeout(() => this.postEdit(false), delay);
  }

  private postEdit(apply: boolean): void {
    const draft = this.session?.draft;
    if (!draft) return;
    clearTimeout(this.timer);
    this.ticket += 1;
    this.host.post({ type: "columnsEdit", ticket: this.ticket, scope: draft.scope, columns: choice(draft), apply });
  }

  private apply(): void {
    if (!this.session) return;
    this.session.applying = true;
    this.postEdit(true);
    this.renderState();
  }

  private showPreview(): void {
    const draft = this.session?.draft;
    if (!this.table || !draft) return;
    this.host.preview(isChanged(draft) ? previewTable(this.table.table, draft, this.session!.docCells) : undefined);
  }

  private edit(change: (draft: ColumnsDraft) => void): void {
    if (!this.session?.draft) return;
    this.host.tell(undefined);
    this.session.asking = false;
    change(this.session.draft);
    this.changed();
  }

  /** Whether the columns change where they are written, and not in a copy. */
  private inPlace(draft: ColumnsDraft): boolean {
    return draft.scope === "rendering" || draft.document.home.rendering === null;
  }

  private goTo(column: DraftColumn | undefined): void {
    const session = this.session;
    if (!session?.draft || !column) return;
    if (column.declared !== undefined) {
      this.host.post({ type: "openSource", source: session.draft.document.declared[column.declared].source });
      return;
    }
    // Not written yet: the line that will be.
    session.tab = "sysml";
    session.sought = column.key;
    this.render();
  }

  private render(): void {
    const session = this.session;
    this.toggleButton.setAttribute("aria-expanded", String(!!session));
    this.toggleButton.classList.toggle("fv-on", !!session);
    this.root.hidden = !session;
    this.rows.clear();
    this.footer = undefined;
    if (!session || !this.table) {
      this.root.replaceChildren();
      return;
    }
    const focused = this.root.contains(document.activeElement) ? (document.activeElement as HTMLElement).dataset.focus : undefined;
    const scrolled = new Map([...this.root.querySelectorAll<HTMLElement>("[data-scroll]")].map((list) => [list.dataset.scroll, list.scrollTop]));
    const footer = element("div", "fc-footer");
    this.footer = footer;
    if (session.blocked) this.root.replaceChildren(this.header(session), this.blocked(session.blocked), footer);
    else if (!session.draft) this.root.replaceChildren(this.header(session), element("div", "fc-message", session.error ?? "Reading the columns…"), footer);
    else {
      const share = this.share(session.draft);
      const body = session.tab === "sysml" ? this.diff(session, session.draft) : this.lists(session, session.draft);
      this.root.replaceChildren(this.header(session), ...(share ? [share] : []), body, footer);
    }
    this.renderState();
    for (const list of this.root.querySelectorAll<HTMLElement>("[data-scroll]")) list.scrollTop = scrolled.get(list.dataset.scroll) ?? 0;
    if (session.tab === "sysml" && session.sought !== undefined) this.root.querySelector(".fc-sought")?.scrollIntoView({ block: "nearest" });
    // The question about dropping the changes has taken the focus to its answer.
    if (focused && !session.asking) this.focus(focused);
  }

  private focus(name: string): void {
    const found = this.root.querySelector<HTMLButtonElement | HTMLInputElement>(`[data-focus="${CSS.escape(name)}"]`);
    if (found && !found.disabled) return found.focus();
    // A column at an end of the list has no further to go: its title takes the focus.
    const [, key] = name.split(/^(?:up|down) /);
    if (key) this.root.querySelector<HTMLElement>(`[data-focus="${CSS.escape(`title ${key}`)}"]`)?.focus();
  }

  private header(session: Session): HTMLElement {
    const home = session.draft?.document.home;
    const header = element("div", "fc-header", element("b", undefined, "Columns"));
    header.append(element("span", "fc-of", home?.rendering ?? `of ${this.table!.name}`));
    if (session.blocked || !home) return header;
    header.append(button("fc-link", "Go to declaration", () => this.host.post({ type: "openSource", source: home.source })));
    const tabs = element("div", "fc-tabs");
    for (const [tab, label] of [["columns", "Columns"], ["sysml", "SysML"]] as const) {
      const choose = button("", label, () => {
        session.tab = tab;
        session.sought = undefined;
        this.render();
      });
      choose.setAttribute("aria-pressed", String(session.tab === tab));
      choose.dataset.focus = `tab ${tab}`;
      tabs.append(choose);
    }
    header.append(tabs);
    return header;
  }

  private blocked(at: SourceRef): HTMLElement {
    const line = at.range[0] + 1;
    return element(
      "div",
      "fc-message",
      element("p", undefined, `Line ${line} of ${fileName(at.uri)} has a syntax error. Fix it to edit the columns here. Until then the table can miss part of the model.`),
      button("fc-button fc-primary", `Go to line ${line}`, () => this.host.post({ type: "openSource", source: at })),
    );
  }

  /** Who else shows these columns, and whether they change too. */
  private share(draft: ColumnsDraft): HTMLElement | undefined {
    const { rendering, library, sharedBy, scopes } = draft.document.home;
    if (rendering === null) return undefined;
    if (library !== null) return element("div", "fc-share", `${rendering} belongs to the library ${library}, which is read-only. Your changes go into this view.`);
    if (!scopes.includes("rendering")) return element("div", "fc-share", `${rendering} takes columns from another rendering. Your changes go into this view.`);
    if (scopes.length < 2) return undefined;
    const share = element("div", "fc-share", element("span", undefined, `${listed(sharedBy)} also ${sharedBy.length === 1 ? "uses" : "use"} ${rendering}.`));
    const labels: Record<TableColumnsScope, string> = {
      view: "Change only this view",
      rendering: sharedBy.length === 1 ? "Change both views" : `Change all ${sharedBy.length + 1}`,
    };
    for (const scope of scopes) {
      const radio = element("input");
      radio.type = "radio";
      radio.name = "fc-scope";
      radio.checked = draft.scope === scope;
      radio.dataset.focus = `scope ${scope}`;
      radio.addEventListener("change", () => this.edit((draft) => (draft.scope = scope)));
      share.append(element("label", undefined, radio, labels[scope]));
    }
    return share;
  }

  private lists(session: Session, draft: ColumnsDraft): HTMLElement {
    return element("div", "fc-lists", this.chosen(session, draft), this.available(session, draft));
  }

  private chosen(session: Session, draft: ColumnsDraft): HTMLElement {
    const fixed = this.fixedColumns(session);
    const inPlace = this.inPlace(draft);
    const removable = (column: DraftColumn) => column.declared === undefined || !inPlace || !draft.document.declared[column.declared].referenced;
    const removeAll = button("fc-link", "Remove all", () =>
      this.edit((draft) => {
        for (const column of [...draft.columns].reverse()) if (removable(column)) removeColumn(draft, column.key);
      }));
    removeAll.disabled = !draft.columns.some(removable);
    const heading = element("h3", undefined, "In the table ", element("span", undefined, String(fixed.length + draft.columns.length)), removeAll);
    const list = element("ul", "fc-list");
    list.dataset.scroll = "chosen";
    for (const title of fixed) {
      const lock = element("span", "fc-grip");
      lock.innerHTML = ICONS.lock;
      const name = element("span", "fc-fixed", title);
      const same = title === DOC_COLUMN.title ? optionShowing(draft, docsShown(this.table!.table, session.docCells) ?? []) : undefined;
      if (same) name.append(element("span", "fc-note", `leaves if you add ${optionTitle(same)}, which shows all of it`));
      list.append(element("li", "fc-row", lock, name));
    }
    draft.columns.forEach((column, index) => list.append(this.chosenRow(draft, column, index, removable(column))));
    if (draft.columns.length === 0) list.append(element("li", "fc-row fc-note", `No columns of your own. The table keeps ${listed(fixed)}.`));
    list.addEventListener("dragover", (event) => {
      if (!this.dragged) return;
      event.preventDefault();
      list.querySelectorAll(".fc-over").forEach((row) => row.classList.remove("fc-over"));
      (event.target as Element).closest("[data-column]")?.classList.add("fc-over");
    });
    list.addEventListener("drop", (event) => {
      const dragged = this.dragged;
      if (!dragged) return;
      event.preventDefault();
      this.dragged = undefined;
      const over = (event.target as Element).closest<HTMLElement>("[data-column]")?.dataset.column;
      this.edit((draft) => {
        const to = draft.columns.findIndex((column) => column.key === over);
        moveColumn(draft, dragged, to < 0 ? draft.columns.length : to);
      });
    });
    return element("div", undefined, heading, list);
  }

  /** The columns that no choice takes away or moves. */
  private fixedColumns(session: Session): string[] {
    const { table } = this.table!;
    const own = table.columns.filter((column) => !column.declared && column.key !== DOC_COLUMN.key).map((column) => column.title);
    return docsShown(table, session.docCells) ? [...own, DOC_COLUMN.title] : own;
  }

  private chosenRow(draft: ColumnsDraft, column: DraftColumn, index: number, removable: boolean): HTMLElement {
    const { key, title } = column;
    const row = element("li", "fc-row");
    row.dataset.column = key;
    const grip = element("span", "fc-grip fc-move");
    grip.innerHTML = ICONS.grip;
    grip.title = "Drag to reorder";
    grip.draggable = true;
    grip.addEventListener("dragstart", (event) => {
      this.dragged = key;
      event.dataTransfer?.setData("text/plain", title);
      event.dataTransfer?.setDragImage(row, 10, 10);
      row.classList.add("fc-dragged");
    });
    grip.addEventListener("dragend", () => {
      this.dragged = undefined;
      this.render();
    });
    const input = element("input");
    input.type = "text";
    input.value = title;
    input.spellcheck = false;
    input.dataset.focus = `title ${key}`;
    input.setAttribute("aria-label", `Title of the column ${title}`);
    const declared = column.declared === undefined ? undefined : draft.document.declared[column.declared];
    input.disabled = declared !== undefined && (!declared.named || (declared.referenced && this.inPlace(draft)));
    input.addEventListener("input", () => {
      const typed = input.value.trim();
      if (!typed) return;
      column.title = typed;
      this.showPreview();
      this.renderState();
      this.request(PREVIEW_DELAY);
    });
    // Left empty, the title is the last one that was there.
    input.addEventListener("change", () => (input.value = column.title));
    const move = (label: string, icon: string, to: number, possible: boolean) => {
      const created = iconButton(icon, `Move ${title} ${label}`, `Move ${label}`, () => this.edit((draft) => moveColumn(draft, key, to)));
      created.dataset.focus = `${label} ${key}`;
      created.disabled = !possible;
      return created;
    };
    const remove = iconButton(ICONS.remove, `Remove ${title}`, "Remove", () => this.edit((draft) => removeColumn(draft, key)));
    remove.disabled = !removable;
    const message = element("div", "fc-problem");
    row.append(
      grip,
      input,
      move("up", ICONS.up, index - 1, index > 0),
      move("down", ICONS.down, index + 2, index < draft.columns.length - 1),
      iconButton(ICONS.go, `Go to the declaration of ${title}`, "Go to declaration", () => this.goTo(column)),
      remove,
      message,
    );
    this.rows.set(key, { row, input, message });
    return row;
  }

  /** What there is to know about a column that nothing keeps from being written. */
  private remark(draft: ColumnsDraft, column: DraftColumn): { text: string; warning: boolean } | undefined {
    const declared = column.declared === undefined ? undefined : draft.document.declared[column.declared];
    if (declared && declared.notFound.length > 0) return { text: `Not found: ${declared.notFound.join(", ")}. The column stays as you wrote it.`, warning: true };
    if (declared?.referenced && this.inPlace(draft)) return { text: "Something else in the model refers to this column, so it can only be moved here.", warning: false };
    if (column.option === undefined) return { text: "Written by hand. You can move, rename or remove it; its content stays as it is.", warning: false };
    const option = draft.document.options.find(({ id }) => id === column.option);
    if (option && filled(option.cells) === 0) return { text: "Empty in every row.", warning: true };
    return undefined;
  }

  private available(session: Session, draft: ColumnsDraft): HTMLElement {
    const search = element("input", "fc-search");
    search.type = "search";
    search.placeholder = "Find a column";
    search.setAttribute("aria-label", "Find a column");
    search.value = session.query;
    search.dataset.focus = "search";
    const list = element("div", "fc-list");
    list.dataset.scroll = "available";
    const fill = () => list.replaceChildren(...this.options(session, draft));
    search.addEventListener("input", () => {
      session.query = search.value;
      fill();
    });
    fill();
    return element("div", undefined, element("h3", undefined, "Available"), search, list);
  }

  private options(session: Session, draft: ColumnsDraft): HTMLElement[] {
    const content: HTMLElement[] = [];
    // What the list below cannot make again comes back from here.
    const removed = draft.removed.filter(({ column }) => column.option === undefined);
    if (removed.length > 0) {
      content.push(element("div", "fc-group", "Removed just now"));
      for (const { column } of removed) {
        content.push(element("div", "fc-option", element("span", "fc-about", `${column.title}, written by hand`), button("fc-link", "Put back", () => this.edit((draft) => putBack(draft, column.key)))));
      }
    }
    const rows = this.table!.table.rows.length;
    const groups = optionGroups(draft.document, session.query);
    for (const { title, options } of groups) {
      const group = element("div", "fc-group", element("span", undefined, title));
      if (options.length > 2) {
        const all = options.every(({ id }) => isChosen(draft, id));
        const toggle = button("fc-link", all ? "None" : `All ${options.length}`, () =>
          this.edit((draft) => {
            for (const { id } of options) this.choose(draft, id, !all);
          }));
        toggle.dataset.focus = `all ${title}`;
        group.append(toggle);
      }
      content.push(group);
      for (const option of options) {
        const box = element("input");
        box.type = "checkbox";
        box.checked = isChosen(draft, option.id);
        box.dataset.focus = `option ${option.id}`;
        box.addEventListener("change", () => this.edit((draft) => this.choose(draft, option.id, box.checked)));
        const count = element("span", "fc-count", `${filled(option.cells)} of ${rows}`);
        count.title = "Rows with a value";
        count.classList.toggle("fc-none", filled(option.cells) === 0);
        content.push(element("label", "fc-option", box, element("span", undefined, optionTitle(option)), element("span", "fc-about", optionDescription(option)), count));
      }
    }
    if (groups.length === 0) content.push(element("div", "fc-group", session.query.trim() ? `Nothing called “${session.query.trim()}” in these elements.` : "The elements of the table have nothing more to show."));
    return content;
  }

  private choose(draft: ColumnsDraft, id: string, chosen: boolean): void {
    if (chosen) return addOption(draft, id);
    for (const column of draft.columns.filter((column) => column.option === id)) {
      if (column.declared === undefined || !this.inPlace(draft) || !draft.document.declared[column.declared].referenced) removeColumn(draft, column.key);
    }
  }

  private diff(session: Session, draft: ColumnsDraft): HTMLElement {
    const shown = element("div", "fc-diff");
    shown.tabIndex = 0;
    shown.dataset.scroll = "diff";
    if (!session.text) return shown;
    const sought = draft.columns.findIndex((column) => column.key === session.sought);
    const line = sought < 0 ? undefined : session.text.columnLines[sought];
    for (const { kind, text, line: at } of diffLines(session.text.before, session.text.after)) {
      const row = element("div", `fc-${kind}`, `${kind === "added" ? "+" : kind === "removed" ? "−" : " "} ${text}`);
      row.classList.toggle("fc-sought", at !== undefined && at === line);
      shown.append(row);
    }
    return shown;
  }

  /** What changes with every key typed in a title: the messages and the buttons at the bottom. */
  private renderState(): void {
    const session = this.session;
    const footer = this.footer;
    if (!session || !footer) return;
    const draft = session.draft;
    if (draft) {
      draft.columns.forEach((column, index) => {
        const shown = this.rows.get(column.key);
        if (!shown) return;
        const problem = session.problems.find((candidate) => candidate.column === index);
        const remark = problem ? undefined : this.remark(draft, column);
        shown.row.classList.toggle("fc-bad", !!problem);
        shown.input.setAttribute("aria-invalid", String(!!problem));
        shown.message.classList.toggle("fc-warning", !!remark?.warning);
        shown.message.textContent = problem?.message ?? remark?.text ?? "";
        shown.message.hidden = !problem && !remark;
      });
    }
    if (!draft || session.blocked) {
      footer.replaceChildren(element("span", "fc-state"), button("fc-button", "Close", () => this.askToClose()));
      return;
    }
    const changes = describeChanges(draft);
    if (session.asking) {
      const discard = button("fc-button fc-primary", "Discard", () => this.cancel());
      footer.replaceChildren(
        element("span", "fc-state", `Discard your changes (${changes})?`),
        button("fc-button", "Keep editing", () => {
          session.asking = false;
          this.renderState();
        }),
        discard,
      );
      discard.focus();
      return;
    }
    const many = draft.columns.length > MANY_COLUMNS && this.host.scrolls() ? `${draft.columns.length} columns: the table scrolls sideways.` : "";
    const said = session.error ?? (session.problems.length > 0 ? "Fix the title to apply." : changes ? `${changes[0].toUpperCase()}${changes.slice(1)}. ${many}` : many || "No changes.");
    const state = element("span", "fc-state", said);
    state.classList.toggle("fc-bad", session.error !== undefined || session.problems.length > 0);
    const apply = button("fc-button fc-primary", "Apply", () => this.apply());
    apply.disabled = !changes || session.problems.length > 0 || session.applying;
    apply.dataset.focus = "apply";
    const cancel = button("fc-button", changes ? "Cancel" : "Close", () => this.cancel());
    cancel.dataset.focus = "cancel";
    footer.replaceChildren(state, cancel, apply);
  }
}
