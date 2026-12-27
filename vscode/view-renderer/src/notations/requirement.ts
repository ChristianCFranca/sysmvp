// Requirement notation, in whatever view draws requirements and concerns.
//
// SysML v2 clauses this module follows:
// - 8.2.3.21 Requirements graphical notation and Table 20: `«requirement def»` / `«requirement»` /
//   `«concern def»` / `«concern»` name compartments (`OccurrenceUsagePrefix`, so a prefix metadata
//   keyword reads `«#sysReq requirement»`), `definition-name-with-alias` / `usage-name-with-alias`
//   (`<shortName> name : Type`), and the `subject`, `actors`, `stakeholders`, `frames`,
//   `require constraints` and `assume constraints` compartments.
// - 8.2.3.4 `documentation-compartment` (`doc`): 7.21.2 makes a requirement's documentation its
//   text and its short name its ID.
// - 8.2.3.21 `frame-edge` (solid, open arrowhead at the concern usage, `«frame»`), for `frame c;`.
//   A concern the requirement declares itself (`frame concern c : C;`) is a member, listed in the
//   `frames` compartment: the specification draws no edge to a concern definition.
// - 8.2.3.21 `satisfy-edge` (dashed, open arrowhead at the requirement, `«satisfy»`), 8.2.3.24
//   verify (`«verify»`), and 9.6 RequirementDerivation: a `#derivation` connection drawn as a
//   line from the `#original` end to each `#derive` end, its arrowhead on the derived end.
// - Table 26: a metadata compartment line names the metadata definition.
//
// Every fact comes from the product: `shortName`, `documentation`, `requirementConstraintKind`,
// `requiredConstraintText` / `assumedConstraintText`, `prefixKeyword` and the `frames`
// compartment. Nothing here reads a name to decide what an element is.
import { childrenOf, compartmentsOf, documentationLines, edgeElementNodes, keywordLine, keywordOf, memberLine, nameLine, prefixKeywords, typeLabels } from "../generic.ts";

export { keywordLine, prefixKeywords };
import type { ProductNode, Projection } from "../input.ts";
import type { BuildContext, EdgeNotation, ElementNotation, MeasureContext, RendererModule, ShapePainter } from "../registry.ts";
import { run, type SceneCompartment, type SceneNode, type TextLine } from "../scene.ts";
import { boxPainter, wrappingBox } from "../paint/shapes.ts";
import { lineStyle } from "../paint/edges.ts";

/** Metaclasses this notation draws. */
export const REQUIREMENT_METACLASSES: ReadonlySet<string> = new Set([
  "RequirementDefinition",
  "RequirementUsage",
  "ConcernDefinition",
  "ConcernUsage",
]);

/** The requirement shape for each core box shape. */
const SHAPES: Record<string, string> = {
  usage: "requirement-usage",
  definition: "requirement-definition",
  reference: "requirement-reference",
};

/** Compartments drawn first, in this order; the rest follow in product order. */
const LEADING = ["doc", "subject", "actors", "stakeholders", "frames", "require constraints", "assume constraints", "constraints"];
/** Compartments drawn last, in this order. */
const TRAILING = ["metadata", "members"];

/** `<SYS-01> windSpeedRange : Type`: the name line, with the short name first when declared. */
export function idNameLine(node: ProductNode): TextLine {
  const line = nameLine(node);
  if (!node.shortName) return line;
  return [run(`<${node.shortName}>`, "shortName"), run(" ", "name"), ...line];
}

/** A constraint member: its expression when anonymous, else `name : Type`. */
function constraintLine(context: BuildContext, index: number, inherited: boolean): TextLine {
  const node = context.projection.nodes[index];
  const expression = node.name ? undefined : (node.requiredConstraintText ?? node.assumedConstraintText);
  if (!expression) return memberLine(context, index, inherited);
  return [...(inherited ? [run("^", "memberType")] : []), run(expression, "constraintText")];
}

/** A metadata compartment line names the metadata definition (Table 26). */
function metadataLine(context: BuildContext, index: number, inherited: boolean): TextLine {
  const node = context.projection.nodes[index];
  const types = typeLabels(node);
  if (node.name || types.length === 0) return memberLine(context, index, inherited);
  return [...(inherited ? [run("^", "memberType")] : []), run(types.join(", "), "member")];
}

function constraintTitle(node: ProductNode): string {
  switch (node.requirementConstraintKind) {
    case "requirement":
      return "require constraints";
    case "assumption":
      return "assume constraints";
    default:
      return "constraints";
  }
}

/** The compartments of a requirement or concern, rebuilt from the product in 8.2.3.21's order. */
export function requirementCompartments(draft: SceneNode, node: ProductNode, context: BuildContext): SceneCompartment[] {
  const nodes = context.projection.nodes;
  // Members already drawn as nested boxes or ports, and relationships drawn as edges, are not
  // listed again (the generic builder's rule).
  const shown = new Set<number>([
    ...draft.children.map((child) => child.ref?.node).filter((index): index is number => index !== undefined),
    ...draft.ports.map((port) => port.ref?.node).filter((index): index is number => index !== undefined),
    ...edgeElementNodes(context.projection.edges),
  ]);
  const byTitle = new Map<string, TextLine[]>();
  const add = (title: string, line: TextLine) => {
    const lines = byTitle.get(title) ?? [];
    lines.push(line);
    byTitle.set(title, lines);
  };
  const docs = documentationLines(node.documentation ?? []);
  if (docs.length > 0) byTitle.set("doc", docs);
  for (const { kind, members } of compartmentsOf(context.projection, node)) {
    for (const { index, inherited } of members) {
      if (shown.has(index)) continue;
      const member = nodes[index];
      // The doc compartment shows the documentation; the keyword line shows prefix metadata.
      if (member.metaclass === "Documentation" || member.prefixKeyword !== undefined) continue;
      if (kind === "constraints") add(constraintTitle(member), constraintLine(context, index, inherited));
      else if (kind === "metadata") add("metadata", metadataLine(context, index, inherited));
      else add(kind, memberLine(context, index, inherited));
    }
  }
  const middle = [...byTitle.keys()].filter((title) => !LEADING.includes(title) && !TRAILING.includes(title));
  return [...LEADING, ...middle, ...TRAILING]
    .filter((title) => byTitle.has(title))
    .map((title) => ({ title, lines: byTitle.get(title)! }));
}

const requirementElements: ElementNotation = {
  id: "requirement.elements",
  appliesTo: (node) => REQUIREMENT_METACLASSES.has(node.metaclass),
  decorate(draft, node, index, context) {
    return {
      ...draft,
      shape: SHAPES[draft.shape] ?? draft.shape,
      header: [keywordLine(node, prefixKeywords(context.projection, index)), idNameLine(node)],
      compartments: requirementCompartments(draft, node, context),
    };
  },
};

/** `«satisfy»`, `«not satisfy»`, `«verify»`: dashed, open arrowhead at the requirement. */
const TRACE_KEYWORDS: Record<string, string> = {
  satisfy: "satisfy",
  notSatisfy: "not satisfy",
  verify: "verify",
};

/**
 * Whether a satisfy's claim holds, under its keyword. SysML has no notation for it (8.2.3.21 draws
 * only the keyword), so it is said in words, and an undecided claim adds nothing.
 */
export function verdictLines(node: ProductNode | undefined): TextLine[] {
  const holds = node?.satisfaction?.claimHolds ?? null;
  if (holds === null) return [];
  return [[holds ? run("holds", "verdictMet") : run("does not hold", "verdictUnmet")]];
}

const traceEdges: EdgeNotation = {
  id: "requirement.trace",
  appliesTo: (edge) => edge.kind in TRACE_KEYWORDS,
  decorate(draft, edge, _index, context) {
    const below = verdictLines(context.projection.nodes[edge.origin]);
    const line = [run(`«${TRACE_KEYWORDS[edge.kind]}»`, "edgeKeyword")];
    return { ...draft, style: "dependency", labels: [below.length > 0 ? { line, below } : { line }] };
  },
};

/**
 * A derivation connection: one line from the original requirement to each derived one, labelled
 * with the connection's prefix keywords (`«#derivation»`) or, without one, `«derivation»`.
 */
const derivationEdges: EdgeNotation = {
  id: "requirement.derivation",
  appliesTo: (edge) => edge.kind === "derivation",
  decorate(draft, edge, _index, context) {
    const keywords = prefixKeywords(context.projection, edge.origin);
    const label = keywords.length > 0 ? keywords.map((keyword) => `#${keyword}`).join(" ") : "derivation";
    return { ...draft, style: "derivation", labels: [{ line: [run(`«${label}»`, "edgeKeyword")] }] };
  },
};

/** `frame-edge` (8.2.3.21): solid, open arrowhead at the concern usage that `frame c;` names. */
const frameEdges: EdgeNotation = {
  id: "requirement.frame",
  appliesTo: (edge) => edge.kind === "frame",
  decorate: (draft) => ({ ...draft, style: "requirement-frame", labels: [{ line: [run("«frame»", "edgeKeyword")] }] }),
};

const requirementShapes: ShapePainter[] = [
  wrappingBox(boxPainter({ id: "requirement-usage", palette: "usage", radius: (c) => c.tokens.radius.usage, stroke: (c) => c.tokens.stroke.usage, accent: true, shadow: true })),
  wrappingBox(boxPainter({ id: "requirement-definition", palette: "definition", radius: (c) => c.tokens.radius.definition, stroke: (c) => c.tokens.stroke.definition })),
  wrappingBox(boxPainter({ id: "requirement-reference", palette: "reference", radius: (c) => c.tokens.radius.usage, stroke: (c) => c.tokens.stroke.usage, dash: (c) => c.tokens.dash.reference })),
];

export const requirementModule: RendererModule = {
  id: "requirement",
  elements: [requirementElements],
  edges: [traceEdges, derivationEdges, frameEdges],
  shapes: requirementShapes,
  edgeStyles: [lineStyle({ id: "derivation", head: "open" }), lineStyle({ id: "requirement-frame", head: "open" })],
};
