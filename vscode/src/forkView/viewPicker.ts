// The view picker's model: search, the package tree and the elements each view shows. Pure, so
// the webview, the extension host and the unit tests share it; no `vscode` and no DOM here.
import type { DiagramProduct } from "../generated/diagram-product/DiagramProduct";
import type { ViewKind } from "../generated/diagram-product/ViewKind";
import type { ForkViewOption } from "./forkViewProtocol";

/** What the picker says about each view kind, and the words a search may name it by. */
export const VIEW_KINDS: Readonly<Record<ViewKind, { label: string; aliases: readonly string[] }>> = {
  "general-view": { label: "General", aliases: ["general", "geral", "gv", "bdd", "structure", "estrutura"] },
  "interconnection-view": { label: "Interconnection", aliases: ["interconnection", "interconexao", "iv", "ibd", "internal"] },
  "action-flow-view": { label: "Action flow", aliases: ["action", "acao", "flow", "fluxo", "afv", "activity", "atividade"] },
  "state-transition-view": { label: "State transition", aliases: ["state", "estado", "transition", "transicao", "stv", "stm"] },
  "sequence-view": { label: "Sequence", aliases: ["sequence", "sequencia", "sv", "sd"] },
  "browser-view": { label: "Browser", aliases: ["browser", "tree", "arvore", "bv"] },
  "grid-view": { label: "Grid", aliases: ["grid", "table", "tabela", "matrix", "matriz", "grv"] },
  "geometry-view": { label: "Geometry", aliases: ["geometry", "geometria", "gev"] },
};

export function kindLabel(kind: ViewKind): string {
  return VIEW_KINDS[kind].label;
}

/** Lower case, without accents or quotes, so "Portão" and "'portao'" both match "portao". */
export function normalize(text: string): string {
  return text.normalize("NFD").replace(/[\u0300-\u036f']/g, "").toLowerCase();
}

/** `name` normalized one character at a time, with where each normalized character came from,
 * so matches found in the normalized text can be marked in the authored name. */
function normalizedWithOrigin(name: string): { text: string; origin: number[] } {
  let text = "";
  const origin: number[] = [];
  let offset = 0;
  for (const char of name) {
    const normal = normalize(char);
    text += normal;
    for (let i = 0; i < normal.length; i += 1) origin.push(offset);
    offset += char.length;
  }
  return { text, origin };
}

/** Where a word starts inside a name: after a separator, at a capital after a lower case letter,
 * or where letters and digits meet (`fluxoAbertura`, `fluxo_abertura`, `req01`). */
function wordStarts(name: string): Set<number> {
  const starts = new Set<number>([0]);
  for (let i = 1; i < name.length; i += 1) {
    const previous = name[i - 1];
    const char = name[i];
    const separator = !/[\p{L}\p{N}]/u.test(previous) && /[\p{L}\p{N}]/u.test(char);
    const camel = /\p{Ll}/u.test(previous) && /\p{Lu}/u.test(char);
    const digits = /\p{N}/u.test(previous) !== /\p{N}/u.test(char) && /[\p{L}\p{N}]/u.test(previous) && /[\p{L}\p{N}]/u.test(char);
    if (separator || camel || digits) starts.add(i);
  }
  return starts;
}

/** A search result: how well the view matched and which characters of its name matched. */
export type ViewMatch = { view: ForkViewOption; score: number; marks: Array<[number, number]> };

/** Matches one view against a query: every word of the query must match its name, its package
 * or its kind. A name match counts most, a prefix or a word start more than a middle, and a
 * scattered match of the letters (`fab` in `fluxoAbertura`) least. `undefined`: no match. */
export function matchView(view: ForkViewOption, query: string): ViewMatch | undefined {
  const tokens = normalize(query).split(/\s+/).filter((token) => token.length > 0);
  if (tokens.length === 0) return { view, score: 0, marks: [] };
  const name = normalizedWithOrigin(view.name);
  const starts = wordStarts(view.name);
  const segments = view.namespaces.map((namespace) => normalize(namespace.name));
  const aliases = VIEW_KINDS[view.kind].aliases;
  let score = 0;
  const marks: Array<[number, number]> = [];
  for (const token of tokens) {
    let best = 0;
    let mark: Array<[number, number]> = [];
    const at = name.text.indexOf(token);
    if (at >= 0) {
      // Prefer an occurrence at a word start over the first one.
      let wordAt = -1;
      for (let from = at; from >= 0; from = name.text.indexOf(token, from + 1)) {
        if (starts.has(name.origin[from])) {
          wordAt = from;
          break;
        }
      }
      const found = wordAt >= 0 ? wordAt : at;
      best = found === 0 ? 100 : wordAt >= 0 ? 80 : 60;
      mark = [[name.origin[found], name.origin[found + token.length - 1] + 1]];
    }
    if (best < 45) {
      const segment = segments.find((candidate) => candidate.startsWith(token));
      if (segment !== undefined) best = 45;
      else if (segments.some((candidate) => candidate.includes(token))) best = Math.max(best, 40);
    }
    if (best < 35 && aliases.some((alias) => alias.startsWith(token))) best = 35;
    if (best === 0) {
      // The letters in order, anywhere in the name.
      const scattered: number[] = [];
      let from = 0;
      for (const char of token) {
        const found = name.text.indexOf(char, from);
        if (found < 0) break;
        scattered.push(found);
        from = found + 1;
      }
      if (scattered.length === token.length && token.length > 1) {
        best = 20;
        mark = scattered.map((index) => [name.origin[index], name.origin[index] + 1] as [number, number]);
      }
    }
    if (best === 0) return undefined;
    score += best;
    marks.push(...mark);
  }
  return { view, score, marks: mergeMarks(marks) };
}

function mergeMarks(marks: Array<[number, number]>): Array<[number, number]> {
  const sorted = [...marks].sort((a, b) => a[0] - b[0]);
  const merged: Array<[number, number]> = [];
  for (const [start, end] of sorted) {
    const last = merged[merged.length - 1];
    if (last && start <= last[1]) last[1] = Math.max(last[1], end);
    else merged.push([start, end]);
  }
  return merged;
}

const collator = new Intl.Collator(undefined, { numeric: true, sensitivity: "base" });

/** The views a query finds, best first; shorter names first among equals. */
export function searchViews(views: readonly ForkViewOption[], query: string): ViewMatch[] {
  return views
    .map((view) => matchView(view, query))
    .filter((match): match is ViewMatch => match !== undefined)
    .sort((a, b) => b.score - a.score || a.view.name.length - b.view.name.length || collator.compare(a.view.name, b.view.name));
}

/** One row of the package tree. A package lists its packages, then its views, by name. `path` is
 * the qualified name of the innermost package of the group. */
export type PickerTreeNode =
  | { type: "package"; path: string; label: string; count: number; children: PickerTreeNode[] }
  | { type: "view"; view: ForkViewOption };

/** Between the packages of a path, as the Traceability Tree writes one. */
const PATH_SEPARATOR = " › ";

/** The packages that own a view, outermost first, for the lists that do not show them as groups. */
export function packagePath(view: Pick<ForkViewOption, "namespaces">): string {
  return view.namespaces.map(({ name }) => name).join(PATH_SEPARATOR);
}

type Trie = { name: string; qualifiedName: string; packages: Map<string, Trie>; views: ForkViewOption[] };

/** The views grouped by the namespaces that own them, as the model declares them: a view is
 * always below its package, also when it is the only one. A chain of packages that hold nothing
 * but the next one reads as one group (`A › B`). Groups are identified by qualified name. */
export function buildTree(views: readonly ForkViewOption[]): PickerTreeNode[] {
  const root: Trie = { name: "", qualifiedName: "", packages: new Map(), views: [] };
  for (const view of views) {
    let node = root;
    for (const namespace of view.namespaces) {
      let next = node.packages.get(namespace.qualifiedName);
      if (!next) {
        next = { name: namespace.name, qualifiedName: namespace.qualifiedName, packages: new Map(), views: [] };
        node.packages.set(namespace.qualifiedName, next);
      }
      node = next;
    }
    node.views.push(view);
  }
  return children(root);
}

function count(node: Trie): number {
  let total = node.views.length;
  for (const child of node.packages.values()) total += count(child);
  return total;
}

function children(node: Trie): PickerTreeNode[] {
  const packages: Array<Extract<PickerTreeNode, { type: "package" }>> = [];
  const views: Array<Extract<PickerTreeNode, { type: "view" }>> = node.views.map((view) => ({ type: "view", view }));
  for (const child of node.packages.values()) {
    let group = child;
    const labels = [group.name];
    while (group.views.length === 0 && group.packages.size === 1) {
      group = [...group.packages.values()][0];
      labels.push(group.name);
    }
    packages.push({ type: "package", path: group.qualifiedName, label: labels.join(PATH_SEPARATOR), count: count(group), children: children(group) });
  }
  packages.sort((a, b) => collator.compare(a.label, b.label));
  views.sort((a, b) => collator.compare(a.view.name, b.view.name));
  return [...packages, ...views];
}

/** Up to this many views, every group starts open. */
const OPEN_ALL_GROUPS = 24;

/** Whether a group is open before its reader opens or closes it. In a long list only these are:
 * one that leads to the view on screen, and one whose single view would cost a click to see. */
export function opensAtFirst(group: Extract<PickerTreeNode, { type: "package" }>, total: number, current: ForkViewOption | undefined): boolean {
  return total <= OPEN_ALL_GROUPS || group.count === 1 || (!!current && ancestorPaths(current).includes(group.path));
}

/** The groups that lead to a view, as `buildTree` paths: the groups to open to show it. */
export function ancestorPaths(view: ForkViewOption): string[] {
  return view.namespaces.map((namespace) => namespace.qualifiedName);
}

/** Where a view shows a model element: the element's name as declared in a workspace file. */
export type ShownElement = { uri: string; range: [number, number, number, number] };

/** The workspace elements a view's product draws, as boxes or as members listed inside them.
 * Library elements are left out: the cursor is never in them. */
export function shownElements(product: DiagramProduct): ShownElement[] {
  const shown: ShownElement[] = [];
  const seen = new Set<number>();
  for (const node of product.projection.nodes) {
    if (seen.has(node.source)) continue;
    seen.add(node.source);
    const source = product.sources[node.source];
    const document = source ? product.documents[source.document] : undefined;
    if (!source || !document || document.sourceDomain !== "workspace") continue;
    shown.push({ uri: document.uri, range: source.range });
  }
  return shown;
}

/** A declaration enclosing the editor's cursor, by the span of its name (0-based). */
export type Declaration = { name: string; line: number; start: number; end: number };

/** Which views show the elements of each document, by where the elements' names start. */
export class ShownIndex {
  private readonly documents = new Map<string, Map<number, Array<{ start: number; handle: string }>>>();

  /** `uri` must be in the form the lookups use. */
  add(uri: string, range: ShownElement["range"], handle: string): void {
    const lines = this.documents.get(uri) ?? new Map<number, Array<{ start: number; handle: string }>>();
    this.documents.set(uri, lines);
    const entries = lines.get(range[0]) ?? [];
    lines.set(range[0], entries);
    entries.push({ start: range[1], handle });
  }

  /** The views showing the element a declaration declares: an element whose name starts within
   * the declaration's name. */
  showing(uri: string, declaration: Declaration): string[] {
    const entries = this.documents.get(uri)?.get(declaration.line) ?? [];
    const end = Math.max(declaration.end, declaration.start + 1);
    return [...new Set(entries.filter((entry) => entry.start >= declaration.start && entry.start < end).map((entry) => entry.handle))].sort();
  }
}

/** The element followed at the cursor: the innermost enclosing declaration that some view
 * shows, with those views; the innermost declaration and no views when none does; `null` when
 * the cursor is in no declaration. `chain` is innermost first. */
export function followedElement(index: ShownIndex, uri: string, chain: readonly Declaration[]): { element: string | null; handles: string[] } {
  for (const declaration of chain) {
    const handles = index.showing(uri, declaration);
    if (handles.length > 0) return { element: declaration.name, handles };
  }
  return { element: chain[0]?.name ?? null, handles: [] };
}
