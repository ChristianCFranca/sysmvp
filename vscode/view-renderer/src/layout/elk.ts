// Layout with ELK (layered, orthogonal routing, nested hierarchy). The scene's shapes are sized
// by their painters from measured text; ELK places nodes, ports, edges and edge labels; the
// result is returned in absolute coordinates.
import ELK from "elkjs/lib/elk.bundled.js";
import type { ElkExtendedEdge, ElkLabel, ElkNode, ElkPort, LayoutOptions } from "elkjs/lib/elk-api.js";
import { besideExtent, placeBeside, type Beside } from "./beside.ts";
import { headerCentre, isTabCrossed, widthWithRoom } from "./header.ts";
import { sideOf, type Box, type PlacedEdge, type PlacedNode, type PlacedPort, type PlacedScene, type Point } from "../geometry.ts";
import type { MeasureContext, Registry, ShapeMetrics } from "../registry.ts";
import { boxesAround, type Scene, type SceneEdgeLabel, type SceneNode, type ScenePort, type Side, type TextLine } from "../scene.ts";

const ELK_SIDE: Record<Side, string> = { north: "NORTH", south: "SOUTH", east: "EAST", west: "WEST" };

/**
 * How far from a box the lines of a scene may first bend: past the longest glyph any of them has
 * there, its gap and the rounded corner. A scene without glyphs keeps the plain gap.
 */
function firstBend(scene: Scene, registry: Registry, context: MeasureContext): number {
  const { space, radius } = context.tokens;
  const glyph = Math.max(0, ...scene.edges.map((edge) => registry.edgeStyle(edge.style).glyphStretch?.(context) ?? 0));
  return glyph === 0 ? space.edgeNodeGap : Math.max(space.edgeNodeGap, Math.ceil(glyph + space.arrowBendGap + radius.edgeCorner));
}

/** Spacing options every graph level gets; ELK reads them on each parent. */
function spacing(context: MeasureContext, bend: number): LayoutOptions {
  const s = context.tokens.space;
  return {
    "elk.spacing.nodeNode": String(s.nodeNodeGap),
    "elk.layered.spacing.nodeNodeBetweenLayers": String(s.layerGap),
    "elk.spacing.edgeNode": String(s.edgeNodeGap),
    "elk.spacing.edgeEdge": String(s.edgeEdgeGap),
    "elk.layered.spacing.edgeNodeBetweenLayers": String(bend),
    "elk.layered.spacing.edgeEdgeBetweenLayers": String(s.edgeEdgeGap),
    "elk.spacing.componentComponent": String(s.componentGap),
    "elk.spacing.portPort": String(s.portPortGap),
    "elk.spacing.labelPortHorizontal": String(s.portLabelGap),
    "elk.spacing.labelPortVertical": "3",
    "elk.spacing.edgeLabel": "4",
  };
}

/** The defaults a view-kind module's layout options are merged over. */
export function defaultLayoutOptions(context: MeasureContext, bend = context.tokens.space.edgeNodeGap): LayoutOptions {
  return {
    "elk.algorithm": "layered",
    "elk.direction": "DOWN",
    "elk.hierarchyHandling": "INCLUDE_CHILDREN",
    "elk.edgeRouting": "ORTHOGONAL",
    "elk.json.shapeCoords": "ROOT",
    "elk.json.edgeCoords": "ROOT",
    "elk.layered.nodePlacement.strategy": "NETWORK_SIMPLEX",
    "elk.layered.crossingMinimization.forceNodeModelOrder": "true",
    "elk.separateConnectedComponents": "true",
    "elk.aspectRatio": "1.6",
    "elk.portLabels.placement": "OUTSIDE",
    "elk.edgeLabels.placement": "CENTER",
    ...spacing(context, bend),
  };
}

/**
 * Lays the graph out. ELK 0.12's network simplex placement throws on some graphs with edges into
 * nested nodes: "NEdge must have a source and target NNode specified" (e.g. a relationship into a
 * drawn package) and "Cannot read properties of undefined (reading 'd')" (e.g. cross-hierarchy
 * bindings to north/inout ports under INCLUDE_CHILDREN with FIXED_ORDER/FIXED_SIDE constraints).
 * Brandes-Koepf handles both, so the drawing degrades slightly in alignment instead of failing.
 */
async function placed(graph: ElkNode): Promise<ElkNode> {
  try {
    return await new ELK().layout(graph);
  } catch (error) {
    const message = String(error);
    const isKnownSimplexCrash =
      message.includes("NEdge must have a source and target") ||
      message.includes("Cannot read properties of undefined");
    if (!isKnownSimplexCrash || graph.layoutOptions?.["elk.layered.nodePlacement.strategy"] === "BRANDES_KOEPF") {
      throw error;
    }
    return new ELK().layout({ ...graph, layoutOptions: { ...graph.layoutOptions, "elk.layered.nodePlacement.strategy": "BRANDES_KOEPF" } });
  }
}

export function labelSize(line: TextLine, context: MeasureContext, below: readonly TextLine[] = []): { width: number; height: number } {
  const s = context.tokens.space;
  const lines = [line, ...below];
  return {
    width: Math.ceil(Math.max(...lines.map((each) => context.measure.lineWidth(each))) + 2 * s.edgeLabelPadX),
    height: Math.ceil(lines.reduce((sum, each) => sum + context.measure.lineHeightOf(each), 0) + 2 * s.edgeLabelPadY),
  };
}

function defaultSide(port: ScenePort): Side | undefined {
  if (port.side) return port.side;
  if (port.direction === "in") return "west";
  if (port.direction === "out") return "east";
  return undefined;
}

/** What the first layout found that some boxes need beyond their own measure, by node id. */
interface Room {
  /** The width that leaves a header a place beside the lines through it. */
  widths: Map<string, number>;
  /** The space on the left that leaves a name tab clear of the lines to what is inside. */
  indents: Map<string, number>;
}

const NO_ROOM: Room = { widths: new Map(), indents: new Map() };

interface Built {
  /** The distance from a box to the first bend of its lines. */
  bend: number;
  room: Room;
  /** The boxes that an edge crosses the border of, by node id. */
  crossed: ReadonlySet<string>;
  metrics: Map<string, ShapeMetrics>;
  ports: Map<string, ScenePort>;
  labels: Map<string, SceneEdgeLabel>;
  /** What is drawn beside a node, by the id of that node. */
  beside: ReadonlyMap<string, Beside>;
}

/** The boxes with an end of some edge inside them and its other end outside. */
function crossedBoxes(scene: Scene): Set<string> {
  const around = boxesAround(scene.nodes);
  const crossed = new Set<string>();
  for (const { source, target } of scene.edges) {
    const [from, to] = [around.get(source) ?? [], around.get(target) ?? []];
    for (const box of from) if (!to.includes(box)) crossed.add(box);
    for (const box of to) if (!from.includes(box)) crossed.add(box);
  }
  return crossed;
}

/** The nodes drawn beside another, measured, by the id of that other one. */
function besideNodes(scene: Scene, registry: Registry, context: MeasureContext): Map<string, Beside> {
  const hosts = new Map<string, Beside>();
  for (const node of scene.nodes) {
    if (!node.beside) continue;
    const metrics = registry.shape(node.shape).measure(node, context);
    const beside: Beside = hosts.get(node.beside) ?? { turned: node.turned === true, nodes: [] };
    beside.nodes.push({
      node,
      width: Math.ceil(metrics.width),
      height: Math.ceil(metrics.height),
      edges: scene.edges
        .filter((edge) => edge.source === node.id || edge.target === node.id)
        .map((edge) => ({
          edge,
          label: edge.labels[0],
          size: edge.labels[0] ? (registry.edgeStyle(edge.style).labelSize?.(edge.labels[0], edge, context) ?? labelSize(edge.labels[0].line, context, edge.labels[0].below)) : { width: 0, height: 0 },
        })),
    });
    hosts.set(node.beside, beside);
  }
  return hosts;
}

/** Where ELK puts a port of `size` whose centre is at `ratio` of a `width` x `height` node: on
 * the border, outside the node on the west and east sides as ELK places ports itself. */
function portPosition(ratio: { x: number; y: number }, side: Side | undefined, size: { width: number; height: number }, width: number, height: number): { x: number; y: number } {
  const x = side === "west" ? -size.width : side === "east" ? width : ratio.x * width - size.width / 2;
  const y = side === "north" ? -size.height : side === "south" ? height : ratio.y * height - size.height / 2;
  return { x, y };
}

/**
 * The size a node needs so that ports placed at ratios along one side do not overlap each other
 * or the next port's label: each port takes its own extent and its label's along the side (a
 * label beside a north or south port runs along it), plus the port gap.
 */
function roomForRatioPorts(ports: readonly ScenePort[], sides: readonly (Side | undefined)[], width: number, height: number, registry: Registry, context: MeasureContext): { width: number; height: number } {
  const gap = context.tokens.space.portPortGap;
  let needW = width;
  let needH = height;
  for (const side of ["north", "south", "west", "east"] as const) {
    const horizontal = side === "north" || side === "south";
    const along = ports
      .map((port, index) => ({ port, side: sides[index] }))
      .filter((entry) => entry.side === side)
      .map(({ port }) => {
        const size = registry.port(port.shape).size(port, context);
        const label = port.label ? labelSize(port.label, context) : { width: 0, height: 0 };
        const extent = horizontal ? size.width + label.width : Math.max(size.height, label.height);
        return { at: horizontal ? port.ratio!.x : port.ratio!.y, extent: extent + gap };
      })
      .sort((a, b) => a.at - b.at);
    for (let index = 0; index + 1 < along.length; index += 1) {
      const span = along[index + 1].at - along[index].at;
      if (span <= 0) continue;
      // ELK may put a north or south port's label on either side of it.
      const extent = horizontal ? Math.max(along[index].extent, along[index + 1].extent) : along[index].extent;
      const need = Math.ceil(extent / span);
      if (horizontal) needW = Math.max(needW, need);
      else needH = Math.max(needH, need);
    }
  }
  return { width: needW, height: needH };
}

function elkNode(node: SceneNode, registry: Registry, context: MeasureContext, built: Built): ElkNode {
  const metrics = registry.shape(node.shape).measure(node, context);
  built.metrics.set(node.id, metrics);
  const sides = node.ports.map(defaultSide);
  const leaf = node.children.length === 0;
  const inset = metrics.childInset;
  // The size ELK starts from; it is also the size port ratios are measured against.
  let width = Math.ceil(Math.max(metrics.width, node.minWidth ?? 0, built.room.widths.get(node.id) ?? 0));
  let height = Math.ceil(Math.max(leaf ? metrics.height : metrics.height + inset.top + inset.bottom, node.minHeight ?? 0));
  // FIXED_RATIO is honoured on leaf nodes only: elkjs 0.12 fails on a node with children and
  // FIXED_RATIO ports under INCLUDE_CHILDREN. A node with children ignores the ratios.
  const ratios = leaf && node.ports.length > 0 && node.ports.every((port) => port.ratio !== undefined);
  if (ratios) ({ width, height } = roomForRatioPorts(node.ports, sides, width, height, registry, context));
  const ports: ElkPort[] = node.ports.map((port, index) => {
    built.ports.set(port.id, port);
    const size = registry.port(port.shape).size(port, context);
    const side = sides[index];
    return {
      id: port.id,
      width: size.width,
      height: size.height,
      ...(ratios ? portPosition(port.ratio!, side, size, width, height) : {}),
      layoutOptions: side ? { "elk.port.side": ELK_SIDE[side] } : ({} as LayoutOptions),
      // ELK ignores a label without text; the text is only a placeholder for its measured size.
      labels: port.label ? [{ id: `${port.id}:label`, text: plain(port.label), ...labelSize(port.label, context) }] : [],
    };
  });
  // A box that edges cross the border of has a side to keep only if it has ports. Told to keep its
  // sides without any, ELK takes those edges through its left and right, where a scene that reads
  // top to bottom leaves them no way, and joins the two ends with a diagonal over everything.
  const fixed = sides.every((side) => side !== undefined) && (sides.length > 0 || !built.crossed.has(node.id));
  const options: LayoutOptions = {
    "elk.portConstraints": ratios ? "FIXED_RATIO" : fixed ? "FIXED_SIDE" : "FREE",
    ...(node.layoutOptions ?? {}),
  };
  const base: ElkNode = { id: node.id, ports, layoutOptions: options };
  if (node.label && node.label.length > 0) {
    // Beside the shape, clear of the edges, which leave it along the reading direction.
    const [first, ...rest] = node.label;
    base.labels = [{
      id: `${node.id}:label`,
      text: node.label.map(plain).join("\n"),
      ...labelSize(first, context, rest),
      layoutOptions: { "elk.nodeLabels.placement": node.turned ? "OUTSIDE V_BOTTOM H_CENTER" : "OUTSIDE V_CENTER H_RIGHT" },
    }];
  }
  const beside = built.beside.get(node.id);
  if (beside) {
    // ELK keeps the room for what is beside a node as it does for a label there.
    const extent = besideExtent(beside, context);
    base.labels = [{
      id: `${node.id}:beside`,
      text: " ",
      ...(node.turned ? { width: extent.along, height: extent.away } : { width: extent.away, height: extent.along }),
      layoutOptions: { "elk.nodeLabels.placement": node.turned ? "OUTSIDE V_BOTTOM H_CENTER" : "OUTSIDE V_CENTER H_RIGHT" },
    }];
  }
  if (leaf && !ratios) {
    // Labels beside ports on the top or bottom run along that side: the node is made wide
    // enough for all of them side by side. In a turned scene ELK puts ports it may place freely
    // mostly on the top and bottom, so they count on both.
    for (const side of ["north", "south"] as const) {
      const along = node.ports.reduce((sum, port, index) => {
        const counted = sides[index] === side || (sides[index] === undefined && node.turned === true);
        if (!counted || !port.label) return sum;
        return sum + registry.port(port.shape).size(port, context).width + labelSize(port.label, context).width + 2 * context.tokens.space.portPortGap;
      }, 0);
      width = Math.max(width, Math.ceil(along));
    }
  }
  if (leaf) {
    if (ports.length === 0) return { ...base, width, height };
    // A node with ports grows to keep its ports apart; ports at fixed ratios keep their place.
    return {
      ...base,
      width,
      height,
      layoutOptions: {
        "elk.spacing.portPort": String(context.tokens.space.portPortGap),
        "elk.portLabels.placement": "OUTSIDE",
        "elk.nodeSize.constraints": ratios ? "MINIMUM_SIZE" : "PORTS MINIMUM_SIZE",
        "elk.nodeSize.minimum": `(${width},${height})`,
        ...options,
      },
    };
  }
  // elkjs 0.12 reads the minimum size of a box with children and ports transposed when the scene
  // is turned to read top to bottom (the box came out narrower than its own name); give it
  // transposed so the box gets the size asked for.
  const minimum = node.turned && node.ports.length > 0 ? `(${height},${width})` : `(${width},${height})`;
  return {
    ...base,
    layoutOptions: {
      ...spacing(context, built.bend),
      ...options,
      "elk.padding": `[top=${Math.ceil(metrics.height + inset.top)},left=${Math.max(inset.left, built.room.indents.get(node.id) ?? 0)},bottom=${inset.bottom},right=${inset.right}]`,
      "elk.nodeSize.constraints": "MINIMUM_SIZE",
      "elk.nodeSize.minimum": minimum,
    },
    children: node.children.map((child) => elkNode(child, registry, context, built)),
  };
}

/** Height of the frame's tab and specification block. */
export function frameHeaderHeight(scene: Scene, context: MeasureContext): number {
  const s = context.tokens.space;
  const rows = [...scene.frame.specification, ...scene.frame.warnings];
  const body = rows.reduce((sum, line) => sum + context.measure.lineHeightOf(line), 0);
  return s.frameTabH + (rows.length > 0 ? body + 2 * s.frameSpecPadY : 0) + s.frameSpecGap;
}

function frameMinWidth(scene: Scene, context: MeasureContext): number {
  const s = context.tokens.space;
  const tab = context.measure.lineWidth(scene.frame.title) + 2 * s.frameTabPadX + 8;
  const rows = [...scene.frame.specification, ...scene.frame.warnings].map((line) => context.measure.lineWidth(line) + 2 * s.frameTabPadX);
  return Math.max(tab, ...rows, 0);
}

/**
 * The scene laid out. When the lines that cross the border of some box run over its name, that
 * box gets room for both and the scene is laid out once more.
 */
export async function layoutScene(scene: Scene, registry: Registry, context: MeasureContext): Promise<PlacedScene> {
  const { scene: first, needed } = await layoutWith(scene, registry, context, NO_ROOM);
  if (needed.widths.size === 0 && needed.indents.size === 0) return first;
  return (await layoutWith(scene, registry, context, needed)).scene;
}

/** One layout, and what the boxes need whose name found no room between the lines. */
async function layoutWith(scene: Scene, registry: Registry, context: MeasureContext, room: Room): Promise<{ scene: PlacedScene; needed: Room }> {
  const s = context.tokens.space;
  const built: Built = { bend: firstBend(scene, registry, context), room, crossed: crossedBoxes(scene), metrics: new Map(), ports: new Map(), labels: new Map(), beside: besideNodes(scene, registry, context) };
  const aside = new Set([...built.beside.values()].flatMap((beside) => beside.nodes.map(({ node }) => node.id)));
  const asideEdges = new Set([...built.beside.values()].flatMap((beside) => beside.nodes.flatMap(({ edges }) => edges.map(({ edge }) => edge.id))));
  const laid = { nodes: scene.nodes.filter((node) => !aside.has(node.id)), edges: scene.edges.filter((edge) => !asideEdges.has(edge.id)) };
  const header = frameHeaderHeight(scene, context);
  const inset = s.frameInset + s.framePad;
  const edges: ElkExtendedEdge[] = laid.edges.map((edge) => ({
    id: edge.id,
    sources: [edge.against ? edge.target : edge.source],
    targets: [edge.against ? edge.source : edge.target],
    labels: edge.labels.map((label, index): ElkLabel => {
      const id = `${edge.id}:label:${index}`;
      built.labels.set(id, label);
      const size = registry.edgeStyle(edge.style).labelSize?.(label, edge, context) ?? labelSize(label.line, context, label.below);
      return {
        id,
        text: [label.line, ...(label.below ?? [])].map(plain).join("\n"),
        ...size,
        ...(label.inline ? { layoutOptions: { "elk.edgeLabels.inline": "true" } } : {}),
      };
    }),
  }));
  const graph: ElkNode = {
    id: "view",
    layoutOptions: {
      ...defaultLayoutOptions(context, built.bend),
      ...scene.layoutOptions,
      "elk.padding": `[top=${Math.ceil(s.frameInset + header + s.framePad)},left=${inset},bottom=${inset},right=${inset}]`,
    },
    children: laid.nodes.map((node) => elkNode(node, registry, context, built)),
    edges,
  };
  const result = await placed(graph);

  const place = (elk: ElkNode, node: SceneNode): PlacedNode => {
    const box = boxOf(elk);
    const children = new Map((elk.children ?? []).map((child) => [child.id, child]));
    const ports = new Map((elk.ports ?? []).map((port) => [port.id, port]));
    return {
      node,
      box,
      contentHeight: built.metrics.get(node.id)?.height ?? box.height,
      labelBox: node.label && elk.labels?.[0] ? boxOf(elk.labels[0]) : undefined,
      children: node.children.map((child) => place(children.get(child.id)!, child)),
      ports: node.ports.map((port): PlacedPort => {
        const placed = ports.get(port.id)!;
        const portBox = boxOf(placed);
        const label = placed.labels?.[0];
        return {
          port,
          box: portBox,
          side: sideOf(portBox, box, defaultSide(port)),
          labelBox: label ? boxOf(label) : undefined,
        };
      }),
    };
  };
  const roots = new Map((result.children ?? []).map((child) => [child.id, child]));
  const nodes = laid.nodes.map((node) => place(roots.get(node.id)!, node));

  const byId = new Map(scene.edges.map((edge) => [edge.id, edge]));
  const placedEdges: PlacedEdge[] = (result.edges ?? []).map((elk) => {
    const edge = byId.get(elk.id)!;
    const points: Point[] = [];
    for (const section of elk.sections ?? []) {
      const sectionPoints = [section.startPoint, ...(section.bendPoints ?? []), section.endPoint];
      for (const point of sectionPoints) {
        const last = points[points.length - 1];
        if (!last || last.x !== point.x || last.y !== point.y) points.push({ x: point.x, y: point.y });
      }
    }
    if (edge.against) points.reverse();
    return {
      edge,
      points,
      labels: (elk.labels ?? []).map((label) => ({ label: built.labels.get(label.id!)!, box: boxOf(label) })),
    };
  });

  for (const [host, beside] of built.beside) {
    const drawn = placeBeside(beside, boxOf(roots.get(host)!), boxOf(roots.get(host)!.labels![0]), context);
    nodes.push(...drawn.nodes);
    placedEdges.push(...drawn.edges);
  }

  const needed: Room = { widths: new Map(), indents: new Map() };
  const placeHeaders = (placed: readonly PlacedNode[]) => {
    for (const node of placed) {
      const { header, tab } = built.metrics.get(node.node.id) ?? {};
      const centre = headerCentre(node, header, placedEdges, context);
      if (centre === "crowded") needed.widths.set(node.node.id, widthWithRoom(node, header!, context));
      else node.headerCentre = centre;
      if (tab && isTabCrossed(node, tab, placedEdges)) needed.indents.set(node.node.id, tab.width + s.headerLineGap);
      placeHeaders(node.children);
    }
  };
  placeHeaders(nodes);

  const width = Math.max(Math.ceil(result.width ?? 0), Math.ceil(frameMinWidth(scene, context) + 2 * s.frameInset));
  // An empty view still draws its frame, specification and warnings.
  const height = Math.max(Math.ceil(result.height ?? 0), Math.ceil(2 * s.frameInset + header + 2 * s.framePad));
  const laidOut: PlacedScene = {
    width,
    height,
    frame: { x: s.frameInset, y: s.frameInset, width: width - 2 * s.frameInset, height: height - 2 * s.frameInset },
    frameHeaderHeight: header,
    nodes,
    edges: placedEdges.sort((a, b) => scene.edges.indexOf(a.edge) - scene.edges.indexOf(b.edge)),
  };
  return { scene: laidOut, needed };
}

function boxOf(shape: { x?: number; y?: number; width?: number; height?: number }): Box {
  return { x: shape.x ?? 0, y: shape.y ?? 0, width: shape.width ?? 0, height: shape.height ?? 0 };
}

function plain(line: TextLine): string {
  return line.map((part) => part.text).join("") || " ";
}
