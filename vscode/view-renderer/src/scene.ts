// The scene: what a view draws, before layout. A view-kind module builds it from the canonical
// diagram product; the layout engine sizes and places it; painters draw it. The scene holds
// presentation only (shapes, text runs, ports, edges) and references back into the product by
// index for navigation. It is never a second source of model facts.
import type { TextRole } from "./tokens.ts";
import type { ViewKind } from "./input.ts";

export interface TextRun {
  text: string;
  role: TextRole;
}

/** One line of text, drawn as consecutive runs. */
export type TextLine = TextRun[];

export interface SceneCompartment {
  /** The compartment's name (`parts`, `attributes`...), drawn small above its lines. */
  title?: string;
  lines: TextLine[];
}

/** Which product element a scene item draws, for navigation and hit-testing. */
export interface SceneRef {
  node?: number;
  edge?: number;
  /** The place in the links of the view specification's tree, for a line that no product edge is:
   * the link says where it is declared. */
  link?: number;
  /** The place in the product's sources, for a line that no node is the declaration of. */
  declared?: number;
}

import type { Orientation } from "./orientation.ts";

export type Side = "north" | "south" | "east" | "west";

export interface ScenePort {
  id: string;
  /** A registered port painter id. */
  shape: string;
  side?: Side;
  direction?: "in" | "out" | "inout";
  conjugated?: boolean;
  label?: TextLine;
  ref?: SceneRef;
  /**
   * Where the port's centre sits on its node, as fractions of the node's width and height
   * (`{ x: 0, y: 0.5 }`: the middle of the west side). Ports with a ratio are placed there and
   * the node is laid out with `elk.portConstraints` FIXED_RATIO, so they keep their place when
   * the node grows. Either every port of a node has a ratio or none does. Only a node without
   * children can place ports this way (an elkjs limit); a node with children ignores ratios.
   */
  ratio?: { x: number; y: number };
  /** How many parallel lines end on this port, when several do: it is drawn long enough along
   * its side for each to have its own end. */
  lanes?: number;
}

export interface SceneNode {
  id: string;
  /** A registered shape painter id (`usage`, `definition`, `package`...). */
  shape: string;
  /** Usually a keyword line («part def») and a name line (`name : Type`). */
  header: TextLine[];
  compartments: SceneCompartment[];
  /** Nodes drawn inside this one. */
  children: SceneNode[];
  ports: ScenePort[];
  /** Lines written beside the shape, outside its box: the label of a shape too small for one. */
  label?: TextLine[];
  ref?: SceneRef;
  /** The id of the node this one is drawn beside, across the reading direction, with every line of
   * its own going there: a box that is neither before nor after the other. Both are at the top of
   * the scene and hold no others. */
  beside?: string;
  /** Extra ELK options for this node (for example a fixed port order). */
  layoutOptions?: Record<string, string>;
  /** At least this tall or wide, beyond what its shape measures (rows of ports, for instance). */
  minHeight?: number;
  minWidth?: number;
  /** Laid out across the diagonal of its kind's own direction (see orientation.ts): a shape
   * with a direction of its own, as a fork bar standing across the flow, turns with it. */
  turned?: boolean;
}

export interface SceneEdgeLabel {
  line: TextLine;
  /** Further lines stacked under `line` in the same label (a keyword line above a declaration). */
  below?: TextLine[];
  placement?: "center" | "head" | "tail";
  /** The label's box sits on the line instead of beside it. */
  inline?: boolean;
}

export interface SceneEdge {
  id: string;
  /** A node or port id of this scene. */
  source: string;
  target: string;
  /** A registered edge painter id (`connection`, `flow`, `succession`...). */
  style: string;
  labels: SceneEdgeLabel[];
  ref?: SceneRef;
  /** The target goes before the source in the reading direction. A line otherwise reads from its
   * source on. */
  against?: boolean;
  /** The scene is turned to the other reading direction (see orientation.ts). */
  turned?: boolean;
}

/** The «view» frame: its tab and the specification lines under it. */
export interface SceneFrame {
  title: TextLine;
  /** `expose`, `filter`, `render` lines and the selection summary. */
  specification: TextLine[];
  /** Why the drawing may be partial. Empty when the product and the exposure are complete. */
  warnings: TextLine[];
}

/** What a view-kind module contributes: the content inside the frame. */
export interface SceneContent {
  nodes: SceneNode[];
  edges: SceneEdge[];
  /** ELK options for the root graph, merged over the core defaults. */
  layoutOptions: Record<string, string>;
  /** Content the module could not draw, said in words. Drawn as frame warnings. */
  notices: string[];
}

export interface Scene extends SceneContent {
  kind: ViewKind;
  frame: SceneFrame;
  /** The direction the view reads in: its kind's own, or the one the reader asked for. */
  orientation: Orientation;
}

export function run(text: string, role: TextRole): TextRun {
  return { text, role };
}

/** The boxes around each node, and around each port, by its id: the outermost first. */
export function boxesAround(nodes: readonly SceneNode[], outer: readonly string[] = [], around = new Map<string, readonly string[]>()): Map<string, readonly string[]> {
  for (const node of nodes) {
    for (const id of [node.id, ...node.ports.map((port) => port.id)]) around.set(id, outer);
    boxesAround(node.children, [...outer, node.id], around);
  }
  return around;
}

/** Every node of the scene, depth first in declaration order. */
export function* walkNodes(nodes: readonly SceneNode[]): Generator<SceneNode> {
  for (const node of nodes) {
    yield node;
    yield* walkNodes(node.children);
  }
}
