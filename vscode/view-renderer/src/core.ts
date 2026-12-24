// The core module: the shapes, ports, edge styles and edge notations every view shares, and the
// generic drawing for view kinds no module claims yet.
import { drawnEdgeKind, genericContent, prefixKeywords } from "./generic.ts";
import type { EdgeNotation, RendererModule, ViewKindModule } from "./registry.ts";
import { run } from "./scene.ts";
import { CORE_SHAPES } from "./paint/shapes.ts";
import { CORE_EDGE_STYLES, corePort } from "./paint/edges.ts";
import type { ViewKind } from "./input.ts";

/** Product edge kinds and the style each is drawn with by default. */
const EDGE_STYLES: Record<string, string> = {
  connector: "connection",
  flow: "flow",
  successionFlow: "succession-flow",
  succession: "succession",
  transition: "transition",
  "initial-state": "transition",
  specializes: "specialization",
  bind: "binding",
};

/** Relationship kinds drawn as a dashed dependency with their keyword (8.2.3.x). */
const DEPENDENCY_KEYWORDS: Record<string, string> = {
  satisfy: "satisfy",
  notSatisfy: "not satisfy",
  verify: "verify",
  derivation: "derive",
  allocate: "allocate",
  perform: "perform",
};

const coreEdges: EdgeNotation = {
  id: "core.edges",
  appliesTo: () => true,
  decorate(draft, edge, _index, context) {
    const style = EDGE_STYLES[drawnEdgeKind(edge, context.projection.nodes)];
    if (style === "binding") return { ...draft, style, labels: [{ line: [run("=", "edgeLabel")] }] };
    if (style) return { ...draft, style };
    if (edge.kind === "dependency") {
      // The standard notation (8.2.3.3) is a plain dashed arrow. The prefix keywords, written as on
      // a derivation connection, tell a `#refinement` from any other dependency.
      const keywords = prefixKeywords(context.projection, edge.origin);
      const label = keywords.map((keyword) => `#${keyword}`).join(" ");
      return { ...draft, style: "dependency", labels: label ? [{ line: [run(`«${label}»`, "edgeKeyword")] }] : [] };
    }
    if (edge.kind in DEPENDENCY_KEYWORDS) {
      return { ...draft, style: "dependency", labels: [{ line: [run(`«${DEPENDENCY_KEYWORDS[edge.kind]}»`, "edgeKeyword")] }] };
    }
    return { ...draft, style: "relationship", labels: [{ line: [run(`«${edge.kind}»`, "edgeKeyword")] }] };
  },
};

/** Kinds the fork renderer has no dedicated module for; drawn generically and said so. */
const GENERIC_KINDS: ViewKind[] = ["sequence-view", "browser-view", "grid-view", "geometry-view"];

const genericKinds: ViewKindModule[] = GENERIC_KINDS.map((kind) => ({
  kind,
  build(context) {
    const content = genericContent(context, { depth: 0 });
    return { ...content, notices: [`This renderer draws ${kind} generically; its dedicated notation is not implemented yet.`] };
  },
}));

export const coreModule: RendererModule = {
  id: "core",
  kinds: genericKinds,
  edges: [coreEdges],
  shapes: CORE_SHAPES,
  ports: [corePort],
  edgeStyles: CORE_EDGE_STYLES,
};
