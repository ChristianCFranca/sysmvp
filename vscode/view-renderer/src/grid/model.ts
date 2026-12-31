// Grid View (SysML v2 9.2.20.2.5): "exposed model elements and their relationships, arranged in a
// rectangular grid", the generalization of the tabular view, the data value tabular view and the
// relationship matrix view. The specification gives the Grid View no graphical notation of its
// own, so the fork presents it as a table, not as a drawing.
//
// This module turns the product into the table's content and decides nothing semantic:
// - a relationship matrix comes from the product's grid metadata: its rows, its columns and its
//   cells, each cell naming a relationship edge between its row and its column. A Grid View with
//   two `expose` members and no rendering puts the first on the rows and the second on the
//   columns, untraced elements included (the fork's `grid_trace_matrix`). An element of both
//   exposes is on both axes, and a relationship between two of them has a cell for each end;
// - an element table (`render asElementTable`) comes from the product's `elementTable`.
// A mark's kind is the edge's kind, refined by the prefix keyword its declaration carries
// (`#refinement dependency` is a refinement); its direction is the edge's source. A connection
// with a keyword (`#conflict connection`) has no direction, and relates every pair of its ends:
// however many cells it fills, it is one relationship.
import { keywordOf } from "../generic.ts";
import { buildFrame } from "../frame.ts";
import type { ProductEdge, ProductNode, Projection, ViewInput } from "../input.ts";
import { prefixKeywords } from "../notations/requirement.ts";
import type { SceneFrame } from "../scene.ts";

/** The colour token of a mark kind in `themes.*.grid`. */
export type MarkToken =
  | "satisfy"
  | "verify"
  | "derivation"
  | "refinement"
  | "frame"
  | "allocate"
  | "dependency"
  | "structural";

export interface MarkKind {
  /** The edge kind, or the prefix keyword of a dependency or connection (`refinement`). */
  key: string;
  /** The keyword as SysML writes it: `satisfy`, `#derivation`. */
  label: string;
  /** The cell's abbreviation. */
  short: string;
  token: MarkToken;
  /** Traceability relationships are shown by default; typing and specialization are not. */
  traceability: boolean;
  /** Relationships of this kind in the matrix, each counted once. */
  count: number;
}

const KNOWN: Record<string, Omit<MarkKind, "key" | "count">> = {
  satisfy: { label: "satisfy", short: "sat", token: "satisfy", traceability: true },
  "not-satisfy": { label: "not satisfy", short: "not sat", token: "satisfy", traceability: true },
  verify: { label: "verify", short: "ver", token: "verify", traceability: true },
  derivation: { label: "#derivation", short: "der", token: "derivation", traceability: true },
  refinement: { label: "#refinement", short: "ref", token: "refinement", traceability: true },
  frame: { label: "frame", short: "frame", token: "frame", traceability: true },
  allocate: { label: "allocate", short: "alloc", token: "allocate", traceability: true },
  dependency: { label: "dependency", short: "dep", token: "dependency", traceability: true },
  connection: { label: "connection", short: "conn", token: "dependency", traceability: true },
  typing: { label: "defined by", short: "typ", token: "structural", traceability: false },
  specializes: { label: "specializes", short: "spec", token: "structural", traceability: false },
  subsetting: { label: "subsets", short: "sub", token: "structural", traceability: false },
  redefinition: { label: "redefines", short: "redef", token: "structural", traceability: false },
  "reference-subsetting": { label: "references", short: "refs", token: "structural", traceability: false },
  bind: { label: "bind", short: "bind", token: "structural", traceability: false },
};

/** Display order of the kinds in the legend. */
const ORDER = Object.keys(KNOWN);

export interface GridEntry {
  /** Index into the product's nodes, for navigation. */
  node: number;
  /** The short name (`SYS-01`); a requirement's ID. */
  id: string | null;
  /** The name, with the chain it was reached through (`kettle.heater`). */
  name: string;
  /** The declaration's keywords: `requirement`, `part def`, `#sysReq requirement`. */
  keyword: string;
  /** The keyword without its prefix metadata, which groups the axis: `requirement`. */
  type: string;
  /** `SYS-01 heaterPower`, for search, sort and export. */
  text: string;
}

export interface GridMark {
  /** Index into the product's edges. */
  edge: number;
  kind: string;
  /** The relationship the mark belongs to: its first edge. The marks of a connection between
   * three elements share it, and count as one. */
  relationship: number;
  /** Whether the relationship has a source and a target; a connection has neither. */
  directed: boolean;
  /** The row is the relationship's source (`→`); otherwise the column is (`←`). */
  forward: boolean;
  /** The node that declares the relationship (the satisfy, the connection), for navigation. */
  origin: number;
  /** On a satisfy: whether its requirement is true for its satisfying element. */
  satisfaction?: Satisfaction;
}

export type Satisfaction = NonNullable<ProductNode["satisfaction"]>;

export interface RelationshipMatrix {
  layout: "matrix";
  rows: GridEntry[];
  columns: GridEntry[];
  /** Marks by `row:column` (indexes into `rows` and `columns`), in product order. */
  cells: Map<string, GridMark[]>;
  kinds: MarkKind[];
  /** Rows and columns list every element of their expose, related or not: gaps are meaningful. */
  complete: boolean;
}

export interface ElementTableColumn {
  /** Which column it is, while others are declared or removed around it. */
  key: string;
  title: string;
  /** Identifier and name columns are set in the ID and name styles. */
  role: "id" | "name" | "text";
  /** The model declares the column; the others are there in every table. */
  declared?: boolean;
}

/** The column of the `doc` of each element, which a table has without a declaration. */
export const DOC_COLUMN: ElementTableColumn = { key: "documentation", title: "Doc", role: "text" };

export interface ElementTableRow {
  /** Index into the product's nodes, or `null` when the row names no node. */
  node: number | null;
  cells: string[];
}

export interface ElementTable {
  layout: "table";
  columns: ElementTableColumn[];
  rows: ElementTableRow[];
}

export interface GridModel {
  /** The view's frame: name, definition, `expose`/`filter`/`render` lines, warnings. */
  frame: SceneFrame;
  content: RelationshipMatrix | ElementTable;
}

export const cellKey = (row: number, column: number) => `${row}:${column}`;

/** How many relationships `marks` show, each counted once however many marks it has. */
export function countRelationships(marks: readonly GridMark[]): number {
  return new Set(marks.map((mark) => mark.relationship)).size;
}

/** The kind of a mark: the edge's kind, or the prefix keyword of a dependency or connection. */
function markKind(projection: Projection, edge: ProductEdge): string {
  if (edge.kind !== "dependency" && edge.kind !== "connection") return edge.kind;
  return prefixKeywords(projection, edge.origin)[0] ?? edge.kind;
}

export function markKindOf(key: string): Omit<MarkKind, "count"> {
  const known = KNOWN[key];
  if (known) return { key, ...known };
  // A keyword of the model's own (`#trace dependency`, `#conflict connection`).
  return { key, label: `#${key}`, short: key.slice(0, 4), token: "dependency", traceability: true };
}

/** `kettle.heater`: a node's name with the chain of nodes it is nested in on the grid. */
function chainName(projection: Projection, index: number): string {
  const names: string[] = [];
  let current: number | null = index;
  const seen = new Set<number>();
  while (current !== null && !seen.has(current)) {
    seen.add(current);
    const node: ProductNode = projection.nodes[current];
    names.unshift(node.name ?? `(${keywordOf(node.metaclass)})`);
    current = node.owner;
  }
  return names.join(".");
}

function entryOf(projection: Projection, index: number): GridEntry {
  const node = projection.nodes[index];
  const id = node.shortName ?? null;
  const name = chainName(projection, index);
  const keywords = prefixKeywords(projection, index).map((keyword) => `#${keyword} `).join("");
  const type = keywordOf(node.metaclass);
  return { node: index, id, name, keyword: `${keywords}${type}`, type, text: id ? `${id} ${name}` : name };
}

function matrix(projection: Extract<Projection, { kind: "grid-view" }>): RelationshipMatrix {
  const { metadata } = projection;
  const rows = metadata.rows.map((index) => entryOf(projection, index));
  const columns = metadata.columns.map((index) => entryOf(projection, index));
  const rowAt = new Map(metadata.rows.map((node, position) => [node, position]));
  const columnAt = new Map(metadata.columns.map((node, position) => [node, position]));
  const cells = new Map<string, GridMark[]>();
  const counts = new Map<string, Set<number>>();
  const connections = new Map<number, number>();
  for (const cell of metadata.cells) {
    const row = rowAt.get(cell.row);
    const column = columnAt.get(cell.column);
    const edge = projection.edges[cell.edge];
    if (row === undefined || column === undefined || !edge) continue;
    const kind = markKind(projection, edge);
    const key = cellKey(row, column);
    const marks = cells.get(key) ?? [];
    const satisfaction = projection.nodes[edge.origin]?.satisfaction;
    const directed = edge.kind !== "connection";
    if (!directed && !connections.has(edge.origin)) connections.set(edge.origin, cell.edge);
    const relationship = directed ? cell.edge : connections.get(edge.origin)!;
    marks.push({ edge: cell.edge, kind, relationship, directed, forward: edge.source === cell.row, origin: edge.origin, ...(satisfaction ? { satisfaction } : {}) });
    cells.set(key, marks);
    counts.set(kind, (counts.get(kind) ?? new Set()).add(relationship));
  }
  const kinds = [...counts.entries()]
    .map(([key, relationships]) => ({ ...markKindOf(key), count: relationships.size }))
    .sort((a, b) => rank(a.key) - rank(b.key) || a.key.localeCompare(b.key));
  return { layout: "matrix", rows, columns, cells, kinds, complete: metadata.complete };
}

function rank(key: string): number {
  const index = ORDER.indexOf(key);
  return index < 0 ? ORDER.indexOf("bind") : index;
}

function elementTable(input: ViewInput, projection: Projection): ElementTable {
  const table = input.product.elementTable!;
  const columns: ElementTableColumn[] = table.columns.map((column) => {
    switch (column.kind) {
      case "identifier":
        return { key: column.kind, title: "ID", role: "id" };
      case "name":
        return { key: column.kind, title: "Name", role: "name" };
      case "connects":
        return { key: column.kind, title: "Connects", role: "text" };
      case "documentation":
        return DOC_COLUMN;
      case "view":
        return { key: `view:${column.name}`, title: column.name, role: "text", declared: true };
    }
  });
  const nodeBySource = new Map<number, number>();
  projection.nodes.forEach((node, index) => {
    if (!nodeBySource.has(node.source)) nodeBySource.set(node.source, index);
  });
  const rows = table.rows.map((row) => ({
    node: nodeBySource.get(row.source) ?? null,
    cells: row.cells.map((cell) => cell ?? ""),
  }));
  return { layout: "table", columns, rows };
}

/** A table of the exposed elements, for a grid without relationships and without a table. */
function plainTable(projection: Extract<Projection, { kind: "grid-view" }>): ElementTable {
  return {
    layout: "table",
    columns: [
      { key: "identifier", title: "ID", role: "id" },
      { key: "name", title: "Name", role: "name" },
      { key: "kind", title: "Kind", role: "text" },
    ],
    rows: projection.metadata.rows.map((index) => {
      const entry = entryOf(projection, index);
      return { node: index, cells: [entry.id ?? "", entry.name, entry.keyword] };
    }),
  };
}

/** Whether a view is read as a table: a Grid View, and a view of any kind that `asElementTable`
 * renders, since that rendering "renders a View as a table" (SysML v2 9.2.19.2.1). */
export function isTable(input: ViewInput): boolean {
  return input.product.projection.kind === "grid-view" || input.product.elementTable !== undefined;
}

/** The table a view's product describes. Throws for a view that is not a table. */
export function buildGrid(input: ViewInput): GridModel {
  const projection = input.product.projection;
  const notices: string[] = [];
  let content: RelationshipMatrix | ElementTable;
  if (projection.kind !== "grid-view") {
    if (!input.product.elementTable) throw new Error(`A ${projection.kind} is not a table.`);
    content = elementTable(input, projection);
  } else if (projection.metadata.layout === "relationship-matrix") {
    const built = matrix(projection);
    if (!built.complete && input.specification?.rendering.status === "none") {
      notices.push("Rows and columns list only elements with a relationship. Expose two groups, rows first, to see untraced elements.");
    }
    if (built.complete) {
      const empty = [["first", "rows", built.rows], ["second", "columns", built.columns]] as const;
      for (const [expose, axis, entries] of empty) {
        if (entries.length === 0) notices.push(`The ${expose} expose gives no ${axis}. Packages and relationships such as a dependency are never ${axis}.`);
      }
    }
    content = built;
  } else if (input.product.elementTable) {
    content = elementTable(input, projection);
  } else {
    content = plainTable(projection);
  }
  return { frame: buildFrame(input, notices), content };
}
