// The boxes drawn beside another one: elements related to it that come neither before nor after it.
// ELK layers every box that a line joins to another, so it would place them above or below; these
// are stacked at the side of their host instead, and ELK only keeps the room for them.
//
// Places are worked out as `away` from the host and `along` its side, so that a scene that reads
// left to right has them below the host instead of on its right.
import type { Box, PlacedEdge, PlacedNode, Point } from "../geometry.ts";
import type { MeasureContext } from "../registry.ts";
import type { SceneEdge, SceneEdgeLabel, SceneNode } from "../scene.ts";

interface Size {
  width: number;
  height: number;
}

export interface Beside {
  /** Below the host instead of on its right. */
  turned: boolean;
  nodes: { node: SceneNode; width: number; height: number; edges: { edge: SceneEdge; label?: SceneEdgeLabel; size: Size }[] }[];
}

interface Extent {
  away: number;
  along: number;
}

const extentOf = (size: Size, turned: boolean): Extent => (turned ? { away: size.height, along: size.width } : { away: size.width, along: size.height });

const linesOf = (beside: Beside) => beside.nodes.flatMap(({ edges }) => edges);

/** From the host: a lane for each line to turn in, then the labels, then the glyphs at the boxes. */
function gaps(beside: Beside, context: MeasureContext): { lanes: number; labels: number; boxes: number } {
  const s = context.tokens.space;
  const lanes = s.edgeNodeGap + linesOf(beside).length * s.edgeEdgeGap;
  const label = Math.max(0, ...linesOf(beside).map(({ size }) => extentOf(size, beside.turned).away));
  return { lanes, labels: lanes + label / 2, boxes: lanes + label + s.edgeNodeGap + s.arrowBendGap };
}

/** How far the column goes along the host's side: the taller of the boxes and their labels. */
function rows(beside: Beside, context: MeasureContext): number[] {
  return beside.nodes.map((entry) => {
    const labels = entry.edges.reduce((sum, { size }) => sum + extentOf(size, beside.turned).along + context.tokens.space.edgeEdgeGap, 0);
    return Math.max(extentOf(entry, beside.turned).along, labels);
  });
}

/** The room the boxes take, with their lines and labels. */
export function besideExtent(beside: Beside, context: MeasureContext): Extent {
  const along = rows(beside, context);
  return {
    away: Math.ceil(gaps(beside, context).boxes + Math.max(...beside.nodes.map((entry) => extentOf(entry, beside.turned).away))),
    along: Math.ceil(along.reduce((sum, row) => sum + row, 0) + (along.length - 1) * context.tokens.space.nodeNodeGap),
  };
}

/** The boxes and their lines, in the `room` that was kept beside `host`. */
export function placeBeside(beside: Beside, host: Box, room: Box, context: MeasureContext): { nodes: PlacedNode[]; edges: PlacedEdge[] } {
  const { turned } = beside;
  const s = context.tokens.space;
  const point = (away: number, along: number): Point => (turned ? { x: along, y: away } : { x: away, y: along });
  const border = turned ? host.y + host.height : host.x + host.width;
  const side = turned ? { start: host.x, length: host.width } : { start: host.y, length: host.height };
  const gap = gaps(beside, context);
  const boxes = border + gap.boxes + ((turned ? room.y : room.x) - border);
  const lines = linesOf(beside);

  const nodes: PlacedNode[] = [];
  const ends: number[] = [];
  let row = turned ? room.x : room.y;
  rows(beside, context).forEach((height, index) => {
    const entry = beside.nodes[index];
    const { along } = extentOf(entry, turned);
    const box = { ...point(boxes, row + (height - along) / 2), width: entry.width, height: entry.height };
    nodes.push({ node: entry.node, box, contentHeight: entry.height, children: [], ports: [] });
    entry.edges.forEach((_, line) => ends.push(row + (height * (line + 1)) / (entry.edges.length + 1)));
    row += height + s.nodeNodeGap;
  });

  // One line goes straight across. Several leave the host spread over its side, and each turns in a
  // lane of its own: those that go up turn in the order they leave, those that go down in the
  // opposite one, so that none crosses another.
  const starts = lines.map((_, index) => {
    const spread = side.start + (side.length * (index + 1)) / (lines.length + 1);
    return ends[index] === spread || lines.length === 1 ? Math.min(Math.max(ends[index], side.start), side.start + side.length) : spread;
  });
  const up = lines.filter((_, index) => ends[index] < starts[index]).length;
  const edges = lines.map(({ edge, label, size }, index): PlacedEdge => {
    const lane = border + s.edgeNodeGap + (index < up ? index : lines.length - 1 - index) * s.edgeEdgeGap;
    const points = starts[index] === ends[index]
      ? [point(border, ends[index]), point(boxes, ends[index])]
      : [point(border, starts[index]), point(lane, starts[index]), point(lane, ends[index]), point(boxes, ends[index])];
    const centre = point(border + gap.labels, ends[index]);
    return {
      edge,
      points: edge.source === edge.target || nodes.some(({ node }) => node.id === edge.target) ? points : points.reverse(),
      labels: label ? [{ label, box: { x: centre.x - size.width / 2, y: centre.y - size.height / 2, ...size } }] : [],
    };
  });
  return { nodes, edges };
}
