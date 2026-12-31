// What a person has chosen in the Columns window, before and after it is written: which columns the
// table is to have, in which order and under which titles. Kept free of the DOM and of the `vscode`
// module. The server says what can be chosen, whether a title can be used and what text declares
// the choice; this module only keeps the choice, and keeps it across edits of the model.
import type { TableColumnChoice } from "../generated/table-columns/TableColumnChoice";
import type { TableColumnOption } from "../generated/table-columns/TableColumnOption";
import type { TableColumnsDocument } from "../generated/table-columns/TableColumnsDocument";
import type { TableColumnsScope } from "../generated/table-columns/TableColumnsScope";

export interface DraftColumn {
  /** Which column it is, whatever its title and place: `view:<title in the model>`, as the table
   * calls it, or `option:<id>` for one that the model does not declare yet. */
  key: string;
  title: string;
  /** The place in `declared` of a column the model has. */
  declared: number | undefined;
  /** The `id` of the option it is; `undefined` for a column written in another way. */
  option: string | undefined;
}

export interface ColumnsDraft {
  document: TableColumnsDocument;
  columns: DraftColumn[];
  /** Columns taken off the table, the last one last, with the place each had: choosing one again
   * brings it back as it was. */
  removed: Array<{ column: DraftColumn; index: number }>;
  scope: TableColumnsScope;
}

export function openDraft(document: TableColumnsDocument): ColumnsDraft {
  return { document, columns: declaredColumns(document), removed: [], scope: document.home.scopes[0] };
}

/** The columns as the model declares them. */
export function declaredColumns(document: TableColumnsDocument): DraftColumn[] {
  return document.declared.map((column, declared) => ({
    key: `view:${column.title}`,
    title: column.title,
    declared,
    option: column.option ?? undefined,
  }));
}

/** The title a column of an option starts with. */
export function optionTitle(option: TableColumnOption): string {
  switch (option.kind) {
    case "case-subject":
    case "requirement-subject":
      return "Subject";
    case "case-actors":
    case "requirement-actors":
      return "Actors";
    case "case-objective":
      return "Objective text";
    case "requirement-stakeholders":
      return "Stakeholders";
    case "requirement-concerns":
      return "Concerns";
    case "attribute":
      return option.feature;
    case "metadata":
      return option.feature === "text" ? option.of ?? option.feature : `${option.of ?? ""} ${option.feature}`.trim();
  }
}

/** What an option shows, in a few words; empty when its title says it. */
export function optionDescription(option: TableColumnOption): string {
  switch (option.kind) {
    case "case-subject":
      return "what the case is about";
    case "requirement-subject":
      return "what the requirement is about";
    case "case-actors":
    case "requirement-actors":
      return "who takes part";
    case "case-objective":
      return "the doc of the objective";
    case "requirement-stakeholders":
      return "who has a stake in it";
    case "requirement-concerns":
      return "the concerns it frames";
    case "attribute":
      return "";
    case "metadata":
      return `${option.feature} of @${option.of ?? ""}`;
  }
}

export interface OptionGroup {
  title: string;
  options: TableColumnOption[];
}

/** The options that match `query`, by what they are about. */
export function optionGroups(document: TableColumnsDocument, query: string): OptionGroup[] {
  const wanted = query.trim().toLowerCase();
  const groups = new Map<string, TableColumnOption[]>();
  for (const option of document.options) {
    const title = groupTitle(option);
    const text = `${optionTitle(option)} ${optionDescription(option)} ${title}`.toLowerCase();
    if (!text.includes(wanted)) continue;
    groups.set(title, [...(groups.get(title) ?? []), option]);
  }
  return [...groups].map(([title, options]) => ({ title, options }));
}

function groupTitle(option: TableColumnOption): string {
  switch (option.kind) {
    case "case-subject":
    case "case-actors":
    case "case-objective":
      return "Cases";
    case "requirement-subject":
    case "requirement-actors":
    case "requirement-stakeholders":
    case "requirement-concerns":
      return "Requirements";
    case "attribute":
      return `Attributes of ${option.of ?? "the elements"}`;
    case "metadata":
      return "Notes on the element";
  }
}

export const isChosen = (draft: ColumnsDraft, option: string) => draft.columns.some((column) => column.option === option);

/** How many rows have something in a column. */
export const filled = (cells: ReadonlyArray<string | null>) => cells.filter((cell) => cell).length;

/** The column not chosen yet that shows all of `docs`, the cells of the Doc column of the table. */
export const optionShowing = (draft: ColumnsDraft, docs: ReadonlyArray<string | null>): TableColumnOption | undefined =>
  filled(docs) === 0
    ? undefined
    : draft.document.options.find(({ id, kind, cells }) => kind === "case-objective" && !isChosen(draft, id) && docs.every((doc, row) => !doc || doc === cells[row]));

/** Adds a column for an option, or puts back the one that was just taken off. */
export function addOption(draft: ColumnsDraft, id: string): void {
  if (isChosen(draft, id)) return;
  const removed = draft.removed.find(({ column }) => column.option === id);
  if (removed) return putBack(draft, removed.column.key);
  const option = draft.document.options.find((candidate) => candidate.id === id);
  if (!option) return;
  const base = optionTitle(option);
  let title = base;
  for (let number = 2; draft.columns.some((column) => column.title === title); number += 1) title = `${base} ${number}`;
  draft.columns.push({ key: `option:${id}`, title, declared: undefined, option: id });
}

export function removeColumn(draft: ColumnsDraft, key: string): void {
  const index = draft.columns.findIndex((column) => column.key === key);
  if (index < 0) return;
  draft.removed.push({ column: draft.columns[index], index });
  draft.columns.splice(index, 1);
}

/** Puts a column back where it was, under the title it had. */
export function putBack(draft: ColumnsDraft, key: string): void {
  const place = draft.removed.findIndex(({ column }) => column.key === key);
  if (place < 0) return;
  const [{ column, index }] = draft.removed.splice(place, 1);
  draft.columns.splice(Math.min(index, draft.columns.length), 0, column);
}

/** Moves a column to the place `to` has now: before the column there, or to the end. */
export function moveColumn(draft: ColumnsDraft, key: string, to: number): void {
  const from = draft.columns.findIndex((column) => column.key === key);
  if (from < 0 || to < 0 || to > draft.columns.length) return;
  const [column] = draft.columns.splice(from, 1);
  draft.columns.splice(to > from ? to - 1 : to, 0, column);
}

export interface DraftChanges {
  added: number;
  removed: number;
  renamed: number;
  moved: boolean;
}

export function changes(draft: ColumnsDraft): DraftChanges {
  const kept = draft.columns.filter((column) => column.declared !== undefined);
  const order = kept.map((column) => column.declared!);
  const added = draft.columns.length - kept.length;
  return {
    added,
    removed: draft.document.declared.length - kept.length,
    renamed: kept.filter((column) => column.title !== draft.document.declared[column.declared!].title).length,
    // Out of the order of the model, or with a new column anywhere but at the end.
    moved: order.some((place, index) => index > 0 && place < order[index - 1]) || draft.columns.slice(0, kept.length).some((column) => column.declared === undefined),
  };
}

export function isChanged(draft: ColumnsDraft): boolean {
  const { added, removed, renamed, moved } = changes(draft);
  return added + removed + renamed > 0 || moved;
}

/** `1 added, 2 removed, order changed`; empty without changes. */
export function describeChanges(draft: ColumnsDraft): string {
  const { added, removed, renamed, moved } = changes(draft);
  return [added && `${added} added`, removed && `${removed} removed`, renamed && `${renamed} renamed`, moved && "order changed"].filter(Boolean).join(", ");
}

/** The columns as a request to the server names them. */
export function choice(draft: ColumnsDraft): TableColumnChoice[] {
  return draft.columns.map(({ title, declared, option }) => ({
    title,
    source: declared === undefined ? { from: "option", id: option! } : { from: "declared", index: declared },
  }));
}

/** The draft over a newer state of the model. What the person changed and has not written is
 * kept, and so is what changed in the text; `joined` names the columns that came from there. */
export function rebase(draft: ColumnsDraft, document: TableColumnsDocument): { draft: ColumnsDraft; joined: string[] } {
  const next = declaredColumns(document);
  const scope = document.home.scopes.includes(draft.scope) ? draft.scope : document.home.scopes[0];
  const before = new Set(draft.document.declared.map((column) => `view:${column.title}`));
  if (!isChanged(draft)) {
    return { draft: { ...openDraft(document), scope }, joined: [] };
  }
  const byKey = new Map(next.map((column) => [column.key, column]));
  /** The column in the new state: `undefined` when the text no longer has what it stands for. */
  const carried = (column: DraftColumn): DraftColumn | undefined => {
    if (column.declared === undefined) {
      return document.options.some((option) => option.id === column.option) ? column : undefined;
    }
    const now = byKey.get(column.key);
    return now && { ...now, title: column.title };
  };
  const present = <T>(value: T | undefined): value is T => value !== undefined;
  let columns = draft.columns.map(carried).filter(present);
  if (!changes(draft).moved) {
    // The order is the model's own: it stays so when the model's changes.
    const declared = columns.filter((column) => column.declared !== undefined).sort((a, b) => a.declared! - b.declared!);
    columns = [...declared, ...columns.filter((column) => column.declared === undefined)];
  }
  const removed = draft.removed.map(({ column, index }) => ({ column: carried(column), index })).filter((entry): entry is { column: DraftColumn; index: number } => present(entry.column));
  const joined: string[] = [];
  next.forEach((column, place) => {
    if (before.has(column.key)) return;
    joined.push(column.title);
    // The same column, chosen here and written there, is one column.
    const chosen = columns.findIndex((candidate) => candidate.declared === undefined && candidate.option !== undefined && candidate.option === column.option);
    if (chosen >= 0) {
      columns[chosen] = column;
      return;
    }
    const previous = next.slice(0, place).reverse().map(({ key }) => columns.findIndex((candidate) => candidate.key === key)).find((index) => index >= 0);
    columns.splice(previous === undefined ? 0 : previous + 1, 0, column);
  });
  return { draft: { document, columns, removed, scope }, joined };
}

export interface DiffLine {
  kind: "same" | "added" | "removed";
  text: string;
  /** The line in the new text; `undefined` for a removed one. */
  line: number | undefined;
}

/** The lines of `after` with those of `before` that are gone, as a reader compares them. */
export function diffLines(before: string, after: string): DiffLine[] {
  const old = before.split("\n");
  const now = after.split("\n");
  // The length of the longest common subsequence of what follows each pair of lines.
  const common = Array.from({ length: old.length + 1 }, () => new Array<number>(now.length + 1).fill(0));
  for (let i = old.length - 1; i >= 0; i -= 1) {
    for (let j = now.length - 1; j >= 0; j -= 1) {
      common[i][j] = old[i] === now[j] ? common[i + 1][j + 1] + 1 : Math.max(common[i + 1][j], common[i][j + 1]);
    }
  }
  const lines: DiffLine[] = [];
  let [i, j] = [0, 0];
  while (i < old.length || j < now.length) {
    if (i < old.length && j < now.length && old[i] === now[j]) {
      lines.push({ kind: "same", text: now[j], line: j });
      i += 1;
      j += 1;
    } else if (i < old.length && (j >= now.length || common[i + 1][j] >= common[i][j + 1])) {
      lines.push({ kind: "removed", text: old[i], line: undefined });
      i += 1;
    } else {
      lines.push({ kind: "added", text: now[j], line: j });
      j += 1;
    }
  }
  return lines;
}
