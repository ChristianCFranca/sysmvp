// Use case notation (SysML v2 8.2.3.25 and Table 23 in 7.25.1; distinguished parameters 8.2.3.23),
// in whatever view draws use cases.
//
// - Use case definition: a box with square corners, `«use case def»`; use case usage: rounded,
//   `«use case»`; include use case usage: rounded, `«include use case»` (8.2.3.25). The objective
//   is a compartment titled `objective` with its documentation (Table 23).
// - Subject and actors (distinguished parameters, 8.2.3.23): the subject is a rounded box
//   `«subject»`, an actor a stick figure with its declaration under it (or the `«actor»` box when
//   the actor has members of its own to show). Both are drawn beside their use case and linked to
//   it by a plain line (`distinguished-parameter-link`), the shorthand of Table 23.
// - Include: a line with an open arrowhead and `«include»` from the including use case to the
//   included one (`include-use-case-relationship`, 8.2.3.25). An include use case usage is drawn
//   beside its owner with that edge; its own subject and actors stay in its compartments, since
//   they are the including use case's (7.25.1).
//
// Which node is an actor, a subject or an included use case comes from the product's typed
// edges (`case-actor`, `case-subject`, `include-use-case`), never from names.
import { nameLine } from "../generic.ts";
import type { ProductNode, Projection } from "../input.ts";
import { CORE_SHAPES, nodeGroup } from "../paint/shapes.ts";
import { lineStyle } from "../paint/edges.ts";
import { attrs, baselineOf, n, textLine } from "../paint/svg.ts";
import type { BuildContext, EdgeNotation, ElementNotation, MeasureContext, RendererModule, ShapePainter } from "../registry.ts";
import { run, type SceneCompartment, type SceneNode, type TextLine } from "../scene.ts";
import type { Palette } from "../tokens.ts";

const CASE_ACTOR = "case-actor";
const CASE_SUBJECT = "case-subject";
const INCLUDE_USE_CASE = "include-use-case";

/** The use case metaclasses and the keyword each is drawn with (8.2.3.25). */
const USE_CASE_KEYWORDS: Record<string, string> = {
  UseCaseDefinition: "use case def",
  UseCaseUsage: "use case",
  IncludeUseCaseUsage: "include use case",
};

/** The title of the objective compartment, which the use case shapes wrap to a width. */
const OBJECTIVE = "objective";

type ParameterRole = "actor" | "subject";

interface UseCaseFacts {
  /** Product node index of each case parameter and its role. */
  parameters: Map<number, ParameterRole>;
  /** Product node indices of use cases included by their owner (an `include-use-case` edge from the owner). */
  includedByOwner: Set<number>;
  /** Product node indices listed in an inherited compartment of their owner. */
  inherited: Set<number>;
  /** Product node index of each node, since `appliesTo` receives the node only. */
  indexOf: Map<ProductNode, number>;
}

const factsCache = new WeakMap<Projection, UseCaseFacts>();

function factsOf(projection: Projection): UseCaseFacts {
  const known = factsCache.get(projection);
  if (known) return known;
  const parameters = new Map<number, ParameterRole>();
  const includedByOwner = new Set<number>();
  for (const edge of projection.edges) {
    if (edge.kind === CASE_ACTOR) parameters.set(edge.source, "actor");
    else if (edge.kind === CASE_SUBJECT) parameters.set(edge.source, "subject");
    else if (edge.kind === INCLUDE_USE_CASE && projection.nodes[edge.target]?.owner === edge.source) includedByOwner.add(edge.target);
  }
  const inherited = new Set<number>();
  for (const node of projection.nodes) {
    for (const compartment of node.compartments) {
      if (compartment.provenance === "inherited") compartment.members.forEach((member) => inherited.add(member));
    }
  }
  const indexOf = new Map(projection.nodes.map((node, index) => [node, index] as const));
  const facts = { parameters, includedByOwner, inherited, indexOf };
  factsCache.set(projection, facts);
  return facts;
}

export const isUseCase = (node: ProductNode) => node.metaclass in USE_CASE_KEYWORDS;

/**
 * The role of a use case parameter drawn beside its use case. An included use case keeps its
 * parameters in compartments: they are the including use case's subject and actors (7.25.1).
 */
function parameterRole(index: number, context: BuildContext): ParameterRole | undefined {
  const facts = factsOf(context.projection);
  const role = facts.parameters.get(index);
  const owner = context.projection.nodes[index].owner;
  if (!role || owner === null || facts.includedByOwner.has(owner)) return undefined;
  return isUseCase(context.projection.nodes[owner]) ? role : undefined;
}

/** `name : Type`, with `^` before an inherited parameter (as in Table 23's shorthand). */
function parameterLine(node: ProductNode, index: number, context: BuildContext): TextLine {
  const line = nameLine(node);
  return factsOf(context.projection).inherited.has(index) ? [run("^", "type"), ...line] : line;
}

/**
 * The objective's text, after `^` when the use case inherits it, one line per paragraph: line breaks inside a documentation comment are
 * the author's wrapping, blank lines separate paragraphs. The shape wraps each paragraph to
 * `objectiveMaxW`.
 */
function objectiveCompartment(objective: string, prefix: string): SceneCompartment {
  const lines = `${prefix}${objective}`
    .split(/\n\s*\n/)
    .map((paragraph) => paragraph.split("\n").map((line) => line.trim()).filter((line) => line.length > 0).join(" "))
    .filter((paragraph) => paragraph.length > 0)
    .map((paragraph): TextLine => [run(paragraph, "member")]);
  return { title: OBJECTIVE, lines };
}

const useCaseElements: ElementNotation = {
  id: "use-case.case",
  appliesTo: (node) => isUseCase(node),
  decorate(draft, node, index, context) {
    // An include use case usage (8.2.3.25): the server marks it with an `include-use-case` edge
    // from its owner.
    const keyword = factsOf(context.projection).includedByOwner.has(index) ? "include use case" : USE_CASE_KEYWORDS[node.metaclass];
    const compartments = node.objective ? [objectiveCompartment(node.objective, node.objectiveIsInherited ? (node.objectiveIsName ? "^" : "^ ") : ""), ...draft.compartments] : draft.compartments;
    return {
      ...draft,
      shape: node.notationRole === "definition" ? "use-case-def" : "use-case",
      header: [[run(`«${keyword}»`, "keyword")], nameLine(node)],
      compartments,
    };
  },
  placement: (_node, index, context) => (factsOf(context.projection).includedByOwner.has(index) ? "beside" : undefined),
};

/** Subject and actors of a use case, drawn beside it (8.2.3.23, Table 23 shorthand). */
const distinguishedParameters: ElementNotation = {
  id: "use-case.distinguished-parameter",
  appliesTo: (node, context) => {
    const index = factsOf(context.projection).indexOf.get(node);
    return index !== undefined && parameterRole(index, context) !== undefined;
  },
  decorate(draft, node, index, context) {
    const role = parameterRole(index, context);
    if (role === "actor" && draft.children.length === 0 && draft.ports.length === 0 && draft.compartments.length === 0) {
      return { ...draft, shape: "actor", header: [parameterLine(node, index, context)] };
    }
    return { ...draft, shape: "usage", header: [[run(`«${role}»`, "keyword")], parameterLine(node, index, context)] };
  },
  placement: (_node, index, context) => (parameterRole(index, context) ? "beside" : undefined),
};

const parameterLinks: EdgeNotation = {
  id: "use-case.parameter-link",
  appliesTo: (edge) => edge.kind === CASE_ACTOR || edge.kind === CASE_SUBJECT,
  decorate: (draft) => ({ ...draft, style: "use-case-parameter", labels: [] }),
};

const includeEdges: EdgeNotation = {
  id: "use-case.include",
  appliesTo: (edge) => edge.kind === INCLUDE_USE_CASE,
  decorate: (draft, edge) => ({
    ...draft,
    style: "use-case-include",
    labels: [{ line: [run("«include»", "edgeKeyword")] }],
    // `include pay;` declares no use case of its own: the line, not the including case, is where it is.
    ref: edge.origin === edge.source && edge.navigation !== null ? { edge: draft.ref?.edge, declared: edge.navigation } : draft.ref,
  }),
};

/** Splits each objective line at spaces so no line is wider than `objectiveMaxW`. */
function wrapObjective(node: SceneNode, context: MeasureContext): SceneNode {
  const max = context.tokens.space.objectiveMaxW;
  const wrap = (line: TextLine): TextLine[] => {
    if (line.length !== 1 || context.measure.lineWidth(line) <= max) return [line];
    const [{ text, role }] = line;
    const out: TextLine[] = [];
    let current = "";
    for (const word of text.split(" ")) {
      const candidate = current ? `${current} ${word}` : word;
      if (current && context.measure.width(candidate, role) > max) {
        out.push([run(current, role)]);
        current = word;
      } else {
        current = candidate;
      }
    }
    if (current) out.push([run(current, role)]);
    return out;
  };
  const compartments = node.compartments.map((compartment) =>
    compartment.title === OBJECTIVE ? { ...compartment, lines: compartment.lines.flatMap(wrap) } : compartment,
  );
  return { ...node, compartments };
}

/** A use case shape: the core box of its notation role with the objective wrapped. */
function useCaseShape(id: string, base: string): ShapePainter {
  const core = CORE_SHAPES.find((shape) => shape.id === base);
  if (!core) throw new Error(`The core has no "${base}" shape.`);
  return {
    id,
    measure: (node, context) => core.measure(wrapObjective(node, context), context),
    paint: (placed, context) => core.paint({ ...placed, node: wrapObjective(placed.node, context) }, context),
  };
}

/** The stick figure (8.2.3.23 `actor`) with the actor's declaration centred under it. */
const actorShape: ShapePainter = {
  id: "actor",
  measure(node, context) {
    const s = context.tokens.space;
    const labelWidth = node.header.reduce((max, line) => Math.max(max, context.measure.lineWidth(line)), 0);
    const labelHeight = node.header.reduce((sum, line) => sum + context.measure.lineHeightOf(line), 0);
    return {
      width: Math.ceil(Math.max(s.actorW, labelWidth)),
      height: Math.ceil(s.actorH + s.actorLabelGap + labelHeight),
      childInset: { top: 0, right: 0, bottom: 0, left: 0 },
    };
  },
  paint(placed, context) {
    const { box } = placed;
    const s = context.tokens.space;
    const palette = context.theme.usage as Palette;
    const stroke = context.tokens.stroke.actor;
    const cx = box.x + box.width / 2;
    const top = box.y + stroke;
    const height = s.actorH - stroke;
    const half = s.actorW / 2;
    const headR = height * 0.14;
    const neck = top + 2 * headR;
    const shoulders = top + height * 0.38;
    const hip = top + height * 0.66;
    const feet = top + height;
    const line = { fill: "none", stroke: palette.stroke, "stroke-width": stroke, "stroke-linecap": "round", "stroke-linejoin": "round" };
    const parts = [
      // A transparent hit area, so the whole figure and label open the declaration.
      `<rect ${attrs({ x: box.x, y: box.y, width: box.width, height: box.height, fill: "none", "pointer-events": "all" })}/>`,
      `<circle ${attrs({ cx, cy: top + headR, r: headR, fill: palette.fill, stroke: palette.stroke, "stroke-width": stroke })}/>`,
      `<path ${attrs({ d: `M${n(cx)},${n(neck)} V${n(hip)} M${n(cx - half)},${n(shoulders)} H${n(cx + half)} M${n(cx - half * 0.8)},${n(feet)} L${n(cx)},${n(hip)} L${n(cx + half * 0.8)},${n(feet)}`, ...line })}/>`,
    ];
    let y = box.y + s.actorH + s.actorLabelGap;
    for (const label of placed.node.header) {
      parts.push(textLine(label, cx, baselineOf(label, y, context), context, palette, "middle"));
      y += context.measure.lineHeightOf(label);
    }
    return nodeGroup(placed, parts.join(""));
  },
};

export const useCaseModule: RendererModule = {
  id: "use-case",
  // Later entries are asked first: parameters before use cases.
  elements: [useCaseElements, distinguishedParameters],
  edges: [parameterLinks, includeEdges],
  shapes: [useCaseShape("use-case-def", "definition"), useCaseShape("use-case", "usage"), actorShape],
  edgeStyles: [
    lineStyle({ id: "use-case-parameter" }),
    lineStyle({ id: "use-case-include", head: "open" }),
  ],
};
