// Interconnection View (SysML v2 9.2.20.2.6), the IBD. Notation:
//   8.2.3.12 ports: `port-l`/`port-r` with `pdh` (a square on the owner's border with a
//            direction arrow) and `port-label = QualifiedName (':' QualifiedName)?`, `~` for a
//            conjugated port type;
//   8.2.3.13 connections: `connection-graphical` with `connection-label = UsageDeclaration`;
//            `binding-connection` (drawn by the core binding style, labelled `=`);
//   8.2.3.14 interfaces: `interface-connection`, `'«interface»'? interface-label flow-node*`;
//   8.2.3.16 flows: `flow-on-connection`, a connection between port nodes that carries
//            `flow-node*`, each `flow-node-r`/`flow-node-l` a filled triangle on the line that
//            points the way its flow goes, with its `flow-label`
//            (`UsageDeclaration? ('of' FlowPayloadFeatureMember)? | FlowPayloadFeatureMember`);
//            a flow without a connection under it is a `flow` edge with the same node.
//
// What this module decides, all of it presentation: a flow whose ends are the drawn ends of a
// connection or interface rides that connection as a flow node instead of a second line; the
// connection runs the way its flows go, so the layering reads source to target; on a part whose
// directed ports fix their sides, a port without a direction sits on the side its connections
// leave or enter. Every fact (ends, payload, conjugation, direction) is read from the product;
// a payload is labelled with the last segment of its qualified name, as types are.
import { drawnEdgeKind, genericContent, keywordOf, typeLabels } from "../generic.ts";
import type { PlacedEdge, PlacedLabel, Point } from "../geometry.ts";
import type { ProductNode } from "../input.ts";
import type { BuildContext, EdgePainter, PaintContext, RendererModule } from "../registry.ts";
import { run, type SceneContent, type SceneEdge, type SceneEdgeLabel, type SceneNode, type ScenePort, type Side, type TextLine } from "../scene.ts";
import { edgeGroup, paintLabels } from "../paint/edges.ts";
import { attrs, baselineOf, n, roundedPath, textLine } from "../paint/svg.ts";
import { TOKENS, type Palette } from "../tokens.ts";

/** The edge style of a connection, interface or bare flow drawn by this module. */
export const CONNECTION_STYLE = "interconnection.connection";
/** A bare succession flow: the connection style with a dashed line (8.2.3.16 `succession-flow`). */
export const SUCCESSION_FLOW_STYLE = "interconnection.succession-flow";

/** One flow node on a connection: its label and which way it points along the drawn route. */
export interface FlowNode {
  line: TextLine;
  /** `forward`: from the edge's source to its target (`flow-node-r` when the route runs right). */
  direction: "forward" | "reverse";
  /** The flow usage's product node, for navigation. */
  node: number;
}

/**
 * An edge label that holds the flow nodes of one connection. ELK reserves room for all of them
 * at once (the label's `line` is their labels side by side); the painter draws each node.
 */
export interface FlowGroupLabel extends SceneEdgeLabel {
  flows: FlowNode[];
}

const isFlowGroup = (label: SceneEdgeLabel): label is FlowGroupLabel => Array.isArray((label as FlowGroupLabel).flows);

/** Product edge kinds that carry items (8.2.3.16); a succession flow is a `flow` edge too. */
const FLOW_KINDS: ReadonlySet<string> = new Set(["flow"]);

/** Connectors that bind their ends rather than connect them. */
const BINDING_METACLASSES: ReadonlySet<string> = new Set(["BindingConnectorAsUsage", "BindingConnector"]);

/** Spaces between two flow labels in the group's measured line. */
const FLOW_GAP = "        ";

/** The last segment of a qualified name, the way a type is labelled in the product. */
function simpleName(qualifiedName: string): string {
  const segments = qualifiedName.split("::");
  return segments[segments.length - 1] ?? qualifiedName;
}

/** The labels of the flow's payload types, from its `flowPayloadType` relationships. */
function payloadLabels(context: BuildContext, flow: number): string[] {
  const labels: string[] = [];
  for (const relationship of context.projection.relationships) {
    if (relationship.source !== flow || relationship.kind !== "flowPayloadType") continue;
    const target = relationship.target;
    if ("node" in target) {
      const node = context.projection.nodes[target.node];
      if (node?.name) labels.push(node.name);
    } else if ("reference" in target) {
      const reference = context.product.references[target.reference];
      if (reference?.kind === "qualified-name") labels.push(simpleName(reference.qualifiedName));
    } else {
      labels.push(`(${target.status} payload)`);
    }
  }
  return labels;
}

/** `name : FlowType of Payload`, `name of Payload`, or `Payload` (8.2.3.16 `flow-label`). */
export function flowLabel(context: BuildContext, flow: number): TextLine {
  const node = context.projection.nodes[flow];
  const line: TextLine = [];
  const types = node ? typeLabels(node) : [];
  if (node?.name) line.push(run(node.name, "edgeLabel"));
  if (types.length > 0) line.push(run(`${node?.name ? " : " : ": "}${types.join(", ")}`, "edgeLabel"));
  const payload = payloadLabels(context, flow);
  if (payload.length > 0) {
    if (line.length > 0) line.push(run(" of ", "edgeKeyword"));
    line.push(run(payload.join(", "), "edgeLabel"));
  }
  if (line.length === 0) line.push(run(`«${keywordOf(node?.metaclass ?? "FlowUsage")}»`, "edgeKeyword"));
  return line;
}

/**
 * The label of a connection or interface (8.2.3.13 `connection-label`, 8.2.3.14
 * `interface-connection`): `«interface» name : Type` on one line, the type set back like a node's
 * type. Null when there is nothing to say.
 */
function connectionLabel(node: ProductNode | undefined): SceneEdgeLabel | null {
  if (!node) return null;
  const types = typeLabels(node);
  const declaration: TextLine = [];
  if (node.name) declaration.push(run(node.name, "edgeLabel"));
  if (types.length > 0) declaration.push(run(`${node.name ? " " : ""}: ${types.join(", ")}`, "edgeKeyword"));
  const keyword: TextLine = node.metaclass === "InterfaceUsage" ? [run("«interface»", "edgeKeyword")] : [];
  if (keyword.length === 0) return declaration.length > 0 ? { line: declaration, placement: "center" } : null;
  return { line: declaration.length > 0 ? [...keyword, run(" ", "edgeLabel"), ...declaration] : keyword, placement: "center" };
}

function groupLabel(flows: FlowNode[]): FlowGroupLabel {
  const line: TextLine = [];
  flows.forEach((flow, index) => {
    if (index > 0) line.push(run(FLOW_GAP, "edgeLabel"));
    line.push(...flow.line);
  });
  return { line, placement: "center", flows };
}

/** Puts every flow whose drawn ends are a connection's drawn ends on that connection. */
function rideFlowsOnConnections(content: SceneContent, context: BuildContext): SceneEdge[] {
  const edges = context.projection.edges;
  const product = (edge: SceneEdge) => (edge.ref?.edge !== undefined ? edges[edge.ref.edge] : undefined);
  const key = (a: string, b: string) => (a < b ? `${a}\u0000${b}` : `${b}\u0000${a}`);

  const connections = new Map<string, SceneEdge>();
  // A flow that a connection or interface owns (declared in its body or inherited from its
  // definition) rides that connection, even when another one joins the same two ends.
  const connectionOf = new Map<number, SceneEdge>();
  const flowsOn = new Map<SceneEdge, FlowNode[]>();
  for (const edge of content.edges) {
    if (product(edge)?.kind !== "connector" || edge.style !== "connection") continue;
    const origin = context.projection.nodes[product(edge)!.origin];
    if (origin && BINDING_METACLASSES.has(origin.metaclass)) continue;
    const pair = key(edge.source, edge.target);
    if (!connections.has(pair)) connections.set(pair, edge);
    if (!connectionOf.has(product(edge)!.origin)) connectionOf.set(product(edge)!.origin, edge);
  }
  const ownerConnection = (flow: number, pair: string) => {
    const owner = context.projection.nodes[flow]?.owner;
    const edge = owner === null || owner === undefined ? undefined : connectionOf.get(owner);
    return edge && key(edge.source, edge.target) === pair ? edge : undefined;
  };

  const drawn: SceneEdge[] = [];
  for (const edge of content.edges) {
    const productEdge = product(edge);
    if (!productEdge || !FLOW_KINDS.has(productEdge.kind) || !["flow", "succession-flow", "relationship"].includes(edge.style)) {
      drawn.push(edge);
      continue;
    }
    const flow: FlowNode = { line: flowLabel(context, productEdge.origin), direction: "forward", node: productEdge.origin };
    const succession = drawnEdgeKind(productEdge, context.projection.nodes) === "successionFlow";
    const pair = key(edge.source, edge.target);
    const carrier = ownerConnection(productEdge.origin, pair) ?? connections.get(pair);
    if (carrier) {
      // On a connection a succession flow has the flow's glyph (8.2.3.16 `sflow-node`): only its
      // keyword tells the two apart, so it is always shown there.
      if (succession && flow.line[0]?.text !== "«succession flow»") flow.line = [run("«succession flow» ", "edgeKeyword"), ...flow.line];
      flow.direction = carrier.source === edge.source ? "forward" : "reverse";
      const list = flowsOn.get(carrier) ?? [];
      list.push(flow);
      flowsOn.set(carrier, list);
    } else {
      const style = succession ? SUCCESSION_FLOW_STYLE : CONNECTION_STYLE;
      drawn.push({ ...edge, style, labels: [groupLabel([flow])] });
    }
  }

  return drawn.map((edge) => {
    if (product(edge)?.kind !== "connector" || edge.style !== "connection") return edge;
    const origin = edge.ref?.node !== undefined ? context.projection.nodes[edge.ref.node] : undefined;
    // A binding connector says its ends are the same thing (8.2.3.13 `binding-connection`).
    if (origin && BINDING_METACLASSES.has(origin.metaclass)) return { ...edge, style: "binding", labels: [{ line: [run("=", "edgeLabel")] }] };
    const name = connectionLabel(origin);
    let flows = flowsOn.get(edge) ?? [];
    let oriented = edge;
    // Run the connection the way most of its flows go, so the layering reads source to target.
    const reverse = flows.filter((flow) => flow.direction === "reverse").length;
    if (reverse * 2 > flows.length) {
      oriented = { ...edge, source: edge.target, target: edge.source };
      flows = flows.map((flow) => ({ ...flow, direction: flow.direction === "forward" ? "reverse" : "forward" }));
    }
    const labels: SceneEdgeLabel[] = [];
    // The flow nodes come first, so each label sits right beside its triangle on the line; the
    // connection's own label follows them.
    // Flows against the line come first and flows along it last, so on the line the two sets of
    // triangles point away from each other rather than tip to tip.
    flows = [...flows.filter((flow) => flow.direction === "reverse"), ...flows.filter((flow) => flow.direction === "forward")];
    if (flows.length > 0) labels.push(groupLabel(flows));
    if (name) labels.push(name);
    // A bare connection keeps the core style; this module's style adds only its labels.
    return labels.length > 0 ? { ...oriented, style: CONNECTION_STYLE, labels } : oriented;
  });
}

/**
 * The side a port without a direction sits on, when its owner has directed ports that fix their
 * sides: the side its drawn connections leave (east) or enter (west). A connection to something inside the port's own owner counts the other way, as
 * it runs inward from the boundary.
 */
function placeUndirectedPorts(nodes: SceneNode[], edges: SceneEdge[]): void {
  const ownerOf = new Map<string, SceneNode>();
  const parentOf = new Map<string, SceneNode>();
  const visit = (node: SceneNode, parent: SceneNode | undefined) => {
    if (parent) parentOf.set(node.id, parent);
    for (const port of node.ports) ownerOf.set(port.id, node);
    node.children.forEach((child) => visit(child, node));
  };
  nodes.forEach((node) => visit(node, undefined));
  const inside = (id: string, ancestor: SceneNode): boolean => {
    let current: SceneNode | undefined = ownerOf.get(id) ?? findNode(nodes, id);
    while (current) {
      if (current === ancestor) return true;
      current = parentOf.get(current.id);
    }
    return false;
  };
  const votes = new Map<string, number>();
  for (const edge of edges) {
    for (const [end, other, outward] of [
      [edge.source, edge.target, 1],
      [edge.target, edge.source, -1],
    ] as const) {
      const owner = ownerOf.get(end);
      if (!owner) continue;
      const vote = inside(other, owner) ? -outward : outward;
      votes.set(end, (votes.get(end) ?? 0) + vote);
    }
  }
  const fixed = (port: ScenePort) => port.side !== undefined || port.direction === "in" || port.direction === "out";
  const assign = (node: SceneNode) => {
    // ELK frees every port of a node as soon as one has no side; a node whose ports are all
    // undirected is left to ELK, which then picks the sides that shorten its connections.
    if (!node.ports.some(fixed)) {
      node.children.forEach(assign);
      return;
    }
    node.ports = node.ports.map((port) => {
      if (fixed(port)) return port;
      const side: Side = (votes.get(port.id) ?? 0) > 0 ? "east" : "west";
      return { ...port, side };
    });
    node.children.forEach(assign);
  };
  nodes.forEach(assign);
}

function findNode(nodes: readonly SceneNode[], id: string): SceneNode | undefined {
  for (const node of nodes) {
    if (node.id === id) return node;
    const inner = findNode(node.children, id);
    if (inner) return inner;
  }
  return undefined;
}

/**
 * Distance ELK keeps between an edge and its labels: room for half a flow triangle and a gap,
 * so the triangle on the line never touches its pill.
 */
function flowNodeClearance(): number {
  return Math.ceil(TOKENS.arrow.filled.width / 2 + 2 * TOKENS.space.edgeLabelPadY);
}

/** Adds ELK options to every node that lays out children (ELK reads spacing per parent). */
function withLayoutOptions(nodes: SceneNode[], options: Record<string, string>): SceneNode[] {
  return nodes.map((node) =>
    node.children.length > 0
      ? { ...node, layoutOptions: { ...(node.layoutOptions ?? {}), ...options }, children: withLayoutOptions(node.children, options) }
      : node,
  );
}

// ---------------------------------------------------------------- painting

interface Anchor {
  point: Point;
  /** Unit direction of the route segment the point lies on, source to target. */
  along: Point;
  /** Length of that segment. */
  length: number;
}

/** Whether `point` lies on the axis-parallel or straight segment from `a` to `b`. */
function onSegment(point: Point, a: Point, b: Point): boolean {
  const cross = (b.x - a.x) * (point.y - a.y) - (b.y - a.y) * (point.x - a.x);
  const within = (v: number, p: number, q: number) => v >= Math.min(p, q) - 0.5 && v <= Math.max(p, q) + 0.5;
  return Math.abs(cross) <= 0.5 * Math.hypot(b.x - a.x, b.y - a.y) && within(point.x, a.x, b.x) && within(point.y, a.y, b.y);
}

/** The point of the route nearest to `target`, kept off the segment's corners. */
function nearestOnRoute(points: readonly Point[], target: Point, margin: number): Anchor {
  let best: (Anchor & { distance: number }) | undefined;
  for (let i = 0; i < points.length - 1; i += 1) {
    const a = points[i];
    const b = points[i + 1];
    const length = Math.hypot(b.x - a.x, b.y - a.y);
    if (length === 0) continue;
    const along = { x: (b.x - a.x) / length, y: (b.y - a.y) / length };
    const lo = Math.min(margin, length / 2);
    const offset = Math.max(lo, Math.min(length - lo, (target.x - a.x) * along.x + (target.y - a.y) * along.y));
    const point = { x: a.x + along.x * offset, y: a.y + along.y * offset };
    const distance = Math.hypot(point.x - target.x, point.y - target.y);
    // Prefer the longer segment on a tie, so the node does not sit on a short jog.
    if (!best || distance < best.distance - 0.5 || (Math.abs(distance - best.distance) <= 0.5 && length > best.length)) {
      best = { point, along, length, distance };
    }
  }
  return best ?? { point: points[0], along: { x: 1, y: 0 }, length: 0 };
}

function flowNodes(placed: PlacedLabel, flows: FlowNode[], route: readonly Point[], context: PaintContext): string {
  const tokens = context.tokens;
  const theme = context.theme;
  const arrow = tokens.arrow.filled;
  const padX = tokens.space.edgeLabelPadX;
  const palette = { edgeLabel: theme.flow.label, edgeKeyword: theme.flow.label } as Palette;
  const spacing = context.measure.width(FLOW_GAP, "edgeLabel") - 2 * padX;
  const box = placed.box;
  const parts: string[] = [];
  // The labels fill the box ELK reserved for the group, side by side, as plain text in the flow
  // colour. Every triangle of the group sits on the one route segment nearest the group, so the
  // triangles never land on another stretch of the line: under each label when the segment runs
  // along the labels, or spread along the segment beside them when it runs across.
  const margin = arrow.length + tokens.radius.edgeCorner;
  const groupAnchor = nearestOnRoute(route, { x: box.x + box.width / 2, y: box.y + box.height / 2 }, margin);
  const segment = route.slice(0, -1).map((a, i) => [a, route[i + 1]] as const).find(([a, b]) => onSegment(groupAnchor.point, a, b));
  let x = box.x;
  const anchors = flows.map((flow) => {
    const width = context.measure.lineWidth(flow.line) + 2 * padX;
    const pill = { x, y: box.y, width, height: box.height };
    x += width + spacing;
    const centre = { x: pill.x + pill.width / 2, y: pill.y + pill.height / 2 };
    return { flow, pill, anchor: segment ? nearestOnRoute(segment, centre, margin) : groupAnchor };
  });
  // Beside a vertical segment the labels project to one point: stack the triangles along it, a
  // line of text apart, and set each label level with its own triangle.
  const vertical = anchors.length > 1 && Math.abs(groupAnchor.along.y) > Math.abs(groupAnchor.along.x);
  const step = Math.max(arrow.length * 1.8, Math.max(...flows.map((flow) => context.measure.lineHeightOf(flow.line))) + tokens.space.edgeLabelPadY * 2);
  anchors.forEach(({ flow, pill, anchor }, index) => {
    // The stack grows up from the group's own row, away from the connection's label below it.
    const shift = vertical ? (index - (anchors.length - 1)) * step * Math.sign(groupAnchor.along.y) : 0;
    const from = vertical ? groupAnchor : anchor;
    const at = { x: from.point.x + from.along.x * shift, y: from.point.y + from.along.y * shift };
    const sign = flow.direction === "forward" ? 1 : -1;
    const dir = { x: anchor.along.x * sign, y: anchor.along.y * sign };
    const tip = { x: at.x + (dir.x * arrow.length) / 2, y: at.y + (dir.y * arrow.length) / 2 };
    const base = { x: at.x - (dir.x * arrow.length) / 2, y: at.y - (dir.y * arrow.length) / 2 };
    const normal = { x: -dir.y * (arrow.width / 2), y: dir.x * (arrow.width / 2) };
    parts.push(
      `<g ${attrs({ class: "vr-flow-node", "data-node": flow.node })}>` +
        `<path ${attrs({ d: `M${n(tip.x)},${n(tip.y)} L${n(base.x + normal.x)},${n(base.y + normal.y)} L${n(base.x - normal.x)},${n(base.y - normal.y)} Z`, fill: theme.flow.arrow })}/>` +
        (vertical ? besideLine(flow.line, at, box.x + box.width / 2 < at.x, arrow.width / 2 + padX, context, palette) :
        textLine(flow.line, pill.x + pill.width / 2, baselineOf(flow.line, pill.y + tokens.space.edgeLabelPadY, context), context, palette, "middle")) +
        `</g>`,
    );
  });
  return parts.join("");
}

/** A flow label level with its triangle on a vertical line, on the side ELK reserved for it. */
function besideLine(line: TextLine, at: Point, left: boolean, gap: number, context: PaintContext, palette: Palette): string {
  const top = at.y - context.measure.lineHeightOf(line) / 2;
  const x = left ? at.x - gap - context.measure.lineWidth(line) : at.x + gap;
  return textLine(line, x, baselineOf(line, top, context), context, palette, "start");
}

/** A connection, interface or bare flow: one line, its declaration label and its flow nodes. */
function connectionPainter(id: string, dashed: boolean): EdgePainter {
  return {
    id,
    paint(placed: PlacedEdge, context: PaintContext) {
      if (placed.points.length < 2) return "";
      const theme = context.theme;
      const dash = dashed ? context.tokens.dash.succession : undefined;
      const line = `<path ${attrs({ d: roundedPath(placed.points, context.tokens.radius.edgeCorner), fill: "none", stroke: theme.edge.stroke, "stroke-width": context.tokens.stroke.edge, "stroke-dasharray": dash, "stroke-linejoin": "round" })}/>`;
      const plain = placed.labels.filter((label) => !isFlowGroup(label.label));
      const palette = { edgeLabel: theme.edge.label, edgeKeyword: theme.edge.keyword } as Palette;
      const groups = placed.labels
        .filter((label) => isFlowGroup(label.label))
        .map((label) => flowNodes(label, (label.label as FlowGroupLabel).flows, placed.points, context));
      return edgeGroup(placed, line + paintLabels(plain, context, palette, theme.edge.labelFill) + groups.join(""));
    },
  };
}

export const connectionStyle = connectionPainter(CONNECTION_STYLE, false);
export const successionFlowStyle = connectionPainter(SUCCESSION_FLOW_STYLE, true);

export const interconnectionModule: RendererModule = {
  id: "interconnection",
  kinds: [
    {
      kind: "interconnection-view",
      build(context) {
        // An interconnection view presents exposed features as nodes, nested features as nested
        // nodes and connections between them as edges (9.2.20.2.6). A definition inside an exposed
        // package is not a feature, so it is not drawn; an exposed definition (the usual
        // `expose SystemContext;`) stays the box its features are drawn in.
        const roots = new Set(context.projection.exposedRoots);
        const content = genericContent(context, {
          depth: Number.POSITIVE_INFINITY,
          omit: (node, index) => node.notationRole === "definition" && !roots.has(index),
        });
        const edges = rideFlowsOnConnections(content, context);
        const nodes = content.nodes;
        placeUndirectedPorts(nodes, edges);
        const clearance = { "elk.spacing.edgeLabel": String(flowNodeClearance()) };
        return {
          ...content,
          nodes: withLayoutOptions(nodes, clearance),
          edges,
          // ELK cannot separate components under INCLUDE_CHILDREN, so it is not asked to.
          layoutOptions: { ...clearance, "elk.direction": "RIGHT", "elk.separateConnectedComponents": "false" },
        };
      },
    },
  ],
  edgeStyles: [connectionStyle, successionFlowStyle],
};
