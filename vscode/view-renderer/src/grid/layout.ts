// How a relationship matrix is arranged for reading, shared by the panel and the exports: rows
// and columns grouped by element type, and the one-click filters that isolate a relationship.
// A matrix that mixes relationships answers several questions at once (who satisfies it, who
// verifies it, where it comes from); grouping separates them into blocks, a filter leaves one.
import { markKindOf, type GridEntry, type MarkToken, type RelationshipMatrix } from "./model.ts";

export interface GridGroup {
  /** `requirement`, `part`, `verification`... */
  type: string;
  /** Indexes into the axis' entries, in the order given. */
  members: number[];
}

/** `indexes` grouped by element type: types by first appearance, members in the order given. */
export function groupByType(entries: readonly GridEntry[], indexes: readonly number[]): GridGroup[] {
  const groups = new Map<string, number[]>();
  for (const index of indexes) {
    const members = groups.get(entries[index].type);
    if (members) members.push(index);
    else groups.set(entries[index].type, [index]);
  }
  return [...groups].map(([type, members]) => ({ type, members }));
}

/** A relationship the reader can isolate. */
export interface GridFilter {
  key: string;
  label: string;
  token: MarkToken;
  /** The mark kinds it shows: `satisfy` answers with its negated form too. */
  kinds: string[];
  count: number;
}

/** The filters of a matrix, in legend order. */
export function gridFilters(matrix: RelationshipMatrix): GridFilter[] {
  const filters = new Map<string, GridFilter>();
  for (const kind of matrix.kinds) {
    const key = kind.key === "not-satisfy" ? "satisfy" : kind.key;
    const filter = filters.get(key);
    if (filter) {
      filter.kinds.push(kind.key);
      filter.count += kind.count;
    } else {
      const { label, token } = markKindOf(key);
      filters.set(key, { key, label, token, kinds: [kind.key], count: kind.count });
    }
  }
  return [...filters.values()];
}

/** The mark kinds the active filters show; without a filter, every traceability kind. */
export function filteredKinds(matrix: RelationshipMatrix, active: ReadonlySet<string>): Set<string> {
  const chosen = gridFilters(matrix).filter((filter) => active.has(filter.key));
  if (chosen.length > 0) return new Set(chosen.flatMap((filter) => filter.kinds));
  return new Set(matrix.kinds.filter((kind) => kind.traceability).map((kind) => kind.key));
}

/**
 * The rows and columns whose element type takes part in `kinds`. With `verify` isolated, parts
 * and needs leave the matrix, and every requirement stays: one without a mark is a requirement
 * nothing verifies.
 */
export function participants(matrix: RelationshipMatrix, kinds: ReadonlySet<string>): { rows: number[]; columns: number[] } {
  const rowTypes = new Set<string>();
  const columnTypes = new Set<string>();
  for (const [key, marks] of matrix.cells) {
    if (!marks.some((mark) => kinds.has(mark.kind))) continue;
    const [row, column] = key.split(":").map(Number);
    rowTypes.add(matrix.rows[row].type);
    columnTypes.add(matrix.columns[column].type);
  }
  const of = (entries: GridEntry[], types: Set<string>) => entries.flatMap((entry, index) => (types.has(entry.type) ? [index] : []));
  return { rows: of(matrix.rows, rowTypes), columns: of(matrix.columns, columnTypes) };
}
