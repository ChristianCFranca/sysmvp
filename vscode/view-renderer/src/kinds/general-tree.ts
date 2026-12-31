// A General View rendered as a tree diagram (SysML 9.2.19.2.4) that says whether to show
// compartments, `render Views::asTreeDiagram { attribute showCompartments = false; }`, when it
// exposes elements by name that trace to each other: the view specification's `tree` says which, and
// how. A tree diagram that does not say so is drawn as every other General View. The specification
// asks for a tree and leaves its arrangement to the tool. This one reads from the reasons down:
//
// - Each element an `expose` names is a box of its own, also inside a drawn owner, which holds it
//   by a diamond (8.2.3.6). Nothing else is: a part that no `expose` names stays a line of its
//   owner's compartments.
// - Of two related elements, the one that is the reason for the other is above it: a requirement
//   above what satisfies it, a concern above the requirement that frames it.
// - A relationship that holds between two boxes but is declared on neither, such as a satisfy that
//   a usage has from its definition, is drawn between them all the same.
// - An element that is only related to one other, without being its reason or its consequence, is
//   beside it.
import type { TraceKindName } from "../../../src/generated/view-specification/TraceKindName.ts";
import { nodeSource } from "../input.ts";
import type { BuildContext } from "../registry.ts";
import { run, type SceneEdge, type SceneNode } from "../scene.ts";

export interface Tree {
  /** The product nodes the view exposes by name, in the order of the exposes. */
  apart: number[];
  /** `link` is the place in the links of the specification. */
  links: { upper: number; lower: number; kind: TraceKindName; link: number }[];
  /** The one of `apart` that a product node is an occurrence of: `sensor` for the end of
   * `satisfy accuracy by station.sensor`. */
  boxOf(index: number): number | undefined;
}

/** The tree `context`'s view asks for, or `undefined` when its elements have no relationship. */
export function treeOf(context: BuildContext): Tree | undefined {
  const spec = context.input.specification?.tree;
  if (!spec || spec.links.length === 0) return undefined;
  const key = (source: { uri: string; range: readonly number[] }) => `${source.uri}:${source.range.join(":")}`;
  const { nodes, exposedRoots } = context.projection;
  const places = new Map<string, number>();
  // An element may be in the product at several places: the one it was exposed at comes first, then
  // the one in its own owner, and last those of the elements that inherit it.
  const inherited = new Set(nodes.flatMap(({ compartments }) => compartments.flatMap(({ provenance, members }) => (provenance === "inherited" ? members : []))));
  const own = [...nodes.keys()].filter((index) => !inherited.has(index));
  for (const index of [...exposedRoots, ...own, ...inherited]) {
    const source = nodeSource(context.product, index);
    if (source && !places.has(key(source))) places.set(key(source), index);
  }
  const keys = new Set(spec.elements.map(key));
  const at = spec.elements.map((element) => places.get(key(element)));
  return {
    apart: [...new Set(at.filter((index) => index !== undefined))],
    links: spec.links.flatMap(({ upper, lower, kind }, link) => {
      const [above, below] = [at[upper], at[lower]];
      return above === undefined || below === undefined || above === below ? [] : [{ upper: above, lower: below, kind, link }];
    }),
    boxOf(index) {
      const source = nodeSource(context.product, index);
      return source && keys.has(key(source)) ? places.get(key(source)) : undefined;
    },
  };
}

/** The relationships that say nothing about which end is the reason. */
const LATERAL: ReadonlySet<TraceKindName> = new Set<TraceKindName>(["dependency", "connection"]);

/** The edges that already draw a relationship, by its kind: product edge kinds, `membership` for a
 * diamond, and the keyword of an arrow the view adds. */
const DRAWN_BY: Record<TraceKindName, readonly string[]> = {
  perform: ["perform", "membership"],
  exhibit: ["exhibit", "membership"],
  call: ["perform", "exhibit", "membership"],
  include: ["include-use-case", "membership"],
  allocation: ["allocate"],
  refinement: ["dependency"],
  satisfy: ["satisfy"],
  "not-satisfy": ["not-satisfy"],
  derivation: ["derivation"],
  frame: ["frame", "membership"],
  verification: ["verify"],
  subrequirement: ["require", "membership"],
  step: ["membership"],
  usage: ["typing"],
  specialization: ["specializes", "subsetting", "reference-subsetting", "redefinition"],
  dependency: ["dependency"],
  connection: ["connector"],
};

/** How a relationship is drawn that no product edge draws: its line, its keyword, and whether the
 * arrow points to the reason or away from it. */
const LINES: Record<TraceKindName, { style: string; keyword?: string; to: "upper" | "lower" }> = {
  perform: { style: "relationship", keyword: "perform", to: "upper" },
  exhibit: { style: "relationship", keyword: "exhibit", to: "upper" },
  call: { style: "relationship", keyword: "perform", to: "lower" },
  include: { style: "relationship", keyword: "include", to: "lower" },
  allocation: { style: "dependency", keyword: "allocate", to: "lower" },
  refinement: { style: "dependency", keyword: "#refinement", to: "upper" },
  satisfy: { style: "dependency", keyword: "satisfy", to: "upper" },
  "not-satisfy": { style: "dependency", keyword: "not satisfy", to: "upper" },
  derivation: { style: "derivation", keyword: "#derivation", to: "lower" },
  frame: { style: "requirement-frame", keyword: "frame", to: "upper" },
  verification: { style: "dependency", keyword: "verify", to: "upper" },
  subrequirement: { style: "composite-membership", to: "lower" },
  step: { style: "composite-membership", to: "lower" },
  usage: { style: "feature-typing", to: "upper" },
  specialization: { style: "subsetting", to: "upper" },
  dependency: { style: "dependency", to: "upper" },
  connection: { style: "connection", to: "upper" },
};

/**
 * Whether an edge of `kind` that belongs to what a box holds is drawn at the box. In other views it
 * always is. Here the part that satisfies a requirement has a box of its own when the view exposes
 * it, its owner satisfies nothing, and a binding between their attributes traces nothing.
 */
export function isTraced(tree: Tree, kind: string, a: number, b: number): boolean {
  return tree.links.some(({ upper, lower, kind: link }) => ((upper === a && lower === b) || (upper === b && lower === a)) && DRAWN_BY[link].includes(kind));
}

const pair = (a: string, b: string) => (a < b ? `${a}|${b}` : `${b}|${a}`);

/**
 * The boxes and lines of a General View arranged as `tree`: the missing relationships added, every
 * reason above, and what is only related beside. `kindOf` names what an edge draws, as `DRAWN_BY`
 * spells it.
 */
export function arrangeTree(tree: Tree, nodes: SceneNode[], edges: SceneEdge[], kindOf: (edge: SceneEdge) => string | undefined): { nodes: SceneNode[]; edges: SceneEdge[] } {
  const boxes = new Map(nodes.flatMap((node) => (node.ref?.node === undefined ? [] : [[node.ref.node, node.id] as const])));
  const drawn = new Map<string, Set<string>>();
  for (const edge of edges) {
    const kinds = drawn.get(pair(edge.source, edge.target)) ?? new Set();
    const kind = kindOf(edge);
    if (kind) kinds.add(kind);
    drawn.set(pair(edge.source, edge.target), kinds);
  }
  const all = [...edges];
  const upperOf = new Map<string, string>();
  const lateral = new Set<string>();
  tree.links.forEach(({ upper, lower, kind, link }) => {
    const [above, below] = [boxes.get(upper), boxes.get(lower)];
    if (!above || !below) return;
    const ends = pair(above, below);
    if (LATERAL.has(kind)) lateral.add(ends);
    // Two elements may each be a reason for the other; the first relationship decides.
    else if (!upperOf.has(ends)) upperOf.set(ends, above);
    const kinds = drawn.get(ends) ?? new Set();
    // Between two boxes that some line already relates, a dependency or a connection was drawn as
    // its own notation wants it: with a dot in between, for three ends or more.
    if (DRAWN_BY[kind].some((each) => kinds.has(each)) || kind === "connection") return;
    const line = LINES[kind];
    drawn.set(ends, new Set([...kinds, DRAWN_BY[kind][0]]));
    all.push({
      id: `t${link}`,
      ...(line.to === "upper" ? { source: below, target: above } : { source: above, target: below }),
      style: line.style,
      labels: line.keyword ? [{ line: [run(`«${line.keyword}»`, "edgeKeyword")] }] : [],
      ref: { link },
    });
  });
  const beside = besideOf(nodes, all, (a, b) => lateral.has(pair(a, b)) && !upperOf.has(pair(a, b)));
  return {
    nodes: nodes.map((node) => (beside.has(node.id) ? { ...node, beside: beside.get(node.id)! } : node)),
    edges: all.map((edge) => {
      const upper = upperOf.get(pair(edge.source, edge.target));
      return upper === undefined || upper === edge.source ? edge : { ...edge, against: true };
    }),
  };
}

/** The boxes whose every line goes to one other box and only relates the two, with that other. */
function besideOf(nodes: readonly SceneNode[], edges: readonly SceneEdge[], related: (a: string, b: string) => boolean): Map<string, string> {
  const others = new Map<string, Set<string>>();
  for (const { source, target } of edges) {
    for (const [from, to] of [[source, target], [target, source]]) others.set(from, (others.get(from) ?? new Set()).add(to));
  }
  const alone = new Set(nodes.filter((node) => node.children.length === 0 && node.ports.length === 0).map((node) => node.id));
  const beside = new Map<string, string>();
  const hosts = new Set<string>();
  // The last ones first: of two boxes that only relate to each other, the view exposes the one it is
  // about before the other.
  for (const { id } of [...nodes].reverse()) {
    const [host, ...more] = others.get(id) ?? [];
    if (host === undefined || more.length > 0 || hosts.has(id) || beside.has(host)) continue;
    if (!alone.has(id) || !alone.has(host) || !related(id, host)) continue;
    beside.set(id, host);
    hosts.add(host);
  }
  return beside;
}
