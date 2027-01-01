// Action Flow View (SysML v2 9.2.20.2.3; notation 8.2.3.16 flows, 8.2.3.17 actions).
//
// Owner: the "action flow view" work stream. The view draws, from typed product facts only:
//
// - an action def or action as a box whose body is its own action flow (8.2.3.17 `action-def`,
//   `action`: the `action-flow-view` between the name compartment and the compartment stack),
//   nested to any depth. The name compartment says what the action is: «action def», «action»,
//   «perform action», «accept action», «send action», «assign», «if», «loop».
// - the action's directed features as parameters on its border (`param-l`, `param-r`,
//   `param-t`): a small box with the direction inside and `name : Type` beside it. In on the
//   left, out on the right, inout on top, so the flow reads left to right.
// - the control nodes with their own shapes: `start-node` filled circle, `done-node` bullseye,
//   `terminate-node` circled cross, `fork-node`/`join-node` bar, `decision-node`/`merge-node`
//   diamond. Start and done are the `start` and `done` features every action inherits
//   (Actions::Action::start/done), recognised by that identity, not by name.
// - `send-action-node`, `accept-action-node` and `assign-action-node` with their flag glyph
//   (send/accept) and expression line from `node.actionText` (falling back to the product's
//   `sendTarget`/`assignTarget` relationships when absent).
// - `aflow-succession`: dashed with an open head and the guard as `[guard]`; `else-branch`
//   labelled `else`. 8.2.3.16 `flow`: solid with a filled head, between parameters;
//   `succession-flow`: dashed with a filled head. Binding connections as the core's `=` line.
//
// Not drawn yet: `perform-actions-swimlanes` (the product carries no allocation lanes) and loop /
// if condition and body compartments (`while-condition`, `until-condition`, `for-iterator`,
// `loop-body`, `if-condition`, `then-body`, `else-body`).
import { compartmentsOf, declaredRelationships, drawnEdgeKind, edgeElementNodes, edgeId, identification, identificationLine, keywordLine, keywordOf, MEMBERSHIP_EDGE_KINDS, memberLine, nodeId, payloadLabels, prefixKeywords, shapeForRole, typeLabels, valueText, withGraphicalCompartment, withObjective } from "../generic.ts";
import type { ProductNode } from "../input.ts";
import type { BuildContext, EdgePainter, MeasureContext, PaintContext, PortPainter, RendererModule, ShapeMetrics, ShapePainter } from "../registry.ts";
import { run, type SceneCompartment, type SceneContent, type SceneEdge, type SceneEdgeLabel, type SceneNode, type ScenePort, type Side, type TextLine } from "../scene.ts";
import type { PlacedNode } from "../geometry.ts";
import { boxPainter, nodeGroup } from "../paint/shapes.ts";
import { edgeGroup, paintLabels } from "../paint/edges.ts";
import { arrowHead, headStretch, attrs, baselineOf, esc, n, roundedPath, shorten, textLine, tipClearance } from "../paint/svg.ts";
import { TOKENS, type Palette } from "../tokens.ts";

/**
 * The qualified names of the library features a flow starts and ends at: those of every action,
 * and the ones `UseCases::UseCase` redefines for use cases (SysML 9.2.18).
 */
const START_FEATURES = new Set(["Actions::Action::start", "UseCases::UseCase::start"]);
const DONE_FEATURES = new Set(["Actions::Action::done", "UseCases::UseCase::done"]);

type ControlRole = "start" | "done" | "terminate" | "fork" | "join" | "decide" | "merge";

const CONTROL_METACLASSES: Record<string, ControlRole> = {
  ForkNode: "fork",
  JoinNode: "join",
  DecisionNode: "decide",
  MergeNode: "merge",
  TerminateActionUsage: "terminate",
};

/** The shape painter each control node is drawn with. */
const CONTROL_SHAPES: Record<ControlRole, string> = {
  start: "af-start",
  done: "af-done",
  terminate: "af-terminate",
  fork: "af-bar",
  join: "af-bar",
  decide: "af-diamond",
  merge: "af-diamond",
};

/** The name-compartment keyword of an action node (8.2.3.17 `*-name-compartment`). */
const ACTION_KEYWORDS: Record<string, string> = {
  ActionDefinition: "action def",
  ActionUsage: "action",
  PerformActionUsage: "perform action",
  AcceptActionUsage: "accept action",
  SendActionUsage: "send action",
  AssignmentActionUsage: "assign",
  IfActionUsage: "if",
  WhileLoopActionUsage: "loop",
  ForLoopActionUsage: "loop",
};

const PIN_SIDES: Record<string, Side> = { in: "west", out: "east", inout: "north" };

export function controlRole(node: ProductNode, context: BuildContext): ControlRole | undefined {
  const reference = context.product.references[node.reference];
  if (reference?.kind === "qualified-name") {
    if (START_FEATURES.has(reference.qualifiedName)) return "start";
    if (DONE_FEATURES.has(reference.qualifiedName)) return "done";
  }
  return CONTROL_METACLASSES[node.metaclass];
}

function parameterDirection(node: ProductNode): "in" | "out" | "inout" | undefined {
  const direction = node.direction;
  return direction === "in" || direction === "out" || direction === "inout" ? direction : undefined;
}

/** The label of a relationship's resolved target: a drawn node's name or a library name. */
function targetLabel(context: BuildContext, target: BuildContext["projection"]["relationships"][number]["target"]): string | undefined {
  if (target.status !== "resolved") return undefined;
  if ("node" in target) return context.projection.nodes[target.node]?.name ?? undefined;
  const reference = context.product.references[target.reference];
  if (reference?.kind !== "qualified-name") return undefined;
  const segments = reference.qualifiedName.split("::");
  return segments[segments.length - 1];
}

/**
 * The expression line of a send, accept or assign node (8.2.3.17): repeats the authored text from
 * `node.actionText` when the product provides it (payload / `via` / `to`, accept trigger or payload,
 * assignment target and value), and falls back to `sendTarget` / `assignTarget` otherwise.
 */
function expressionLine(index: number, node: ProductNode, context: BuildContext): TextLine | undefined {
  if (
    (node.metaclass === "AcceptActionUsage" || node.metaclass === "SendActionUsage" || node.metaclass === "AssignmentActionUsage") &&
    node.actionText !== undefined
  ) {
    return [run(valueText(node.actionText), "type")];
  }
  const facts = new Map<string, string>();
  for (const relationship of context.projection.relationships) {
    if (relationship.source !== index || facts.has(relationship.kind)) continue;
    const label = targetLabel(context, relationship.target);
    if (label) facts.set(relationship.kind, label);
  }
  const line: TextLine = [];
  switch (node.metaclass) {
    case "SendActionUsage":
      if (facts.has("sendTarget")) line.push(run("to ", "keyword"), run(facts.get("sendTarget")!, "type"));
      break;
    case "AssignmentActionUsage":
      if (facts.has("assignTarget")) line.push(run(facts.get("assignTarget")!, "type"), run(" := …", "type"));
      break;
  }
  return line.length > 0 ? line : undefined;
}

/** `name : Type [m]` when the action has a name or a type; nothing for an anonymous action. */
function actionNameLine(node: ProductNode): TextLine | undefined {
  const types = typeLabels(node);
  const line = identificationLine(node);
  if (line.length === 0 && types.length === 0) return undefined;
  if (types.length > 0) line.push(run(line.length > 0 ? " : " : ": ", "type"), run(types.join(", "), "type"));
  if (node.multiplicity) line.push(run(` ${node.multiplicity}`, "type"));
  return line;
}

function pinOf(node: ProductNode, index: number, direction: "in" | "out" | "inout", context: BuildContext, hasBoundValueEdge: boolean): ScenePort {
  const types = typeLabels(node);
  const naming = node.nameIsImplied ? declaredRelationships(context, index).find(({ symbol }) => symbol === ":>>") : undefined;
  const label: TextLine = naming
    ? [run(":>> ", "portType"), run(naming.label, "port")]
    : [run(identification(node), "port")];
  if (types.length > 0) label.push(run(" : ", "portType"), run(types.join(", "), "portType"));
  if (node.multiplicity) label.push(run(` ${node.multiplicity}`, "portType"));
  if (node.valuePart && !hasBoundValueEdge) label.push(run(` ${valueText(node.valuePart)}`, "portType"));
  return { id: nodeId(index), shape: "af-pin", side: PIN_SIDES[direction], direction, label, ref: { node: index } };
}

/** The `[guard]` or `else` of a succession (8.2.3.17 `aflow-succession`, `else-branch`). */
function guardLabel(guard: string | null): SceneEdgeLabel[] {
  if (guard === null) return [];
  return [{ line: guard === "else" ? [run("else", "edgeKeyword")] : [run(`[${guard}]`, "edgeLabel")] }];
}

/**
 * `name : Type of Payload`, `name of Payload`, or `Payload` (8.2.3.16 `flow-label`); nothing for
 * a plain anonymous flow without payload or typing.
 */
function flowLabel(context: BuildContext, originIndex: number): SceneEdgeLabel[] {
  const node = context.projection.nodes[originIndex];
  if (!node) return [];
  const types = node.typing.status === "resolved" || node.typing.status === "partial" ? node.typing.types.map((type) => type.label) : [];
  const line: TextLine = [];
  const name = identification(node);
  if (name) line.push(run(name, "edgeLabel"));
  if (types.length > 0) line.push(run(`${name ? " : " : ""}${types.join(", ")}`, "edgeLabel"));
  const payload = payloadLabels(context.product, originIndex);
  if (payload.length > 0) {
    if (line.length > 0) line.push(run(" of ", "edgeKeyword"));
    line.push(run(payload.join(", "), "edgeLabel"));
  }
  return line.length > 0 ? [{ line }] : [];
}

const EDGE_STYLES: Record<string, string> = {
  succession: "af-succession",
  flow: "af-flow",
  successionFlow: "af-succession-flow",
};

const controlPort = (box: string, end: "in" | "out") => `${box}:${end}`;

export function buildActionFlow(context: BuildContext): SceneContent {
  const { projection, registry } = context;
  const nodes = projection.nodes;
  const metadata = projection.kind === "action-flow-view" ? projection.metadata : { actions: [], controlNodes: [] };
  const flowNodes = new Set<number>([...metadata.actions, ...metadata.controlNodes]);
  const edgeElements = edgeElementNodes(projection.edges);
  const boundValueOrigins = new Set<number>(
    projection.edges.filter((edge) => edge.kind === "bind").map((edge) => edge.origin),
  );
  const children = new Map<number, number[]>();
  nodes.forEach((node, index) => {
    if (node.owner === null) return;
    const list = children.get(node.owner) ?? [];
    list.push(index);
    children.set(node.owner, list);
  });

  // A node that is not itself an action (a package, a part) is drawn only to hold actions.
  const holdsFlow = new Map<number, boolean>();
  const hasFlow = (index: number): boolean => {
    const known = holdsFlow.get(index);
    if (known !== undefined) return known;
    holdsFlow.set(index, false);
    const result = flowNodes.has(index) || (children.get(index) ?? []).some((child) => !edgeElements.has(child) && hasFlow(child));
    holdsFlow.set(index, result);
    return result;
  };
  // A parameter is a named directed feature of an action. Unnamed directed features are the
  // inner parameters of send, accept and assign nodes; their expression line shows them.
  // `accept name : T` declares the accept's payload parameter, which redefines the library's
  // `inout payload` (SysML 8.4.12.2 AcceptActionUsage); it is shown on the expression line
  // (`name : T`) rather than as a pin.
  const acceptPayload = (owner: number): number | undefined =>
    nodes[owner]?.metaclass === "AcceptActionUsage"
      ? (children.get(owner) ?? []).find((child) => nodes[child].name && parameterDirection(nodes[child]) === "inout")
      : undefined;
  const isParameterOf = (child: number, owner: number) =>
    flowNodes.has(owner) && !flowNodes.has(child) && !edgeElements.has(child) && nodes[child].metaclass !== "PortUsage" && parameterDirection(nodes[child]) !== undefined && acceptPayload(owner) !== child;

  const drawn = new Map<number, string>();
  /** Boxes that have control ports for successions. */
  const controlled = new Set<string>();
  /** Successions leaving and entering each product node: a fork bar gets one port per branch. */
  const successionsOut = new Map<number, number>();
  const successionsIn = new Map<number, number>();
  for (const edge of projection.edges) {
    if (edge.kind !== "succession") continue;
    successionsOut.set(edge.source, (successionsOut.get(edge.source) ?? 0) + 1);
    successionsIn.set(edge.target, (successionsIn.get(edge.target) ?? 0) + 1);
  }
  /** Branch ports of fork and join bars, handed out to successions in model order. */
  const branchPorts = new Map<string, string[]>();

  const controlNode = (index: number, role: ControlRole): SceneNode => {
    const node = nodes[index];
    const id = nodeId(index);
    drawn.set(index, id);
    controlled.add(id);
    // Successions meet a control node on its centre line, so it sits level with the control
    // row of the actions around it. A fork takes its one incoming succession at the centre and
    // spreads its branches along the bar; a join does the reverse.
    const centre = (end: "in" | "out"): ScenePort => ({ id: controlPort(id, end), shape: "af-control", side: end === "in" ? "west" : "east", ratio: { x: end === "in" ? 0 : 1, y: 0.5 } });
    const branches = (end: "in" | "out", count: number): ScenePort[] => {
      const ports = Array.from({ length: Math.max(1, count) }, (_, branch): ScenePort => ({
        id: `${controlPort(id, end)}:${branch}`,
        shape: "af-control",
        side: end === "in" ? "west" : "east",
        ratio: { x: end === "in" ? 0 : 1, y: (branch + 0.5) / Math.max(1, count) },
      }));
      branchPorts.set(controlPort(id, end), ports.map((port) => port.id));
      return ports;
    };
    const ports =
      role === "fork"
        ? [centre("in"), ...branches("out", successionsOut.get(index) ?? 0)]
        : role === "join"
          ? [...branches("in", successionsIn.get(index) ?? 0), centre("out")]
          : [centre("in"), centre("out")];
    return {
      id,
      shape: CONTROL_SHAPES[role],
      // Control nodes have no visible text (8.2.3.17); the name is kept for the hover title.
      header: node.name && role !== "start" && role !== "done" ? [[run(node.name, "name")]] : [],
      compartments: [],
      children: [],
      ports,
      ref: { node: index },
    };
  };

  const box = (index: number): SceneNode => {
    const node = nodes[index];
    const role = controlRole(node, context);
    if (role) return controlNode(index, role);
    const isAction = flowNodes.has(index);
    const header: TextLine[] = [];
    let shape = shapeForRole(node);
    if (isAction) {
      header.push(keywordLine(node, prefixKeywords(context.projection, index), ACTION_KEYWORDS[node.metaclass] ?? keywordOf(node.metaclass)));
      const name = actionNameLine(node);
      if (name) header.push(name);
      const expression = expressionLine(index, node, context);
      if (expression) header.push(expression);
      if (node.metaclass === "AcceptActionUsage") shape = "af-accept";
      else if (node.metaclass === "SendActionUsage") shape = "af-send";
    } else {
      header.push(keywordLine(node, prefixKeywords(context.projection, index)), actionNameLine(node) ?? [run(`(${keywordOf(node.metaclass)})`, "keyword")]);
    }
    const draft: SceneNode = { id: nodeId(index), shape, header, compartments: [], children: [], ports: [], ref: { node: index } };
    drawn.set(index, draft.id);
    const shown = new Set<number>();
    for (const child of children.get(index) ?? []) {
      if (edgeElements.has(child)) continue;
      if (isParameterOf(child, index)) {
        shown.add(child);
        if (!nodes[child].name) continue;
        draft.ports.push(pinOf(nodes[child], child, parameterDirection(nodes[child])!, context, boundValueOrigins.has(child)));
        drawn.set(child, nodeId(child));
      } else if (hasFlow(child)) {
        shown.add(child);
        draft.children.push(box(child));
      }
    }
    if (isAction && draft.children.length === 0) {
      // The action's height is cut into equal rows, enough for its fuller side (and at least
      // its own text). Successions enter and leave in the middle of the top row, so a chain of
      // actions and control nodes lines up straight whatever parameters each has; the in and
      // out parameters take the rows below, in model order. Inout parameters sit on top.
      const west = draft.ports.filter((port) => port.side === "west");
      const east = draft.ports.filter((port) => port.side === "east");
      const north = draft.ports.filter((port) => port.side === "north");
      const rows = 1 + Math.max(west.length, east.length);
      const rowY = (row: number) => (row + 0.5) / rows;
      west.forEach((port, row) => (port.ratio = { x: 0, y: rowY(row + 1) }));
      east.forEach((port, row) => (port.ratio = { x: 1, y: rowY(row + 1) }));
      north.forEach((port, column) => (port.ratio = { x: (column + 1) / (north.length + 1), y: 0 }));
      draft.ports = [
        { id: controlPort(draft.id, "out"), shape: "af-control", side: "east", ratio: { x: 1, y: rowY(0) } },
        ...north,
        ...east,
        ...[...west].reverse(),
        { id: controlPort(draft.id, "in"), shape: "af-control", side: "west", ratio: { x: 0, y: rowY(0) } },
      ];
      draft.minHeight = rows * TOKENS.actionFlow.portRow;
      controlled.add(draft.id);
    } else if (isAction) {
      // An action drawn with its own flow inside grows with its content (ELK cannot keep port
      // ratios on it): successions meet it near the top of its sides, parameters follow in
      // order. ELK orders a side's ports clockwise: east top to bottom, west bottom to top.
      const bySide = (side: Side) => draft.ports.filter((port) => port.side === side);
      draft.ports = [
        { id: controlPort(draft.id, "out"), shape: "af-control", side: "east" },
        ...bySide("north"),
        ...bySide("east"),
        ...bySide("west").reverse(),
        { id: controlPort(draft.id, "in"), shape: "af-control", side: "west" },
      ];
      const offset = TOKENS.actionFlow.controlPortOffset;
      draft.layoutOptions = {
        "elk.portConstraints": "FIXED_ORDER",
        "elk.portAlignment.default": "BEGIN",
        "elk.spacing.portsSurrounding": `[top=${offset},left=${offset},bottom=0,right=0]`,
      };
      controlled.add(draft.id);
    }
    draft.compartments = withObjective(node, compartmentsOf(context.projection, node)
      .map(({ kind, members }): SceneCompartment => ({
        title: kind,
        lines: members
          // Documentation and comments are annotations, not members drawn in a compartment.
          .filter(({ index: member }) => !shown.has(member) && !edgeElements.has(member) && !flowNodes.has(member) && nodes[member].notationRole !== "annotation" && member !== acceptPayload(index))
          .map((member) => memberLine(context, member.index, member.inherited)),
      }))
      .filter((compartment) => compartment.lines.length > 0));
    if (isAction) return withGraphicalCompartment(draft, "action flow");
    const notation = registry.element(node, context);
    return notation ? notation.decorate(draft, node, index, context) : draft;
  };

  const sceneNodes = projection.exposedRoots.filter((root) => nodes[root].notationRole !== "annotation").map(box);

  // An end that is not drawn (an anonymous parameter, a feature deeper down) attaches to its
  // nearest drawn owner; an edge that then starts and ends on one box says nothing and is left out.
  const attach = (index: number): string | undefined => {
    let current: number | null = index;
    while (current !== null) {
      const id = drawn.get(current);
      if (id) return id;
      current = nodes[current]?.owner ?? null;
    }
    return undefined;
  };

  const sceneEdges: SceneEdge[] = [];
  projection.edges.forEach((edge, index) => {
    if (MEMBERSHIP_EDGE_KINDS.has(edge.kind)) return;
    const source = attach(edge.source);
    const target = attach(edge.target);
    const isSelfSuccession =
      edge.kind === "succession" &&
      edge.source === edge.target &&
      drawn.has(edge.source) &&
      source !== undefined &&
      controlled.has(source);
    if (!source || !target || (source === target && !isSelfSuccession)) return;
    // `actor :>> driver = trip::driver;` binds two parameters. An actor is a line of its
    // compartment, not a parameter on the border, and that line already says `= trip::driver`.
    if (edge.kind === "bind" && edge.origin === edge.source && !drawn.has(edge.source)) return;
    const draft: SceneEdge = { id: edgeId(index), source, target, style: "relationship", labels: [], ref: { edge: index, node: edge.origin } };
    const style = EDGE_STYLES[drawnEdgeKind(edge, nodes)];
    if (edge.kind === "succession") {
      const end = (box: string, side: "in" | "out") => {
        const branches = branchPorts.get(controlPort(box, side));
        return branches && branches.length > 0 ? (branches.length > 1 ? branches.shift()! : branches[0]) : controlPort(box, side);
      };
      if (controlled.has(source)) draft.source = end(source, "out");
      if (controlled.has(target)) draft.target = end(target, "in");
    }
    if (style) {
      const origin = nodes[edge.origin];
      const labels = edge.kind === "succession" ? guardLabel(origin?.successionGuard ?? null) : flowLabel(context, edge.origin);
      sceneEdges.push({ ...draft, style, labels });
      return;
    }
    const notation = registry.edge(edge, context);
    const decorated = notation ? notation.decorate(draft, edge, index, context) : draft;
    if (decorated) sceneEdges.push(decorated);
  });

  return { nodes: sceneNodes, edges: sceneEdges, layoutOptions: { "elk.direction": "RIGHT" }, notices: [] };
}

// ---------------------------------------------------------------------------------------------
// Painters

const NO_INSET = { top: 0, right: 0, bottom: 0, left: 0 };

/** A fixed-size control node: no text, the name (if any) as the hover title. */
function controlPainter(id: string, size: (context: MeasureContext) => { width: number; height: number }, body: (placed: PlacedNode, context: PaintContext) => string): ShapePainter {
  return {
    id,
    measure: (_node, context): ShapeMetrics => ({ ...size(context), childInset: NO_INSET }),
    paint(placed, context) {
      const name = placed.node.header[0]?.map((part) => part.text).join("");
      return nodeGroup(placed, (name ? `<title>${esc(name)}</title>` : "") + body(placed, context));
    },
  };
}

const square = (key: "start" | "done" | "terminate" | "diamond") => (context: MeasureContext) => ({
  width: context.tokens.actionFlow[key],
  height: context.tokens.actionFlow[key],
});

const centre = (placed: PlacedNode) => ({ x: placed.box.x + placed.box.width / 2, y: placed.box.y + placed.box.height / 2 });

const startPainter = controlPainter("af-start", square("start"), (placed, context) => {
  const c = centre(placed);
  return `<circle ${attrs({ cx: c.x, cy: c.y, r: placed.box.width / 2, fill: context.theme.actionFlow.ink })}/>`;
});

const donePainter = controlPainter("af-done", square("done"), (placed, context) => {
  const c = centre(placed);
  const af = context.tokens.actionFlow;
  const ink = context.theme.actionFlow.ink;
  return (
    `<circle ${attrs({ cx: c.x, cy: c.y, r: placed.box.width / 2 - af.doneRing / 2, fill: context.theme.actionFlow.diamondFill, stroke: ink, "stroke-width": af.doneRing })}/>` +
    `<circle ${attrs({ cx: c.x, cy: c.y, r: af.doneInner / 2, fill: ink })}/>`
  );
});

const terminatePainter = controlPainter("af-terminate", square("terminate"), (placed, context) => {
  const c = centre(placed);
  const af = context.tokens.actionFlow;
  const ink = context.theme.actionFlow.ink;
  const r = placed.box.width / 2 - af.doneRing / 2;
  const d = r * Math.SQRT1_2;
  return (
    `<circle ${attrs({ cx: c.x, cy: c.y, r, fill: context.theme.actionFlow.diamondFill, stroke: ink, "stroke-width": af.doneRing })}/>` +
    `<path ${attrs({ d: `M${n(c.x - d)},${n(c.y - d)} L${n(c.x + d)},${n(c.y + d)} M${n(c.x - d)},${n(c.y + d)} L${n(c.x + d)},${n(c.y - d)}`, stroke: ink, "stroke-width": af.doneRing, "stroke-linecap": "round" })}/>`
  );
});

// The bar stands across the flow: vertical when the view flows left to right, horizontal when
// it is turned to flow top to bottom.
const barPainter: ShapePainter = {
  id: "af-bar",
  measure: (node, context): ShapeMetrics => {
    const { barThickness, barLength } = context.tokens.actionFlow;
    return node.turned
      ? { width: barLength, height: barThickness, childInset: NO_INSET }
      : { width: barThickness, height: barLength, childInset: NO_INSET };
  },
  paint(placed, context) {
    const { box } = placed;
    const name = placed.node.header[0]?.map((part) => part.text).join("");
    const bar = `<rect ${attrs({ x: box.x, y: box.y, width: box.width, height: box.height, rx: Math.min(box.width, box.height) / 3, fill: context.theme.actionFlow.ink })}/>`;
    return nodeGroup(placed, (name ? `<title>${esc(name)}</title>` : "") + bar);
  },
};

const diamondPainter = controlPainter("af-diamond", square("diamond"), (placed, context) => {
  const { box } = placed;
  const c = centre(placed);
  const inset = context.tokens.actionFlow.diamondStroke / 2;
  const d = `M${n(c.x)},${n(box.y + inset)} L${n(box.x + box.width - inset)},${n(c.y)} L${n(c.x)},${n(box.y + box.height - inset)} L${n(box.x + inset)},${n(c.y)} Z`;
  return `<path ${attrs({ d, fill: context.theme.actionFlow.diamondFill, stroke: context.theme.actionFlow.diamondStroke, "stroke-width": context.tokens.actionFlow.diamondStroke, "stroke-linejoin": "round" })}/>`;
});

/** An action box with the send or accept flag in its top left corner (8.2.3.17). */
function flaggedPainter(id: string, flag: (x: number, y: number, w: number, h: number) => string): ShapePainter {
  const base = boxPainter({ id, palette: "usage", radius: (c) => c.tokens.radius.usage, stroke: (c) => c.tokens.stroke.usage, accent: true, shadow: true });
  return {
    id,
    measure(node, context) {
      const metrics = base.measure(node, context);
      const af = context.tokens.actionFlow;
      return { ...metrics, width: metrics.width + 2 * (af.flagW + af.flagInset) };
    },
    paint(placed, context) {
      const af = context.tokens.actionFlow;
      const x = placed.box.x + context.tokens.space.accentW + af.flagInset;
      const y = placed.box.y + af.flagInset;
      const glyph = `<path ${attrs({ d: flag(x, y, af.flagW, af.flagH), fill: context.theme.actionFlow.flag })}/>`;
      return base.paint(placed, context).replace(/<\/g>$/, `${glyph}</g>`);
    },
  };
}

const sendPainter = flaggedPainter("af-send", (x, y, w, h) => `M${n(x)},${n(y)} H${n(x + w * 0.62)} L${n(x + w)},${n(y + h / 2)} L${n(x + w * 0.62)},${n(y + h)} H${n(x)} Z`);
const acceptPainter = flaggedPainter("af-accept", (x, y, w, h) => `M${n(x)},${n(y)} H${n(x + w)} V${n(y + h)} H${n(x)} L${n(x + w * 0.38)},${n(y + h / 2)} Z`);

/** A parameter: a small box on its action's border with its direction inside (`pdh`, `pdv`). */
const pinPainter: PortPainter = {
  id: "af-pin",
  size: (_port, context) => ({ width: context.tokens.actionFlow.pinSize, height: context.tokens.actionFlow.pinSize }),
  paint(placed, _owner, context) {
    const { box, port, side } = placed;
    const af = context.tokens.actionFlow;
    const theme = context.theme.actionFlow;
    const parts = [`<rect ${attrs({ x: box.x, y: box.y, width: box.width, height: box.height, rx: af.pinRadius, fill: theme.pinFill, stroke: theme.pinStroke, "stroke-width": af.pinStroke })}/>`];
    const inward = side === "west" ? { x: 1, y: 0 } : side === "east" ? { x: -1, y: 0 } : side === "north" ? { x: 0, y: 1 } : { x: 0, y: -1 };
    const cx = box.x + box.width / 2;
    const cy = box.y + box.height / 2;
    const half = context.tokens.portArrow.length / 2;
    const wing = context.tokens.portArrow.width / 2;
    const glyph = { fill: "none", stroke: theme.pinGlyph, "stroke-width": context.tokens.portArrow.stroke, "stroke-linecap": "round", "stroke-linejoin": "round" };
    const head = (dx: number, dy: number) => {
      const tip = { x: cx + dx * half, y: cy + dy * half };
      const back = { x: tip.x - dx * wing, y: tip.y - dy * wing };
      return `M${n(back.x - dy * wing)},${n(back.y + dx * wing)} L${n(tip.x)},${n(tip.y)} L${n(back.x + dy * wing)},${n(back.y - dx * wing)}`;
    };
    const shaft = `M${n(cx - inward.x * half)},${n(cy - inward.y * half)} L${n(cx + inward.x * half)},${n(cy + inward.y * half)}`;
    const sign = port.direction === "in" ? 1 : port.direction === "out" ? -1 : 0;
    const heads = sign === 0 ? `${head(inward.x, inward.y)} ${head(-inward.x, -inward.y)}` : head(inward.x * sign, inward.y * sign);
    parts.push(`<path ${attrs({ d: `${shaft} ${heads}`, ...glyph })}/>`);
    if (port.label && placed.labelBox) {
      const palette = { port: theme.pinLabel, portType: theme.pinLabelType } as Palette;
      parts.push(textLine(port.label, placed.labelBox.x, baselineOf(port.label, placed.labelBox.y, context), context, palette));
    }
    return `<g ${attrs({ class: "vr-port vr-pin", "data-id": port.id, "data-node": port.ref?.node })}>${parts.join("")}</g>`;
  },
};

/** Where successions meet an action: a layout anchor with nothing drawn, just outside its border. */
const CONTROL_PORT_SIZE = 1;
const controlPortPainter: PortPainter = {
  id: "af-control",
  size: () => ({ width: CONTROL_PORT_SIZE, height: CONTROL_PORT_SIZE }),
  paint: () => "",
};

/** A succession or flow line: dashed or solid, open head or a filled head in the flow colour. */
function flowLine(id: string, options: { dashed: boolean; head: "open" | "filled" }): EdgePainter {
  return {
    id,
    glyphStretch: (context) => headStretch(options.head, context),
    paint(placed, context) {
      if (placed.points.length < 2) return "";
      const theme = context.theme;
      const isFlow = options.head === "filled";
      const headColour = isFlow ? theme.flow.arrow : theme.edge.stroke;
      // A succession already ends short of the border, by the size of its anchor.
      const clearance = tipClearance(context) - (isFlow ? 0 : CONTROL_PORT_SIZE);
      const head = arrowHead(placed.points, true, options.head, context, headColour, headColour, clearance);
      const route = shorten(placed.points, true, head.inset);
      const dash = options.dashed ? context.tokens.actionFlow.successionDash : undefined;
      const line = `<path ${attrs({ d: roundedPath(route, context.tokens.radius.edgeCorner), fill: "none", stroke: theme.edge.stroke, "stroke-width": context.tokens.stroke.edge, "stroke-dasharray": dash, "stroke-linejoin": "round" })}/>`;
      const palette = (isFlow ? { edgeLabel: theme.flow.label, edgeKeyword: theme.flow.label } : { edgeLabel: theme.edge.label, edgeKeyword: theme.edge.keyword }) as Palette;
      return edgeGroup(placed, line + head.svg + paintLabels(placed.labels, context, palette, isFlow ? theme.flow.pillFill : theme.edge.labelFill));
    },
  };
}

export const actionFlowModule: RendererModule = {
  id: "action-flow",
  kinds: [{ kind: "action-flow-view", build: buildActionFlow }],
  shapes: [startPainter, donePainter, terminatePainter, barPainter, diamondPainter, sendPainter, acceptPainter],
  ports: [pinPainter, controlPortPainter],
  edgeStyles: [
    flowLine("af-succession", { dashed: true, head: "open" }),
    flowLine("af-flow", { dashed: false, head: "filled" }),
    flowLine("af-succession-flow", { dashed: true, head: "filled" }),
  ],
};
