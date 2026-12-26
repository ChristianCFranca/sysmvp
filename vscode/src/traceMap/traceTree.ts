// The tree one Traceability Map shows: which levels are read, which rows are open, and the rows
// that follow from both. Free of the DOM and of `vscode`, so it is tested on its own.
import type { TraceFocusDocument } from "../generated/traceability-map/TraceFocusDocument";
import type { TraceElementLabel } from "../generated/traceability-map/TraceElementLabel";
import type { TraceKindName } from "../generated/traceability-map/TraceKindName";
import type { TraceLevelDocument } from "../generated/traceability-map/TraceLevelDocument";
import type { TracePlace } from "../generated/traceability-map/TracePlace";
import type { TraceRelationLabel } from "../generated/traceability-map/TraceRelationLabel";
import type { TraceRow } from "../generated/traceability-map/TraceRow";
import type { TraceSideName } from "../generated/traceability-map/TraceSideName";
import type { TraceTargetLabel } from "../generated/traceability-map/TraceTargetLabel";

/** The server answered for a newer model than the tree's. The map is about to be refreshed, and
 * reads what is open then. */
export class NewerModel extends Error {}

export type LevelReader = (side: TraceSideName, elements: TracePlace[]) => Promise<TraceLevelDocument[]>;

/** Rows Expand All and the filter read on one side before they stop. */
export const ROW_LIMIT = 500;
/** More neighbours than this by one kind of relationship are shown in part, with an offer. */
const GROUP_LIMIT = 5;
const GROUP_SHOWN = 4;
/** No name or token holds it, so a key's prefix is exactly a row above it. */
export const SEPARATOR = "\u001f";
const WITHIN = "\u001e";

/** What the reader opened, on one side. */
export interface Opened {
  /** Keys of the open rows. */
  rows: Set<string>;
  /** Keys of the groups shown in full. */
  groups: Set<string>;
}

export function nothingOpened(): Opened {
  return { rows: new Set(), groups: new Set() };
}

export type RowState = "leaf" | "closed" | "open" | "loading" | "loop";

export type TreeLine =
  | {
      type: "row";
      key: string;
      depth: number;
      row: TraceRow;
      state: RowState;
      /** The same element is open in another row of this side, above or below this one. */
      openElsewhere: "above" | "below" | null;
    }
  | { type: "more"; key: string; depth: number; count: number; kind: TraceKindName }
  /** Neighbours the server left out of a level. */
  | { type: "omitted"; key: string; depth: number; count: number };

export function tokenOf(target: TraceTargetLabel): string | null {
  return target.status === "resolved" ? target.element.token : null;
}

/** The element of a row, apart from the same one meant within other features. */
function placeOf(row: TraceRow): string | null {
  const token = tokenOf(row.target);
  return token && [token, ...row.within].join(WITHIN);
}

/** Whether a chain through `path` is at the same element again, or only one level deeper in a
 * definition that contains itself, which has no end. */
function comesBack(place: string, path: readonly string[]): boolean {
  const [token, ...within] = place.split(WITHIN);
  return path.includes(place) || (within.includes(token) && path.some((above) => above.split(WITHIN)[0] === token));
}

/** How a reader names an element that may have no name of its own. */
export function nameOf(element: TraceElementLabel): string {
  if (element.name) return element.name;
  if (element.types.length) return `: ${element.types.map(({ name }) => name).join(", ")}`;
  return element.shortName ? "" : `unnamed ${element.kind}`;
}

const VERBS: Record<TraceKindName, readonly [string, string]> = {
  perform: ["performs", "performed by"],
  exhibit: ["exhibits", "exhibited by"],
  call: ["performed by", "performs"],
  include: ["included by", "includes"],
  allocation: ["allocated from", "allocated to"],
  refinement: ["refines", "refined by"],
  satisfy: ["satisfies", "satisfied by"],
  "not-satisfy": ["does not satisfy", "not satisfied by"],
  derivation: ["derived from", "derives"],
  frame: ["frames", "framed by"],
  verification: ["verifies", "verified by"],
  subrequirement: ["within", "contains"],
  step: ["within", "contains"],
  usage: ["defined by", "used as"],
  specialization: ["specializes", "specialized by"],
  dependency: ["depends on", "needed by"],
  connection: ["connected to", "connected to"],
};
/** Kinds whose standard keyword is what the verb already says. */
const STANDARD_KEYWORDS = new Set(["derivation", "refinement", "refine"]);

/** The verb from the element above a row to the row's own. */
export function verbOf(kind: TraceKindName, side: TraceSideName): string {
  return VERBS[kind][side === "why" ? 0 : 1];
}

/** The project keyword that marks a relationship, when it says more than the verb. */
export function keywordOf(relation: TraceRelationLabel): string | null {
  return relation.keyword && !STANDARD_KEYWORDS.has(relation.keyword) ? `#${relation.keyword}` : null;
}

export class TraceTree {
  /** By `placeOf`. */
  private readonly levels: Record<TraceSideName, Map<string, TraceLevelDocument>> = { why: new Map(), how: new Map() };
  opened: Record<TraceSideName, Opened> = { why: nothingOpened(), how: nothingOpened() };

  constructor(
    readonly digest: string,
    readonly focus: TraceFocusDocument,
    private readonly read: LevelReader,
  ) {}

  get token(): string {
    return this.focus.element.token;
  }

  /** The same element in a newer model, with what was open still open. Resolves once the open
   * levels are read, so the panel changes in one step. */
  async refreshed(digest: string, focus: TraceFocusDocument, read: LevelReader): Promise<TraceTree> {
    const next = new TraceTree(digest, focus, read);
    let opened: string;
    // The reader may open more meanwhile.
    do {
      opened = this.openedKeys;
      await next.restore(this.opened);
    } while (opened !== this.openedKeys);
    return next;
  }

  private get openedKeys(): string {
    return JSON.stringify((["why", "how"] as const).map((side) => [[...this.opened[side].rows], [...this.opened[side].groups]]));
  }

  /** Opens again what `opened` lists, and reads it. */
  async restore(opened: Record<TraceSideName, Opened>): Promise<void> {
    for (const side of ["why", "how"] as const) {
      this.opened[side] = { rows: new Set(opened[side].rows), groups: new Set(opened[side].groups) };
    }
    await this.settle();
  }

  /** Reads the levels of the open rows, from the focus down. */
  private async readOpened(side: TraceSideName, opened: Opened): Promise<void> {
    for (;;) {
      const missing = new Set<string>();
      for (const line of this.lines(side, opened)) {
        if (line.type === "row" && line.state === "loading") missing.add(placeOf(line.row) as string);
      }
      if (!missing.size) return;
      await this.load(side, [...missing]);
    }
  }

  private async load(side: TraceSideName, places: string[]): Promise<void> {
    const wanted = places.filter((place) => !this.levels[side].has(place));
    if (!wanted.length) return;
    const elements = wanted.map((place) => {
      const [token, ...within] = place.split(WITHIN);
      return { token, within };
    });
    const levels = await this.read(side, elements);
    wanted.forEach((place, index) => this.levels[side].set(place, levels[index]));
  }

  /** The lines of one side, in reading order. */
  lines(side: TraceSideName, opened: Opened = this.opened[side]): TreeLine[] {
    const lines: TreeLine[] = [];
    const open = new Map<string, number>();
    const walk = (level: TraceLevelDocument, parent: string, depth: number, path: readonly string[]) => {
      const seen = new Map<string, number>();
      const totals = new Map<TraceKindName, number>();
      for (const row of level.rows) totals.set(row.relation.kind, (totals.get(row.relation.kind) ?? 0) + 1);
      const shown = new Map<TraceKindName, number>();
      level.rows.forEach((row, index) => {
        const kind = row.relation.kind;
        const total = totals.get(kind) as number;
        const position = (shown.get(kind) ?? 0) + 1;
        shown.set(kind, position);
        const group = `${parent}${SEPARATOR}${kind}`;
        const cut = total > GROUP_LIMIT && !opened.groups.has(group);
        if (!cut || position <= GROUP_SHOWN) {
          const place = placeOf(row);
          const name = `${kind}:${place ?? (row.target.status === "unresolved" ? row.target.authored : "")}`;
          const nth = seen.get(name) ?? 0;
          seen.set(name, nth + 1);
          const key = `${group}${SEPARATOR}${name}${nth ? `:${nth}` : ""}`;
          const loop = place !== null && comesBack(place, path);
          const below = place === null ? undefined : this.levels[side].get(place);
          const isOpen = opened.rows.has(key) && row.continues && !loop;
          const state: RowState = loop ? "loop" : !row.continues ? "leaf" : !isOpen ? "closed" : below ? "open" : "loading";
          if (state === "open") open.set(place as string, open.get(place as string) ?? lines.length);
          lines.push({ type: "row", key, depth, row, state, openElsewhere: null });
          if (state === "open") walk(below as TraceLevelDocument, key, depth + 1, [...path, place as string]);
        }
        const last = !level.rows.slice(index + 1).some((other) => other.relation.kind === kind);
        if (cut && last) lines.push({ type: "more", key: group, depth, count: total - GROUP_SHOWN, kind });
      });
      if (level.omitted) lines.push({ type: "omitted", key: `${parent}${SEPARATOR}omitted`, depth, count: level.omitted });
    };
    walk(this.focus[side], side, 0, [this.token]);
    lines.forEach((line, index) => {
      if (line.type !== "row" || line.state !== "closed") return;
      const at = open.get(placeOf(line.row) ?? "");
      if (at !== undefined) line.openElsewhere = at < index ? "above" : "below";
    });
    return lines;
  }

  /** Reads again what is open and was not answered, as after an answer for another model. */
  async settle(): Promise<void> {
    await Promise.all((["why", "how"] as const).map((side) => this.readOpened(side, this.opened[side])));
  }

  /** Opens a row with everything under it closed, or closes it. Resolves once it is read. */
  async toggle(side: TraceSideName, key: string): Promise<void> {
    const { rows, groups } = this.opened[side];
    const wasOpen = rows.delete(key);
    for (const set of [rows, groups]) {
      for (const other of [...set]) if (other.startsWith(key + SEPARATOR)) set.delete(other);
    }
    if (wasOpen) return;
    rows.add(key);
    try {
      await this.readOpened(side, this.opened[side]);
    } catch (error) {
      if (error instanceof NewerModel) return;
      rows.delete(key);
      throw error;
    }
  }

  showGroup(side: TraceSideName, key: string): void {
    this.opened[side].groups.add(key);
  }

  hasOpenRows(side: TraceSideName): boolean {
    return this.opened[side].rows.size > 0 || this.opened[side].groups.size > 0;
  }

  collapse(): void {
    this.opened.why = nothingOpened();
    this.opened.how = nothingOpened();
  }

  /** Everything reachable on one side, nearest first and each element once, up to `ROW_LIMIT`
   * rows. Answers whether that was all of it. `opened` is what is open to start with. */
  async everything(side: TraceSideName, opened: Opened): Promise<{ opened: Opened; complete: boolean }> {
    const all: Opened = { rows: new Set(opened.rows), groups: new Set(opened.groups) };
    await this.readOpened(side, all);
    const visited = new Set<string>();
    let complete = true;
    for (;;) {
      for (const line of this.lines(side, all)) if (line.type === "more") all.groups.add(line.key);
      const rows = this.lines(side, all).filter((line) => line.type === "row");
      const frontier: Array<{ key: string; place: string }> = [];
      for (const { row, state } of rows) if (state === "open") visited.add(placeOf(row) as string);
      for (const { key, row, state } of rows) {
        const place = placeOf(row);
        if (state !== "closed" || place === null || visited.has(place)) continue;
        visited.add(place);
        frontier.push({ key, place });
      }
      if (!frontier.length || !complete) return { opened: all, complete };
      await this.load(side, frontier.map(({ place }) => place));
      let count = rows.length;
      for (const { key, place } of frontier) {
        count += this.levels[side].get(place)?.rows.length ?? 0;
        complete = count <= ROW_LIMIT;
        if (!complete) break;
        all.rows.add(key);
      }
    }
  }

  /** The lines a filter keeps: those that match and the ones that lead to them. */
  static matching(lines: readonly TreeLine[], matches: (row: TraceRow) => boolean): TreeLine[] {
    const kept: TreeLine[] = [];
    let needed = -1;
    for (let index = lines.length - 1; index >= 0; index -= 1) {
      const line = lines[index];
      if (line.type !== "row") continue;
      const leads = needed > line.depth;
      if (!leads && !matches(line.row)) continue;
      kept.push(line);
      // The rows above that this one hangs from; a row at the same depth or deeper is not one.
      needed = line.depth;
    }
    return kept.reverse();
  }
}
