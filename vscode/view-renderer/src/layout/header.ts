// Keeps a box's name clear of the lines that run through its header. A line from a port on the
// side a view reads from to something inside the box has to cross the header (the notation puts
// the name compartment above the box's contents, 8.2.3.11 `part-def`), but it need not cross the
// name: the name moves to the nearest place in the header that no line crosses.
import type { Box, PlacedEdge, PlacedNode } from "../geometry.ts";
import type { MeasureContext, ShapeMetrics } from "../registry.ts";

interface Interval {
  from: number;
  to: number;
}

/** The parts of `band` that lines and their labels cover, as x intervals. */
function covered(band: Box, edges: readonly PlacedEdge[]): Interval[] {
  const right = band.x + band.width;
  const bottom = band.y + band.height;
  const cover: Interval[] = [];
  const add = (from: number, top: number, to: number, end: number) => {
    if (to >= band.x && from <= right && end >= band.y && top <= bottom) cover.push({ from: Math.max(from, band.x), to: Math.min(to, right) });
  };
  for (const { points, labels } of edges) {
    points.slice(1).forEach((point, index) => {
      const before = points[index];
      add(Math.min(point.x, before.x), Math.min(point.y, before.y), Math.max(point.x, before.x), Math.max(point.y, before.y));
    });
    for (const { box } of labels) add(box.x, box.y, box.x + box.width, box.y + box.height);
  }
  return cover;
}

/**
 * Where the header of `node` is centred: `undefined` for the middle of the box, `"crowded"` when
 * no place in the header is wide enough between the lines.
 */
export function headerCentre(node: PlacedNode, header: ShapeMetrics["header"], edges: readonly PlacedEdge[], context: MeasureContext): number | "crowded" | undefined {
  if (!header || node.children.length === 0) return undefined;
  const { box } = node;
  const cover = covered({ x: box.x, y: box.y + header.top, width: box.width, height: header.height }, edges);
  if (cover.length === 0) return undefined;
  const pad = context.tokens.space.nodePadX;
  const half = header.width / 2 + context.tokens.space.headerLineGap;
  const middle = box.x + box.width / 2;
  const isClear = (centre: number) => cover.every(({ from, to }) => centre + half <= from || centre - half >= to);
  if (isClear(middle)) return undefined;
  const isInside = (centre: number) => centre - header.width / 2 >= box.x + pad && centre + header.width / 2 <= box.x + box.width - pad;
  const places = cover
    .flatMap(({ from, to }) => [from - half, to + half])
    .filter((centre) => isInside(centre) && isClear(centre))
    .sort((a, b) => Math.abs(a - middle) - Math.abs(b - middle) || a - b);
  return places[0] ?? "crowded";
}

/**
 * Whether a line runs over the name tab of `node`. The tab keeps its corner (8.2.3.5
 * `package-with-name-in-tab`), so it is what the box holds that has to move.
 */
export function isTabCrossed(node: PlacedNode, tab: NonNullable<ShapeMetrics["tab"]>, edges: readonly PlacedEdge[]): boolean {
  return covered({ x: node.box.x, y: node.box.y, ...tab }, edges).length > 0;
}

/** The width that gives the header of a crowded box a place of its own beside its lines. */
export function widthWithRoom(node: PlacedNode, header: NonNullable<ShapeMetrics["header"]>, context: MeasureContext): number {
  const s = context.tokens.space;
  return Math.ceil(node.box.width + header.width + 2 * s.headerLineGap + s.nodePadX);
}
