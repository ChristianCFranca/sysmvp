// The Traceability Tree's page: the tree of one element, and the reader's moves in it. Elements and
// texts of the model only ever become text nodes.
import type { SourceRef } from "../generated/traceability-map/SourceRef";
import type { TraceElementLabel } from "../generated/traceability-map/TraceElementLabel";
import type { TraceGapName } from "../generated/traceability-map/TraceGapName";
import type { TraceGeneralLabel } from "../generated/traceability-map/TraceGeneralLabel";
import type { TraceKindName } from "../generated/traceability-map/TraceKindName";
import type { TraceLevelDocument } from "../generated/traceability-map/TraceLevelDocument";
import type { TracePlace } from "../generated/traceability-map/TracePlace";
import type { TraceRelatedRow } from "../generated/traceability-map/TraceRelatedRow";
import type { TraceRelationLabel } from "../generated/traceability-map/TraceRelationLabel";
import type { TraceRow } from "../generated/traceability-map/TraceRow";
import type { TraceSideName } from "../generated/traceability-map/TraceSideName";
import type { TraceMapHostMessage, TraceMapWebviewMessage } from "./traceMapProtocol";
import {
  keywordOf,
  nameOf,
  NewerModel,
  nothingOpened,
  ROW_LIMIT,
  SEPARATOR,
  tokenOf,
  TraceTree,
  verbOf,
  type Opened,
  type TreeLine,
} from "./traceTree";

/** The traceability matrix's colours by theme, from `view-renderer/src/tokens.json`: set by
 * `scripts/build-trace-map-webview.js`. */
declare const MATRIX_COLOURS: Record<"light" | "dark", Record<string, string>>;
declare function acquireVsCodeApi(): {
  postMessage(message: TraceMapWebviewMessage): void;
  getState(): SavedState | undefined;
  setState(state: SavedState): void;
};

type SectionName = TraceSideName | "related";
type SavedState = { closed: SectionName[] };
type Entry = { token: string; opened: Record<TraceSideName, Opened>; selected: string; focused: string; scroll: number };

const HISTORY_LIMIT = 50;
const SLOW_MS = 300;
const GONE = "This element is no longer in the model.";
/** Rows deeper than this are not indented further: a narrow panel would have no room for the text. */
const INDENTED_LEVELS = 9;
const vscode = acquireVsCodeApi();
const post = (message: TraceMapWebviewMessage) => vscode.postMessage(message);
const byId = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;
const map = byId("tm-map");
const search = byId<HTMLInputElement>("tm-search");
const note = byId("tm-note");
const tools = {
  back: byId<HTMLButtonElement>("tm-back"),
  forward: byId<HTMLButtonElement>("tm-forward"),
  filter: byId<HTMLButtonElement>("tm-filter"),
  expand: byId<HTMLButtonElement>("tm-expand"),
  collapse: byId<HTMLButtonElement>("tm-collapse"),
  createView: byId<HTMLButtonElement>("tm-create-view"),
  pin: byId<HTMLButtonElement>("tm-pin"),
};

let tree: TraceTree | undefined;
let gone = false;
let pinned = false;
let selected = "";
/** The sections the reader closed. They stay closed from one element to the next. */
const closed = new Set<SectionName>(vscode.getState()?.closed ?? []);
/** Sides where Expand All stopped at its limit. */
let stopped = new Set<TraceSideName>();
let found: { query: string; opened: Record<TraceSideName, Opened>; complete: Record<TraceSideName, boolean> } | undefined;
let history: Entry[] = [];
let at = -1;
/** The history entry a Back or Forward is waiting for. */
let returning: number | undefined;
/** Grows with every new trace: what was asked for an older one is dropped. */
let generation = 0;
/** Whether the element shown is being read in a newer model. */
let refreshing = false;
/** What a model change interrupted, to do again in the new one. */
let interrupted: (() => void) | undefined;

// ------------------------------------------------------------------------------------------------
// Reading levels
// ------------------------------------------------------------------------------------------------

let requests = 0;
const waiting = new Map<number, { digest: string; resolve(levels: TraceLevelDocument[]): void; reject(error: Error): void }>();

function reader(digest: string) {
  return (side: TraceSideName, elements: TracePlace[]) =>
    new Promise<TraceLevelDocument[]>((resolve, reject) => {
      requests += 1;
      waiting.set(requests, { digest, resolve, reject });
      post({ type: "levels", id: requests, side, elements });
    });
}

function answer({ id, digest, levels }: Extract<TraceMapHostMessage, { type: "levels" }>): void {
  const request = waiting.get(id);
  if (!request) return;
  waiting.delete(id);
  if (!levels) request.reject(new Error("The server gave no answer."));
  else if (digest !== request.digest) {
    request.reject(new NewerModel());
    if (tree?.digest === request.digest) post({ type: "refresh" });
  } else request.resolve(levels);
}

/** Runs a reader's request on the tree and draws its result, unless another trace took over. The
 * page says it is busy only when the wait is noticeable. `again` is for a request that a newer
 * model leaves without an answer: it runs once the map shows that model. */
async function during(work: (current: TraceTree) => Promise<void>, again?: () => void): Promise<void> {
  const current = tree;
  if (!current) return;
  const busy = setTimeout(() => {
    if (current === tree) document.body.classList.add("tm-busy");
  }, SLOW_MS);
  try {
    await work(current);
  } catch (error) {
    if (error instanceof NewerModel) {
      if (current === tree) interrupted = again ?? interrupted;
      // The newer model is on screen already, and nothing else would resume it.
      else if (current.token === tree?.token) again?.();
    }
    else if (current === tree) say(error instanceof Error ? error.message : String(error));
  } finally {
    clearTimeout(busy);
    if (current === tree) {
      document.body.classList.remove("tm-busy");
      draw();
    }
  }
}

// ------------------------------------------------------------------------------------------------
// The element shown, and the way back
// ------------------------------------------------------------------------------------------------

async function show({ digest, focus, cause }: Extract<TraceMapHostMessage, { type: "focus" }>): Promise<void> {
  const token = focus.element.token;
  // The answer to an older Back or Forward, or the cursor moved before the answer to one.
  if (returning !== undefined && history[returning]?.token !== token) {
    if (cause === "panel") return;
    returning = undefined;
  } else if (cause === "cursor") returning = undefined;
  const same = tree?.token === token;
  if (same && tree?.digest === digest && !gone && returning === undefined) {
    // The model on screen is the current one again, as after an undo.
    if (refreshing) generation += 1;
    refreshing = false;
    say("");
    if (cause === "panel") map.scrollTop = 0;
    void during((current) => current.settle());
    return resume();
  }
  const mine = ++generation;
  document.body.classList.remove("tm-busy");
  if (same && tree && returning === undefined) {
    // The model changed under the map: what is on screen stays until the new state is read.
    refreshing = true;
    let next: TraceTree;
    try {
      next = await tree.refreshed(digest, focus, reader(digest));
    } catch (error) {
      if (mine !== generation) return;
      refreshing = false;
      // It changed again. The rows the reader opened are still those of the tree on screen.
      if (error instanceof NewerModel) return post({ type: "refresh" });
      // No answer. The rows stay open, and are read with the next one.
      next = new TraceTree(digest, focus, reader(digest));
      next.opened = tree.opened;
    }
    if (mine !== generation) return;
    refreshing = false;
    tree = next;
    gone = false;
    stopped = new Set();
    say("");
    draw();
    return resume();
  }
  refreshing = false;
  interrupted = undefined;
  remember();
  const entry = returning === undefined ? undefined : history[returning];
  const next = new TraceTree(digest, focus, reader(digest));
  if (entry?.token === token) {
    at = returning as number;
    await next.restore(entry.opened).catch(() => next.collapse());
    if (mine !== generation) return;
  } else {
    history = [...history.slice(0, at + 1), { token, opened: next.opened, selected: "", focused: "", scroll: 0 }].slice(-HISTORY_LIMIT);
    at = history.length - 1;
  }
  returning = undefined;
  tree = next;
  gone = false;
  stopped = new Set();
  selected = entry?.selected ?? "";
  found = undefined;
  search.value = "";
  say("");
  const hadFocus = map.contains(document.activeElement);
  draw();
  map.scrollTop = entry?.scroll ?? 0;
  // Back puts the keyboard on the row it left from.
  if (hadFocus && entry) treeItems().find((item) => item.dataset.key === entry.focused)?.focus({ preventScroll: true });
}

/** Goes on with what the model change interrupted, and filters the new state as the old one. */
function resume(): void {
  const again = interrupted;
  interrupted = undefined;
  if (search.value.trim()) void filter();
  again?.();
}

/** Keeps how the current trace looks, for the way back to it. */
function remember(): void {
  const entry = history[at];
  if (tree && entry?.token === tree.token) {
    entry.opened = tree.opened;
    entry.selected = selected;
    entry.focused = focusedKey();
    entry.scroll = map.scrollTop;
  }
}

function go(step: number): void {
  const next = (returning ?? at) + step;
  if (!history[next]) return;
  returning = next;
  post({ type: "trace", token: history[next].token });
}

/** The element asked for is gone: the way back goes on past it. */
function skip(token: string): void {
  const missing = returning;
  if (missing === undefined || history[missing]?.token !== token) return say(missing === undefined ? GONE : "");
  const step = missing < at ? -1 : 1;
  history.splice(missing, 1);
  if (step < 0) at -= 1;
  returning = step < 0 ? missing : missing - 1;
  const more = history[returning + step] !== undefined && returning + step !== at;
  if (more) go(step);
  else {
    returning = undefined;
    say("The elements traced before are no longer in the model.");
    draw();
  }
}

function traceFrom(token: string): void {
  returning = undefined;
  post({ type: "trace", token });
}

// ------------------------------------------------------------------------------------------------
// Drawing
// ------------------------------------------------------------------------------------------------

function make<K extends keyof HTMLElementTagNameMap>(tag: K, className = "", text = ""): HTMLElementTagNameMap[K] {
  const node = document.createElement(tag);
  if (className) node.className = className;
  if (text) node.textContent = text;
  return node;
}

function icon(name: string): HTMLElement {
  const node = make("span", `codicon codicon-${name}`);
  node.setAttribute("aria-hidden", "true");
  return node;
}

/** Puts a space between the parts of a line, where it may break. */
function spaced(line: HTMLElement): HTMLElement {
  Array.from(line.children).slice(1).forEach((part) => part.before(" "));
  return line;
}

/** Text with what the filter looks for marked in it. */
function marked(node: HTMLElement, text: string): HTMLElement {
  const query = found?.query ?? "";
  const start = query ? text.toLowerCase().indexOf(query) : -1;
  if (start < 0) node.append(text);
  else node.append(text.slice(0, start), make("mark", "", text.slice(start, start + query.length)), text.slice(start + query.length));
  return node;
}

/** The definitions a usage is typed by, as the notation writes them. Each opens on its own. */
function typesNode({ types }: TraceElementLabel): HTMLElement {
  const node = make("span", "tm-types", ": ");
  types.forEach(({ name }, index) => {
    const type = marked(make("button", "tm-type"), name);
    type.title = `Show the definition ${name} in the code`;
    type.dataset.act = "type";
    type.dataset.type = String(index);
    node.append(index ? ", " : "", type);
  });
  return node;
}

function say(text: string): void {
  note.textContent = text;
  note.hidden = !text;
}

const GAPS: Record<TraceGapName, string> = {
  "chain-stops": "chain stops here",
  "not-satisfied": "nothing satisfies it",
  "not-verified": "nothing verifies it",
};

/** The matrix has one colour for each relationship it shows. What it does not show takes the
 * colour of a call or, when it only says where an element is, the muted one. */
const COLOURS: Record<TraceKindName, string> = {
  perform: "perform",
  exhibit: "perform",
  call: "perform",
  include: "perform",
  allocation: "allocate",
  refinement: "refinement",
  satisfy: "satisfy",
  "not-satisfy": "satisfy",
  derivation: "derivation",
  frame: "frame",
  verification: "verify",
  subrequirement: "structure",
  step: "structure",
  usage: "structure",
  specialization: "structure",
  dependency: "dependency",
  connection: "dependency",
};

const SECTIONS: ReadonlyArray<{ name: SectionName; title: string; hint: string }> = [
  { name: "why", title: "Why", hint: "where it comes from" },
  { name: "how", title: "How", hint: "what realizes and verifies it" },
  { name: "related", title: "Related", hint: "linked, with no why or how" },
];

function lateralVerb(row: TraceRelatedRow): string {
  const keyword = keywordOf(row.relation);
  if (row.relation.kind === "connection") return keyword ?? "connected to";
  const verb = tree?.focus.relation
    ? row.role === "supplier" ? "to" : "from"
    : row.role === "supplier" ? "depends on" : "needed by";
  return keyword ? `${keyword}, ${verb}` : verb;
}

function gapNote(text: string): HTMLElement {
  const line = make("div", "tm-hint tm-gap");
  line.append(icon("circle-slash"), text);
  return line;
}

function hint(name: string, text: string): HTMLElement {
  const line = make("div", "tm-hint");
  line.append(icon(name), text);
  return line;
}

interface RowParts {
  key: string;
  level: number;
  verb: string;
  relation: TraceRelationLabel;
  target: TraceRow["target"];
  path: string | null;
  ownPath: string | null;
  via: string | null;
  /** Name the owner too: another row beside it has the same name. */
  owner: boolean;
}

/** One neighbour. Its click shows the declaration, its double click traces from it. */
function rowNode({ key, level, verb, relation, target, path, ownPath, via, owner }: RowParts, state: string, notes: HTMLElement[]): HTMLElement {
  const element = target.status === "resolved" ? target.element : null;
  const row = make("div", "tm-row");
  row.dataset.key = key;
  row.style.setProperty("--tm-level", String(Math.min(level, INDENTED_LEVELS)));
  row.setAttribute("role", "treeitem");
  row.setAttribute("aria-level", String(level));
  row.setAttribute("aria-selected", String(selected === key));
  row.tabIndex = -1;
  const canOpen = state === "open" || state === "closed" || state === "loading";
  if (canOpen) row.setAttribute("aria-expanded", String(state !== "closed"));
  const twist = make("span", "tm-twist");
  if (canOpen) twist.append(icon(state === "loading" ? "loading codicon-modifier-spin" : state === "open" ? "chevron-down" : "chevron-right"));
  const body = make("div", "tm-body");
  const line = make("div", "tm-line");
  const button = make("button", "tm-verb", verb);
  button.tabIndex = -1;
  button.title = "Show the relationship in the code";
  button.style.color = `var(--tm-${COLOURS[relation.kind]})`;
  button.dataset.act = "relation";
  if (level > INDENTED_LEVELS) {
    const depth = make("span", "tm-depth", String(level - 1));
    depth.title = `${level - 1} steps from the element above`;
    line.append(depth);
  }
  line.append(button);
  if (element) {
    if (element.shortName) line.append(marked(make("span", "tm-id"), element.shortName));
    const name = path ?? element.name ?? (element.types.length ? "" : nameOf(element));
    if (name) line.append(marked(make("span", "tm-name"), name));
    if (element.types.length) {
      const types = typesNode(element);
      types.querySelectorAll("button").forEach((type) => (type.tabIndex = -1));
      line.append(types);
    }
    const facts: string[] = [];
    // "unnamed action" says the kind already.
    if (element.kind !== "requirement" && !name.endsWith(` ${element.kind}`)) facts.push(element.kind);
    if (owner && !path && element.owners.length) facts.push(`in ${element.owners[element.owners.length - 1]}`);
    if (ownPath) facts.push(`only for ${ownPath}`);
    if (via) facts.push(`via ${via}`);
    if (facts.length) line.append(make("span", "tm-kind", facts.join(" · ")));
    body.title = [...element.owners, element.name ?? element.shortName ?? nameOf(element)].join("::") + (element.doc ? `\n\n${element.doc}` : "");
  } else if (target.status === "unresolved") {
    line.append(marked(make("span", "tm-name"), target.authored));
  }
  body.append(spaced(line));
  if (element?.doc) body.append(marked(make("div", "tm-doc"), element.doc));
  if (!element) body.append(gapNote("not found in the model"));
  body.append(...notes);
  row.append(twist, body);
  if (element) {
    const trace = make("button", "tm-trace");
    trace.tabIndex = -1;
    trace.title = "Trace from here (double-click)";
    trace.setAttribute("aria-label", "Trace from here");
    trace.dataset.act = "trace";
    trace.append(icon("target"));
    row.append(trace);
  }
  rowsByKey.set(key, { token: element?.token ?? null, element, relation, state });
  return row;
}

/** What the rows on screen stand for. */
const rowsByKey = new Map<string, { token: string | null; element: TraceElementLabel | null; relation: TraceRelationLabel; state: string }>();

/** Names two neighbours of one level share: they are told apart by their owners. */
function sharedNames(rows: ReadonlyArray<{ target: TraceRow["target"] }>): Set<string> {
  const tokens = new Map<string, Set<string>>();
  for (const { target } of rows) {
    if (target.status !== "resolved") continue;
    const name = nameOf(target.element);
    tokens.set(name, (tokens.get(name) ?? new Set()).add(target.element.token));
  }
  return new Set([...tokens].filter(([, distinct]) => distinct.size > 1).map(([name]) => name));
}

function lineNodes(side: TraceSideName, lines: TreeLine[]): HTMLElement[] {
  // Rows of one level share a parent: the key up to the last two parts.
  const levels = new Map<string, TraceRow[]>();
  const parentOf = (key: string) => key.split(SEPARATOR).slice(0, -2).join(SEPARATOR);
  for (const line of lines) {
    if (line.type === "row") levels.set(parentOf(line.key), [...(levels.get(parentOf(line.key)) ?? []), line.row]);
  }
  const shared = new Map([...levels].map(([parent, rows]) => [parent, sharedNames(rows)]));
  return lines.map((line) => {
    if (line.type !== "row") {
      const level = line.depth + 2;
      const more = make(line.type === "more" ? "button" : "div", line.type === "more" ? "tm-more" : "tm-more tm-static");
      more.style.setProperty("--tm-level", String(Math.min(level, INDENTED_LEVELS)));
      more.textContent = line.type === "more"
        ? `Show ${line.count} more ${verbOf(line.kind, side)}`
        : `${line.count} more are not shown`;
      if (line.type === "more") {
        more.dataset.key = line.key;
        more.dataset.act = "more";
        more.dataset.side = side;
        more.setAttribute("role", "treeitem");
        more.setAttribute("aria-level", String(level));
        more.tabIndex = -1;
      }
      return more;
    }
    const { row, state, openElsewhere } = line;
    const notes: HTMLElement[] = [];
    if (state === "loop") notes.push(hint("sync", "loop: already on this path"));
    else if (openElsewhere) notes.push(hint(openElsewhere === "above" ? "arrow-up" : "arrow-down", `already open ${openElsewhere}`));
    if (state !== "loop") notes.push(...row.gaps.map((gap) => gapNote(GAPS[gap])));
    const keyword = keywordOf(row.relation);
    const node = rowNode(
      {
        key: line.key,
        level: line.depth + 2,
        verb: verbOf(row.relation.kind, side) + (keyword ? ` ${keyword}` : ""),
        relation: row.relation,
        target: row.target,
        path: row.path,
        ownPath: row.ownPath,
        via: row.via,
        // A redefinition often keeps the name of what it redefines, and its owner tells them apart.
        owner: (row.relation.kind === "specialization" && row.target.status === "resolved" && !row.target.element.kind.endsWith(" def")) || (shared.get(parentOf(line.key))?.has(row.target.status === "resolved" ? nameOf(row.target.element) : "") ?? false),
      },
      found ? "leaf" : state,
      notes,
    );
    node.dataset.side = side;
    return node;
  });
}

function matches(texts: Array<string | null>): boolean {
  return texts.some((text) => text?.toLowerCase().includes(found?.query ?? ""));
}

function rowTexts({ target, relation, path, ownPath }: Pick<TraceRow, "target" | "relation" | "path" | "ownPath">, verb: string): Array<string | null> {
  const element = target.status === "resolved" ? target.element : null;
  const authored = target.status === "unresolved" ? target.authored : null;
  return [verb, keywordOf(relation), path, ownPath, authored, element?.shortName ?? null, element && nameOf(element), ...(element?.types.map((type) => type.name) ?? []), element?.kind ?? null, element?.doc ?? null];
}

function sectionNodes({ name, title, hint: subtitle }: (typeof SECTIONS)[number], current: TraceTree): HTMLElement[] {
  const { focus } = current;
  let count: number;
  let rows: HTMLElement[];
  const notes: HTMLElement[] = [];
  if (name === "related") {
    count = focus.related.length;
    if (!count) return [];
    const shared = sharedNames(focus.related);
    const kept = found ? focus.related.filter((row) => matches(rowTexts(row, lateralVerb(row)))) : focus.related;
    rows = kept.map((row) =>
      rowNode(
        {
          key: `related${SEPARATOR}${focus.related.indexOf(row)}`,
          level: 2,
          verb: lateralVerb(row),
          relation: row.relation,
          target: row.target,
          path: row.path,
          ownPath: row.ownPath,
          via: row.via,
          owner: row.target.status === "resolved" && shared.has(nameOf(row.target.element)),
        },
        "leaf",
        [],
      ),
    );
  } else {
    count = focus[name].rows.length + focus[name].omitted;
    const lines = found
      ? TraceTree.matching(current.lines(name, found.opened[name]), (row) => matches(rowTexts(row, verbOf(row.relation.kind, name))))
      : current.lines(name);
    rows = lineNodes(name, lines);
    if (!found) {
      notes.push(...focus[name].gaps.map((gap) => gapNote(GAPS[gap])));
      if (!rows.length && !notes.length) {
        const above = focus.element.isOrigin
          ? "Top of the chain"
          : focus.how.rows.some((row) => row.relation.kind === "usage")
            ? "No reason stated for the definition. See its usages under How."
            : "No reason stated";
        notes.push(make("div", "tm-hint", name === "how" ? "Nothing below" : above));
      }
      if (stopped.has(name)) notes.push(make("div", "tm-hint", `Stopped at ${ROW_LIMIT} rows. Open a row to go further.`));
    } else if (!found.complete[name]) {
      notes.push(make("div", "tm-hint", `Only the first ${ROW_LIMIT} rows were searched.`));
    }
  }
  if (found && !rows.length) notes.unshift(make("div", "tm-hint", "No match"));
  const isClosed = closed.has(name) && !found;
  const head = make("div", "tm-section");
  head.dataset.key = `section:${name}`;
  head.dataset.section = name;
  head.setAttribute("role", "treeitem");
  head.setAttribute("aria-level", "1");
  head.setAttribute("aria-expanded", String(!isClosed));
  head.setAttribute("aria-label", `${title}: ${subtitle}, ${count}`);
  head.tabIndex = -1;
  head.append(icon(isClosed ? "chevron-right" : "chevron-down"), make("span", "tm-title", title), make("span", "tm-subtitle", subtitle), make("span", "tm-count", String(count)));
  if (isClosed) return [head];
  notes.forEach((line) => line.classList.add("tm-foot"));
  return [head, ...rows, ...notes];
}

/** What the element specializes, a line for each way the notation has to say it. */
function generalNodes({ generals }: TraceTree["focus"]): HTMLElement[] {
  const lines = new Map<string, HTMLElement>();
  generals.forEach(({ relation, name }, index) => {
    const line = lines.get(relation) ?? make("span", "tm-general", relation);
    const general = make("button", "tm-type", name);
    general.title = `Show ${name} in the code. Double-click to trace from it.`;
    general.dataset.general = String(index);
    general.dataset.key = `centre-general-${index}`;
    line.append(lines.has(relation) ? ", " : " ", general);
    lines.set(relation, line);
  });
  return [...lines.values()];
}

/** The element at the centre. Its click shows its declaration, and the click of its type the
 * definition. */
function centreNode({ focus }: TraceTree): HTMLElement {
  const { element, relation } = focus;
  const centre = make("div", "tm-centre");
  centre.title = "Show it in the code";
  const context = [relation ? "relationship" : element.kind, element.owners.length ? `in ${element.owners.join(" › ")}` : ""].filter(Boolean).join(" ");
  centre.append(make("span", "tm-context", context));
  const line = make("span", "tm-line");
  const names = make("button", "tm-names");
  names.dataset.key = "centre";
  if (element.shortName) names.append(make("span", "tm-id", element.shortName));
  const keyword = relation ? keywordOf(relation) : null;
  const kind = relation ? `${keyword ? `${keyword} ` : ""}${relation.kind === "not-satisfy" ? "not satisfy" : relation.kind}` : "";
  const title = make("span", "tm-name", element.name ?? (relation ? kind : element.types.length ? "unnamed" : nameOf(element)));
  if (relation) title.style.color = `var(--tm-${COLOURS[relation.kind]})`;
  if (title.textContent) names.append(title);
  line.append(spaced(names));
  if (element.types.length) line.append(typesNode(element));
  line.querySelectorAll<HTMLElement>(".tm-type").forEach((type, index) => (type.dataset.key = `centre-type-${index}`));
  centre.append(spaced(line), ...generalNodes(focus));
  if (element.doc) centre.append(make("span", "tm-doc", element.doc));
  return centre;
}

function focusedKey(): string {
  return (document.activeElement as HTMLElement | null)?.closest<HTMLElement>("[data-key]")?.dataset.key ?? "";
}

function draw(): void {
  const focused = focusedKey();
  const hadFocus = map.contains(document.activeElement);
  const scroll = map.scrollTop;
  rowsByKey.clear();
  const nodes: HTMLElement[] = [];
  const usable = tree !== undefined && !gone && !tree.focus.element.isPackage;
  tools.back.disabled = at < 1;
  tools.forward.disabled = at >= history.length - 1;
  tools.filter.disabled = !usable;
  tools.expand.disabled = !usable || found !== undefined;
  tools.collapse.disabled = !usable || found !== undefined;
  const traced = usable && (tree?.focus.related.length || tree?.focus.why.rows.length || tree?.focus.how.rows.length);
  tools.createView.disabled = !traced || tree?.focus.relation !== null;
  tools.pin.disabled = !tree;
  tools.pin.setAttribute("aria-pressed", String(pinned));
  tools.pin.title = pinned ? "Unpin: follow the cursor again" : "Pin: stop following the cursor";
  tools.pin.setAttribute("aria-label", pinned ? "Unpin" : "Pin");
  tools.pin.replaceChildren(icon(pinned ? "pinned" : "pin"));
  tools.filter.setAttribute("aria-pressed", String(!search.hidden));
  if (!tree) {
    const reading = document.body.classList.contains("tm-waiting");
    nodes.push(make("p", "tm-empty", reading ? "Reading the model…" : "Place the cursor on an element of the model to see why it exists and what realizes it."));
  } else {
    nodes.push(centreNode(tree));
    if (gone) nodes.push(make("p", "tm-empty", GONE));
    else if (tree.focus.element.isPackage) nodes.push(make("p", "tm-empty", "A package has no trace of its own. Place the cursor on an element."));
    else {
      const list = make("div", "tm-tree");
      list.setAttribute("role", "tree");
      list.setAttribute("aria-label", "Trace");
      const current = tree;
      list.append(...SECTIONS.flatMap((section) => sectionNodes(section, current)));
      nodes.push(list);
    }
  }
  map.replaceChildren(...nodes);
  map.scrollTop = scroll;
  const items = treeItems();
  const active = items.find((item) => item.dataset.key === focused) ?? items.find((item) => item.dataset.key === selected) ?? items[0];
  if (active) active.tabIndex = 0;
  // The keyboard stays in the tree, on the same row or on the one that stands for it now.
  if (hadFocus) (Array.from(map.querySelectorAll<HTMLElement>("[data-key]")).find((item) => item.dataset.key === focused) ?? active)?.focus({ preventScroll: true });
}

function treeItems(): HTMLElement[] {
  return Array.from(map.querySelectorAll<HTMLElement>("[role=treeitem]"));
}

function focusItem(item: HTMLElement | undefined): void {
  if (!item) return;
  treeItems().forEach((other) => (other.tabIndex = other === item ? 0 : -1));
  item.focus({ preventScroll: true });
  item.scrollIntoView({ block: "nearest" });
}

// ------------------------------------------------------------------------------------------------
// What the reader does
// ------------------------------------------------------------------------------------------------

function toggleSection(name: SectionName): void {
  if (found) return;
  // A section opens with its rows closed.
  if (closed.delete(name)) {
    if (tree && name !== "related") tree.opened[name] = nothingOpened();
  } else closed.add(name);
  keepClosed();
  draw();
}

function keepClosed(): void {
  vscode.setState({ closed: [...closed] });
}

function toggleRow(item: HTMLElement): void {
  const side = item.dataset.side as TraceSideName | undefined;
  const key = item.dataset.key as string;
  if (!side || !item.hasAttribute("aria-expanded")) return;
  void during((current) => {
    const done = current.toggle(side, key);
    stopped.delete(side);
    draw();
    return done;
  });
}

function showMore(item: HTMLElement): void {
  tree?.showGroup(item.dataset.side as TraceSideName, item.dataset.key as string);
  const index = treeItems().indexOf(item);
  draw();
  focusItem(treeItems()[index]);
}

function select(key: string, source: SourceRef, name: boolean): void {
  selected = key;
  draw();
  post({ type: "open", source, name });
}

/** Which type of its element a click is on, or -1. */
function typeAt(target: HTMLElement): number {
  return Number(target.closest<HTMLElement>("[data-type]")?.dataset.type ?? -1);
}

/** What the element at the centre specializes, where a click is on it. */
function generalAt(target: HTMLElement): TraceGeneralLabel | undefined {
  return tree?.focus.generals[Number(target.closest<HTMLElement>("[data-general]")?.dataset.general ?? -1)];
}

function openType(key: string, index: number): void {
  const type = rowsByKey.get(key)?.element?.types[index];
  if (type) select(key, type.source, true);
}

function openRow(key: string): void {
  const row = rowsByKey.get(key);
  // An end the model does not declare has no code of its own but the relationship's.
  if (row?.element) select(key, row.element.source, row.element.name !== null);
  else if (row) select(key, row.relation.source, false);
}

function expandAll(): void {
  closed.clear();
  keepClosed();
  void during(async (current) => {
    const sides = ["why", "how"] as const;
    const all = await Promise.all(sides.map((side) => current.everything(side, current.opened[side])));
    if (current !== tree) return;
    sides.forEach((side, index) => (current.opened[side] = all[index].opened));
    stopped = new Set(sides.filter((_, index) => !all[index].complete));
  }, expandAll);
}

/** Closes the rows; when they are all closed, the sections. */
function collapseAll(): void {
  const open = (["why", "how"] as const).some((side) => !closed.has(side) && tree?.hasOpenRows(side));
  tree?.collapse();
  if (!open) {
    SECTIONS.forEach(({ name }) => closed.add(name));
    keepClosed();
  }
  stopped = new Set();
  draw();
}

let searches = 0;
async function filter(): Promise<void> {
  const query = search.value.trim().toLowerCase();
  const mine = ++searches;
  if (!query || !tree) {
    found = undefined;
    return draw();
  }
  const current = tree;
  await during(async () => {
    const [why, how] = await Promise.all((["why", "how"] as const).map((side) => current.everything(side, nothingOpened())));
    if (mine !== searches || current !== tree) return;
    found = { query, opened: { why: why.opened, how: how.opened }, complete: { why: why.complete, how: how.complete } };
  });
}

function toggleFilter(open = search.hidden): void {
  search.hidden = !open;
  if (open) {
    search.focus();
    draw();
  } else {
    search.value = "";
    void filter();
  }
}

tools.back.addEventListener("click", () => go(-1));
tools.forward.addEventListener("click", () => go(1));
tools.filter.addEventListener("click", () => toggleFilter());
tools.expand.addEventListener("click", expandAll);
tools.collapse.addEventListener("click", collapseAll);
tools.createView.addEventListener("click", () => {
  if (tree) post({ type: "createView", token: tree.token });
});
tools.pin.addEventListener("click", () => {
  pinned = !pinned;
  post({ type: "pin", pinned });
  draw();
});
search.addEventListener("input", () => void filter());
search.addEventListener("keydown", (event) => {
  if (event.key === "Escape") {
    toggleFilter(false);
    focusItem(treeItems()[0]);
  } else if (event.key === "ArrowDown") {
    event.preventDefault();
    focusItem(treeItems()[0]);
  }
});

map.addEventListener("click", (event) => {
  const target = event.target as HTMLElement;
  if (target.closest(".tm-centre")) {
    const focus = tree?.focus;
    if (!focus || gone) return;
    const general = generalAt(target);
    if (general) {
      if (event.shiftKey) traceFrom(general.token);
      // The second click of a double click is the trace's.
      else if (event.detail < 2) post({ type: "open", source: general.source, name: true });
      return;
    }
    const type = focus.element.types[typeAt(target)];
    if (type) post({ type: "open", source: type.source, name: true });
    else post({ type: "open", source: focus.relation?.source ?? focus.element.source, name: focus.element.name !== null });
    return;
  }
  const item = target.closest<HTMLElement>("[role=treeitem]");
  if (!item) return;
  focusItem(item);
  const act = target.closest<HTMLElement>("[data-act]")?.dataset.act;
  const key = item.dataset.key as string;
  if (item.dataset.section) toggleSection(item.dataset.section as SectionName);
  else if (act === "more") showMore(item);
  else if (act === "relation") select(key, (rowsByKey.get(key) as { relation: TraceRelationLabel }).relation.source, false);
  else if (act === "type") openType(key, typeAt(target));
  else if (act === "trace") traceFrom(rowsByKey.get(key)?.token as string);
  else if (target.closest(".tm-twist")) toggleRow(item);
  // The second click of a double click is the trace's.
  else if (event.detail < 2) openRow(key);
});
map.addEventListener("dblclick", (event) => {
  const target = event.target as HTMLElement;
  const general = generalAt(target);
  if (general && !gone) return traceFrom(general.token);
  const item = target.closest<HTMLElement>(".tm-row");
  const token = item && rowsByKey.get(item.dataset.key as string)?.token;
  if (token && !target.closest("[data-act], .tm-twist")) traceFrom(token);
});

map.addEventListener("keydown", (event) => {
  if (event.altKey || event.ctrlKey || event.metaKey) return;
  const items = treeItems();
  const item = (event.target as HTMLElement).closest<HTMLElement>("[role=treeitem]");
  const index = item ? items.indexOf(item) : -1;
  if (!item || index < 0) return;
  const expanded = item.getAttribute("aria-expanded");
  const toggle = () => (item.dataset.section ? toggleSection(item.dataset.section as SectionName) : toggleRow(item));
  switch (event.key) {
    case "ArrowDown":
      focusItem(items[index + 1]);
      break;
    case "ArrowUp":
      focusItem(items[index - 1]);
      break;
    case "Home":
      focusItem(items[0]);
      break;
    case "End":
      focusItem(items[items.length - 1]);
      break;
    case "ArrowRight":
      if (expanded === "false") toggle();
      else if (expanded === "true") focusItem(items[index + 1]);
      break;
    case "ArrowLeft":
      if (expanded === "true") toggle();
      else {
        const level = Number(item.getAttribute("aria-level"));
        focusItem(items.slice(0, index).reverse().find((other) => Number(other.getAttribute("aria-level")) < level));
      }
      break;
    case " ":
      if (expanded === null) return;
      toggle();
      break;
    case "Enter": {
      const key = item.dataset.key as string;
      if (item.dataset.section) toggle();
      else if (item.dataset.act === "more") showMore(item);
      else if (event.shiftKey) {
        const token = rowsByKey.get(key)?.token;
        if (token) traceFrom(token);
      } else openRow(key);
      break;
    }
    case "F12":
      openType(item.dataset.key as string, 0);
      break;
    default:
      return;
  }
  event.preventDefault();
});
window.addEventListener("keydown", (event) => {
  if (event.altKey && (event.key === "ArrowLeft" || event.key === "ArrowRight")) {
    event.preventDefault();
    go(event.key === "ArrowLeft" ? -1 : 1);
  }
});

// The panel takes the keyboard (its command, `F6`, `Tab` from the workbench): the tree has it.
window.addEventListener("focus", () =>
  setTimeout(() => {
    if (document.activeElement === document.body) treeItems().find((item) => item.tabIndex === 0)?.focus({ preventScroll: true });
  }),
);

window.addEventListener("message", (event: MessageEvent<TraceMapHostMessage>) => {
  const message = event.data;
  switch (message.type) {
    case "focus":
      return void show(message);
    case "levels":
      return answer(message);
    case "missing":
      return skip(message.token);
    case "gone":
      generation += 1;
      gone = true;
      return draw();
    case "waiting":
      document.body.classList.toggle("tm-waiting", message.waiting);
      return tree ? undefined : draw();
    case "problem":
      returning = undefined;
      return say(message.text);
  }
});

function paintTheme(): void {
  const light = document.body.classList.contains("vscode-light") || document.body.classList.contains("vscode-high-contrast-light");
  for (const [name, colour] of Object.entries(MATRIX_COLOURS[light ? "light" : "dark"])) {
    document.body.style.setProperty(`--tm-${name}`, colour);
  }
}
new MutationObserver(paintTheme).observe(document.body, { attributes: true, attributeFilter: ["class"] });
paintTheme();
draw();
post({ type: "ready" });
