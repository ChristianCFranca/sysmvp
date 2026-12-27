// State Transition View (SysML v2 9.2.20.2.4; states graphical notation 8.2.3.18; state
// semantics 7.18, 8.2.2.17).
//
// Owner: the "state transition view" work stream (R4).
//
// What it draws, all from the product's state-transition scene and its nodes:
// - States as nested boxes: `«state def» Name` or `«state» name` (`«exhibit state»` for an
//   exhibited one), `«parallel»` under the name of a parallel state, definition or usage
//   (8.2.3.18, state-def-name-compartment, state-name-compartment). Their documentation is a
//   `doc` compartment (8.2.3.4); their entry, do and exit actions are lines of one untitled
//   compartment (state-entry-action, state-do-action, state-exit-action); other features (an
//   attribute a guard reads) stay in their named compartments.
// - The initial pseudostate (start-node, a filled circle) where the machine's `entry; then s;`
//   succession is declared, and the final pseudostate (done-node, a ringed dot) for `done`.
// - Each transition as one arrow, from the scene's transitions rather than the generic graph
//   (which carries the transition and its own succession as two edges), labelled with the
//   transition-label production `trigger [guard] / effect`.
// - A parallel state's substates as concurrent regions, separated by dashed lines.
//
// The product names each vertex's node (`StateVertex.node`) and each transition's origin node
// (`StateTransition.origin`); this module places by those indexes and never matches by name.
import type { ProductNode, Projection } from "../input.ts";
import { compartmentsOf, documentationLines, draftNode, isPrefixAnnotation, keywordOf, memberLine, nameLine, prefixKeywords, typeLabels, valueText } from "../generic.ts";
import type { PlacedNode } from "../geometry.ts";
import type { BuildContext, PaintContext, RendererModule, ShapePainter } from "../registry.ts";
import { boxPainter, nodeGroup, wrappingBox, type BoxStyle } from "../paint/shapes.ts";
import { attrs } from "../paint/svg.ts";
import { run, type SceneCompartment, type SceneContent, type SceneEdge, type SceneNode, type TextLine } from "../scene.ts";

type StateProjection = Extract<Projection, { kind: "state-transition-view" }>;
type StateScene = StateProjection["scene"];
type StateVertex = StateScene["vertices"][number];
type StateTransition = StateScene["transitions"][number];

/** Shape ids this module registers. */
export const STATE_SHAPES = {
  state: "state",
  stateDefinition: "state-def",
  parallelState: "parallel-state",
  parallelStateDefinition: "parallel-state-def",
  initial: "initial-pseudostate",
  final: "final-pseudostate",
} as const;

const STATE_METACLASSES: ReadonlySet<string> = new Set(["StateUsage", "ExhibitStateUsage", "StateDefinition"]);

/**
 * Layout of the states inside a state: cycles (a state left and re-entered) are broken from the
 * initial pseudostate onward, so the machine reads from its start.
 */
const REGION_LAYOUT: Record<string, string> = { "elk.layered.cycleBreaking.strategy": "DEPTH_FIRST" };

/** Product edge kinds the scene's transitions replace. */
const TRANSITION_EDGE_KINDS: ReadonlySet<string> = new Set(["transition", "initial-state"]);

interface VertexMatch {
  vertex: StateVertex;
  index: number;
}

/** Each vertex's product node, as the product states it (`StateVertex.node`). */
export function vertexNodes(scene: StateScene): { byNode: Map<number, VertexMatch>; byVertex: (number | undefined)[] } {
  const byNode = new Map<number, VertexMatch>();
  const byVertex = scene.vertices.map((vertex, index) => {
    if (vertex.node === undefined) return undefined;
    byNode.set(vertex.node, { vertex, index });
    return vertex.node;
  });
  return { byNode, byVertex };
}

/**
 * `entry lockDoor : LockDoor`, or for an accept, send or assignment action its own declaration:
 * `entry assign count := 0`, `do action report : Report send r to base` (8.2.3.18
 * `state-subaction-declaration`), or `entry action` when only its body is written. `undefined`
 * for an empty `entry;`, which only starts the initial succession.
 */
function subactionLine(node: ProductNode): TextLine | undefined {
  const types = typeLabels(node);
  const line: TextLine = [run(`${node.stateSubaction} `, "keyword")];
  const isNamed = Boolean(node.name) || types.length > 0;
  if (!isNamed && node.actionText === undefined) {
    return node.metaclass === "PerformActionUsage" ? [...line, run("action", "keyword")] : undefined;
  }
  if (isNamed) {
    // `ActionNodeUsageDeclaration = 'action' UsageDeclaration?` (8.2.2.17.2).
    if (node.actionText !== undefined) line.push(run("action ", "keyword"));
    line.push(run(node.name ?? keywordOf(node.metaclass), "member"));
    if (types.length > 0) line.push(run(" : ", "memberType"), run(types.join(", "), "memberType"));
  }
  if (node.actionText !== undefined) {
    line.push(run(`${isNamed ? " " : ""}${keywordOf(node.metaclass)} `, "keyword"), run(valueText(node.actionText), "member"));
  }
  return line;
}

const SUBACTION_ORDER = ["entry", "do", "exit"];

/** The transition-label production of 8.2.3.18: `trigger [guard] / effect`, each part only when present. */
export function transitionLabel(transition: StateTransition): TextLine {
  const line: TextLine = [];
  const trigger = transition.trigger;
  switch (trigger.status) {
    case "accept":
      line.push(run(trigger.label, "edgeLabel"));
      break;
    case "absent":
      break;
    default:
      line.push(run(`(${trigger.status} trigger)`, "edgeKeyword"));
  }
  const guard = transition.guard;
  if (guard.status === "supported") line.push(run(`${line.length > 0 ? " " : ""}[${guard.label}]`, "edgeLabel"));
  else if (guard.status !== "absent") line.push(run(`${line.length > 0 ? " " : ""}[(${guard.status} guard)]`, "edgeKeyword"));
  const effect = transition.effect;
  if (effect.status === "supported") line.push(run(` / ${effect.label}`, "edgeLabel"));
  else if (effect.status !== "absent") line.push(run(` / (${effect.status} effect)`, "edgeKeyword"));
  if (line.length > 0 && line[0].text.startsWith(" ")) line[0] = { ...line[0], text: line[0].text.trimStart() };
  return line;
}

/** The scene of a state-transition view. Exported for tests. */
export function stateTransitionContent(context: BuildContext): SceneContent {
  const projection = context.projection as StateProjection;
  const { nodes, scene } = projection;
  const { byNode, byVertex } = vertexNodes(scene);
  const notices: string[] = [];
  byVertex.forEach((node, index) => {
    if (node === undefined) notices.push(`State vertex ${scene.vertices[index].label || scene.vertices[index].id} is not placed: the product names no node for it.`);
  });

  const children = new Map<number, number[]>();
  nodes.forEach((node, index) => {
    if (node.owner === null) return;
    const list = children.get(node.owner) ?? [];
    list.push(index);
    children.set(node.owner, list);
  });

  // Transitions and their owned parts are drawn as edges, not as nodes or compartment lines.
  const transitionParts = new Set<number>();
  const markTransition = (index: number) => {
    transitionParts.add(index);
    for (const child of children.get(index) ?? []) markTransition(child);
  };
  nodes.forEach((node, index) => {
    if (node.metaclass === "TransitionUsage") markTransition(index);
  });

  const drawn = new Map<number, string>();
  const decorate = (draft: SceneNode, index: number): SceneNode => {
    const notation = context.registry.element(nodes[index], context);
    return notation ? notation.decorate(draft, nodes[index], index, context) : draft;
  };

  const pseudostate = (index: number, shape: string): SceneNode => {
    const draft = draftNode(nodes[index], index);
    drawn.set(index, draft.id);
    return { ...draft, shape, header: [], compartments: [] };
  };

  const box = (index: number): SceneNode => {
    const node = nodes[index];
    const draft = draftNode(node, index, prefixKeywords(context.projection, index));
    drawn.set(index, draft.id);
    const isState = STATE_METACLASSES.has(node.metaclass);
    if (isState) {
      const keyword = node.metaclass === "StateDefinition" ? "state def" : node.metaclass === "ExhibitStateUsage" ? "exhibit state" : "state";
      draft.header = [[run(`«${keyword}»`, "keyword")], nameLine(node)];
      const parallel = node.parallel === true;
      if (parallel) draft.header.push([run("«parallel»", "keyword")]);
      if (node.metaclass === "StateDefinition") draft.shape = parallel ? STATE_SHAPES.parallelStateDefinition : STATE_SHAPES.stateDefinition;
      else draft.shape = parallel ? STATE_SHAPES.parallelState : STATE_SHAPES.state;
    }

    const listed = new Set<number>();
    const subactions: { order: number; line: TextLine }[] = [];
    for (const child of children.get(index) ?? []) {
      const childNode = nodes[child];
      if (transitionParts.has(child)) {
        listed.add(child);
        continue;
      }
      const childMatch = byNode.get(child);
      if (childMatch?.vertex.kind === "initial") {
        draft.children.push(pseudostate(child, STATE_SHAPES.initial));
        listed.add(child);
      } else if (childMatch?.vertex.kind === "final") {
        draft.children.push(pseudostate(child, STATE_SHAPES.final));
        listed.add(child);
      } else if (childMatch || STATE_METACLASSES.has(childNode.metaclass)) {
        draft.children.push(box(child));
        listed.add(child);
      } else if (childNode.stateSubaction) {
        const line = subactionLine(childNode);
        if (line) subactions.push({ order: SUBACTION_ORDER.indexOf(childNode.stateSubaction), line });
        listed.add(child);
      } else if (childNode.metaclass === "SuccessionAsUsage") {
        // A succession between states is an edge; it never becomes a feature line.
        listed.add(child);
      }
    }
    // The final pseudostate is the library's `done`, which the product may list without
    // owning it here; it is drawn in the machine that lists it.
    for (const compartment of node.compartments) {
      for (const member of compartment.members) {
        if (listed.has(member) || drawn.has(member)) continue;
        if (byNode.get(member)?.vertex.kind === "final") {
          draft.children.push(pseudostate(member, STATE_SHAPES.final));
          listed.add(member);
        }
      }
    }

    // The initial pseudostate first and the final last, so the layout reads from the start.
    const rank = (child: SceneNode) => (child.shape === STATE_SHAPES.initial ? 0 : child.shape === STATE_SHAPES.final ? 2 : 1);
    draft.children = draft.children.map((child, position) => ({ child, position })).sort((a, b) => rank(a.child) - rank(b.child) || a.position - b.position).map(({ child }) => child);

    if (draft.children.length > 0) draft.layoutOptions = { ...draft.layoutOptions, ...REGION_LAYOUT };

    const compartments: SceneCompartment[] = [];
    const documentation = documentationLines(node.documentation ?? []);
    if (documentation.length > 0) compartments.push({ title: "doc", lines: documentation });
    if (subactions.length > 0) {
      compartments.push({ lines: subactions.sort((a, b) => a.order - b.order).map((entry) => entry.line) });
    }
    for (const { kind, members } of compartmentsOf(context.projection, node)) {
      const lines = members
        // Documentation and comments are annotations, not members drawn in a compartment.
        .filter(({ index: member }) => !listed.has(member) && !drawn.has(member) && !transitionParts.has(member) && !isPrefixAnnotation(nodes[member]) && nodes[member].notationRole !== "annotation")
        .map((member) => memberLine(context, member.index, member.inherited));
      if (lines.length > 0) compartments.push({ title: kind, lines });
    }
    draft.compartments = compartments;
    return decorate(draft, index);
  };

  const sceneNodes = projection.exposedRoots.filter((root) => nodes[root].notationRole !== "annotation").map((root) => box(root));

  // A transition end that is not drawn attaches to its nearest drawn owner.
  const attach = (index: number | undefined): string | undefined => {
    let current: number | null | undefined = index;
    while (current !== null && current !== undefined) {
      const id = drawn.get(current);
      if (id) return id;
      current = nodes[current]?.owner ?? null;
    }
    return undefined;
  };

  const edges: SceneEdge[] = [];
  scene.transitions.forEach((transition, index) => {
    const sourceNode = byVertex[transition.source];
    const targetNode = byVertex[transition.target];
    const source = attach(sourceNode);
    const target = attach(targetNode);
    if (!source || !target) {
      notices.push(`Transition ${transition.label ?? transition.id} is not drawn: an end is outside the view.`);
      return;
    }
    const label = transitionLabel(transition);
    edges.push({
      id: `t${index}`,
      source,
      target,
      style: "transition",
      labels: label.length > 0 ? [{ line: label }] : [],
      ref: { node: transition.origin },
    });
  });

  // Other relationships between drawn nodes (a succession that is not a transition's own, a
  // dependency) keep their core notation.
  projection.edges.forEach((edge, index) => {
    if (edge.kind === "containment" || edge.kind === "noncomposite-membership" || TRANSITION_EDGE_KINDS.has(edge.kind)) return;
    if (transitionParts.has(edge.origin)) return;
    const source = attach(edge.source);
    const target = attach(edge.target);
    if (!source || !target || source === target) return;
    const draft: SceneEdge = { id: `e${index}`, source, target, style: "relationship", labels: [], ref: { edge: index, node: edge.origin } };
    const notation = context.registry.edge(edge, context);
    const decorated = notation ? notation.decorate(draft, edge, index, context) : draft;
    if (decorated) edges.push(decorated);
  });

  return {
    nodes: sceneNodes,
    edges,
    layoutOptions: { "elk.direction": "DOWN", ...REGION_LAYOUT },
    notices,
  };
}

// ---------------------------------------------------------------------------------------------
// Painters

/** A parallel state's box: its substates (concurrent regions) separated by dashed lines. */
function parallelStatePainter(style: BoxStyle): ShapePainter {
  const base = boxPainter(style);
  return {
    id: style.id,
    measure: base.measure,
    paint(placed, context) {
      const body = base.paint(placed, context);
      if (placed.children.length < 2) return body;
      return body.replace(/<\/g>$/, `${regionDividers(placed, context)}</g>`);
    },
  };
}

/** The text of a `doc` compartment wraps; the other lines of a state keep to one line each. */
const isDocumentation = (line: TextLine) => line[0]?.role === "docText";

const stateStyle = (id: string): BoxStyle => ({ id, palette: "usage", radius: (c) => c.tokens.radius.usage, stroke: (c) => c.tokens.stroke.usage, accent: true, shadow: true });
const stateDefinitionStyle = (id: string): BoxStyle => ({ id, palette: "definition", radius: (c) => c.tokens.radius.definition, stroke: (c) => c.tokens.stroke.definition });

/** Dashed dividers between the concurrent regions of a parallel state. */
export function regionDividers(placed: PlacedNode, context: PaintContext): string {
  const regions = placed.children.map((child) => child.box);
  const top = placed.box.y + placed.contentHeight;
  const bottom = placed.box.y + placed.box.height;
  const left = placed.box.x;
  const right = placed.box.x + placed.box.width;
  const stroke = { stroke: context.theme.state.region, "stroke-width": context.tokens.stroke.rule, "stroke-dasharray": context.tokens.dash.region };
  // Regions side by side get vertical dividers; regions stacked get horizontal ones.
  const byX = [...regions].sort((a, b) => a.x - b.x);
  const sideBySide = byX.every((box, i) => i === 0 || box.x >= byX[i - 1].x + byX[i - 1].width);
  const lines: string[] = [];
  if (sideBySide) {
    for (let i = 1; i < byX.length; i += 1) {
      const x = (byX[i - 1].x + byX[i - 1].width + byX[i].x) / 2;
      lines.push(`<line ${attrs({ x1: x, y1: top, x2: x, y2: bottom, ...stroke })}/>`);
    }
  } else {
    const byY = [...regions].sort((a, b) => a.y - b.y);
    for (let i = 1; i < byY.length; i += 1) {
      if (byY[i].y < byY[i - 1].y + byY[i - 1].height) continue;
      const y = (byY[i - 1].y + byY[i - 1].height + byY[i].y) / 2;
      lines.push(`<line ${attrs({ x1: left, y1: y, x2: right, y2: y, ...stroke })}/>`);
    }
  }
  return `<g class="vr-regions">${lines.join("")}</g>`;
}

/** start-node: a filled circle. */
const initialPainter: ShapePainter = {
  id: STATE_SHAPES.initial,
  measure: (_node, context) => {
    const size = context.tokens.space.initialPseudostate;
    return { width: size, height: size, childInset: { top: 0, right: 0, bottom: 0, left: 0 } };
  },
  paint(placed, context) {
    const { box } = placed;
    const r = Math.min(box.width, box.height) / 2;
    const circle = `<circle ${attrs({ cx: box.x + box.width / 2, cy: box.y + box.height / 2, r, fill: context.theme.state.pseudostate })}/>`;
    return nodeGroup(placed, circle);
  },
};

/** done-node: a dot inside a ring. */
const finalPainter: ShapePainter = {
  id: STATE_SHAPES.final,
  measure: (_node, context) => {
    const size = context.tokens.space.finalPseudostate;
    return { width: size, height: size, childInset: { top: 0, right: 0, bottom: 0, left: 0 } };
  },
  paint(placed, context) {
    const { box } = placed;
    const cx = box.x + box.width / 2;
    const cy = box.y + box.height / 2;
    const r = Math.min(box.width, box.height) / 2;
    const ring = context.tokens.stroke.finalRing;
    const parts = [
      `<circle ${attrs({ cx, cy, r: r - ring / 2, fill: context.theme.canvas, stroke: context.theme.state.pseudostate, "stroke-width": ring })}/>`,
      `<circle ${attrs({ cx, cy, r: r * context.tokens.space.finalDotRatio, fill: context.theme.state.pseudostate })}/>`,
    ];
    return nodeGroup(placed, parts.join(""));
  },
};

export const stateTransitionModule: RendererModule = {
  id: "state-transition",
  kinds: [{ kind: "state-transition-view", build: stateTransitionContent }],
  shapes: [
    wrappingBox(boxPainter(stateStyle(STATE_SHAPES.state)), isDocumentation),
    wrappingBox(boxPainter(stateDefinitionStyle(STATE_SHAPES.stateDefinition)), isDocumentation),
    wrappingBox(parallelStatePainter(stateStyle(STATE_SHAPES.parallelState)), isDocumentation),
    wrappingBox(parallelStatePainter(stateDefinitionStyle(STATE_SHAPES.parallelStateDefinition)), isDocumentation),
    initialPainter,
    finalPainter,
  ],
};

