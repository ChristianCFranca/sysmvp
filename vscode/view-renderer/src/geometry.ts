// Laid-out scene: the scene with every box, port and route placed in absolute coordinates.
import type { SceneEdge, SceneEdgeLabel, SceneNode, ScenePort, Side } from "./scene.ts";

export interface Point {
  x: number;
  y: number;
}

export interface Box {
  x: number;
  y: number;
  width: number;
  height: number;
}

export interface PlacedPort {
  port: ScenePort;
  box: Box;
  /** The side of its owner the port sits on, as laid out. */
  side: Side;
  labelBox?: Box;
}

export interface PlacedNode {
  node: SceneNode;
  box: Box;
  /** Height of the header and compartments; children are placed below it. */
  contentHeight: number;
  /** Where the header is centred when a line crosses it in the middle of the node. */
  headerCentre?: number;
  children: PlacedNode[];
  ports: PlacedPort[];
  /** Where the lines written beside the shape go. */
  labelBox?: Box;
}

export interface PlacedLabel {
  label: SceneEdgeLabel;
  box: Box;
}

export interface PlacedEdge {
  edge: SceneEdge;
  /** The orthogonal route, source end first. Empty when the layout produced none. */
  points: Point[];
  labels: PlacedLabel[];
}

export interface PlacedScene {
  width: number;
  height: number;
  /** The «view» frame rectangle. */
  frame: Box;
  /** Height of the frame's tab and specification block. */
  frameHeaderHeight: number;
  nodes: PlacedNode[];
  edges: PlacedEdge[];
}

/** The side of `owner` that `port` sits on: the nearest one, or `preferred` (the side the port
 * was laid out on) when that one is as near, as for a port in a corner. */
export function sideOf(port: Box, owner: Box, preferred?: Side): Side {
  const cx = port.x + port.width / 2;
  const cy = port.y + port.height / 2;
  const distances: [Side, number][] = [
    ["west", Math.abs(cx - owner.x)],
    ["east", Math.abs(cx - (owner.x + owner.width))],
    ["north", Math.abs(cy - owner.y)],
    ["south", Math.abs(cy - (owner.y + owner.height))],
  ];
  distances.sort((a, b) => a[1] - b[1]);
  const wanted = distances.find(([side]) => side === preferred);
  return wanted && wanted[1] - distances[0][1] < 1 ? wanted[0] : distances[0][0];
}
