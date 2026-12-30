// SVG writing helpers shared by every painter.
import type { Point } from "../geometry.ts";
import type { MeasureContext, PaintContext } from "../registry.ts";
import type { TextLine } from "../scene.ts";
import type { Palette } from "../tokens.ts";

export function esc(value: string | number): string {
  return String(value).replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");
}

/** A number written with at most two decimals, so output does not depend on float noise. */
export function n(value: number): string {
  return String(Math.round(value * 100) / 100);
}

/** Attributes from a record, skipping absent values. */
export function attrs(values: Record<string, string | number | undefined>): string {
  return Object.entries(values)
    .filter(([, value]) => value !== undefined && value !== "")
    .map(([key, value]) => `${key}="${typeof value === "number" ? n(value) : esc(value as string)}"`)
    .join(" ");
}

/**
 * One line of runs as a `<text>` element. `x` is the start, or the centre when `anchor` is
 * `middle` (the line is then shifted by half its measured width, so runs keep their spacing).
 * `baseline` is the y of the text baseline. Colours come from `palette` by role.
 */
export function textLine(
  line: TextLine,
  x: number,
  baseline: number,
  context: PaintContext,
  palette: Palette,
  anchor: "start" | "middle" = "start",
): string {
  if (line.length === 0) return "";
  const { tokens, measure } = context;
  const start = anchor === "middle" ? x - measure.lineWidth(line) / 2 : x;
  const spans = line
    .map((part) => {
      const style = tokens.text[part.role];
      const family = style.family === "mono" ? tokens.font.mono : tokens.font.sans;
      const fill = palette[part.role] ?? palette.text ?? palette.name ?? "currentColor";
      return `<tspan ${attrs({
        "font-family": `${family}, ${style.family === "mono" ? "monospace" : "sans-serif"}`,
        "font-size": style.size,
        "font-weight": style.weight,
        fill,
      })}>${esc(part.text)}</tspan>`;
    })
    .join("");
  return `<text x="${n(start)}" y="${n(baseline)}" xml:space="preserve">${spans}</text>`;
}

/** Baseline of a line drawn from `top` with the line's own line height. */
export function baselineOf(line: TextLine, top: number, context: PaintContext): number {
  const height = context.measure.lineHeightOf(line);
  const size = line.reduce((max, part) => Math.max(max, context.tokens.text[part.role].size), 0);
  return top + (height - size) / 2 + size * 0.8;
}

/** An orthogonal polyline with rounded corners. */
export function roundedPath(points: readonly Point[], radius: number): string {
  if (points.length < 2) return "";
  let d = `M${n(points[0].x)},${n(points[0].y)}`;
  for (let i = 1; i < points.length - 1; i += 1) {
    const [p0, p1, p2] = [points[i - 1], points[i], points[i + 1]];
    const d1 = Math.hypot(p1.x - p0.x, p1.y - p0.y);
    const d2 = Math.hypot(p2.x - p1.x, p2.y - p1.y);
    if (d1 === 0 || d2 === 0) continue;
    const r = Math.min(radius, d1 / 2, d2 / 2);
    const a = { x: p1.x - ((p1.x - p0.x) / d1) * r, y: p1.y - ((p1.y - p0.y) / d1) * r };
    const b = { x: p1.x + ((p2.x - p1.x) / d2) * r, y: p1.y + ((p2.y - p1.y) / d2) * r };
    d += ` L${n(a.x)},${n(a.y)} Q${n(p1.x)},${n(p1.y)} ${n(b.x)},${n(b.y)}`;
  }
  const last = points[points.length - 1];
  return `${d} L${n(last.x)},${n(last.y)}`;
}

/** Unit direction of the segment ending at the route's last point (or starting at its first). */
export function endDirection(points: readonly Point[], atEnd: boolean): Point {
  const [a, b] = atEnd ? [points[points.length - 2], points[points.length - 1]] : [points[1], points[0]];
  const length = Math.hypot(b.x - a.x, b.y - a.y) || 1;
  return { x: (b.x - a.x) / length, y: (b.y - a.y) / length };
}

export type ArrowKind = "open" | "filled" | "hollow";

/**
 * How far a glyph's tip stays back from the end of its route. A route ends on the middle of the
 * border it meets, and the stroke around the tip reaches half its width further: without this the
 * glyph would be painted across the border and into the box. With it, the two strokes touch.
 */
export function tipClearance(context: MeasureContext): number {
  return (context.tokens.stroke.edge + context.tokens.stroke.usage) / 2;
}

/**
 * An arrowhead at one end of a route, pointing out of the route, `clearance` before its end.
 * Returns the path and how far the route should be shortened so that the line stops at the tip of
 * an open head and does not run through a closed one.
 */
export function arrowHead(points: readonly Point[], atEnd: boolean, kind: ArrowKind, context: PaintContext, stroke: string, fill: string, clearance = tipClearance(context)): { svg: string; inset: number } {
  if (points.length < 2) return { svg: "", inset: 0 };
  const end = atEnd ? points[points.length - 1] : points[0];
  const dir = endDirection(points, atEnd);
  const tip = { x: end.x - dir.x * clearance, y: end.y - dir.y * clearance };
  const size = context.tokens.arrow[kind];
  const base = { x: tip.x - dir.x * size.length, y: tip.y - dir.y * size.length };
  const normal = { x: -dir.y * (size.width / 2), y: dir.x * (size.width / 2) };
  const left = { x: base.x + normal.x, y: base.y + normal.y };
  const right = { x: base.x - normal.x, y: base.y - normal.y };
  const width = context.tokens.stroke.edge;
  if (kind === "open") {
    return {
      svg: `<path d="M${n(left.x)},${n(left.y)} L${n(tip.x)},${n(tip.y)} L${n(right.x)},${n(right.y)}" ${attrs({ fill: "none", stroke, "stroke-width": width, "stroke-linejoin": "round", "stroke-linecap": "round" })}/>`,
      inset: clearance,
    };
  }
  return {
    svg: `<path d="M${n(tip.x)},${n(tip.y)} L${n(left.x)},${n(left.y)} L${n(right.x)},${n(right.y)} Z" ${attrs({ fill: kind === "filled" ? stroke : fill, stroke, "stroke-width": width, "stroke-linejoin": "round" })}/>`,
    inset: clearance + size.length,
  };
}

/** The straight line an arrowhead takes up at the end of its route. */
export function headStretch(kind: ArrowKind, context: MeasureContext): number {
  return tipClearance(context) + context.tokens.arrow[kind].length;
}

/** The route with one end pulled back by `inset`, so the glyph drawn there is not crossed. */
export function shorten(points: readonly Point[], atEnd: boolean, inset: number): Point[] {
  if (inset <= 0 || points.length < 2) return [...points];
  const copy = points.map((point) => ({ ...point }));
  const dir = endDirection(copy, atEnd);
  const index = atEnd ? copy.length - 1 : 0;
  copy[index] = { x: copy[index].x - dir.x * inset, y: copy[index].y - dir.y * inset };
  return copy;
}

/** The route moved sideways by `distance`, to its left as it runs (up, for one that runs right):
 * a line parallel to it, with its corners moved so every stretch keeps its distance. */
export function parallelRoute(points: readonly Point[], distance: number): Point[] {
  const directions = points.slice(1).map((point, i) => {
    const length = Math.hypot(point.x - points[i].x, point.y - points[i].y) || 1;
    return { x: (point.x - points[i].x) / length, y: (point.y - points[i].y) / length };
  });
  return points.map((point, i) => {
    const before = directions[Math.max(0, i - 1)];
    const after = directions[Math.min(directions.length - 1, i)];
    // The corner lies `distance` from both of its stretches.
    const facing = 1 + before.x * after.x + before.y * after.y;
    const scale = facing < 1e-6 ? distance / 2 : distance / facing;
    return { x: point.x + (before.y + after.y) * scale, y: point.y - (before.x + after.x) * scale };
  });
}

/** How far the middle of a glyph `length` long stays from a corner of its route: clear of the
 * rounded corner by `space.arrowBendGap`. */
export function cornerClearance(length: number, context: MeasureContext): number {
  return length / 2 + context.tokens.radius.edgeCorner + context.tokens.space.arrowBendGap;
}

/**
 * Where an arrow `length` long sits on the line of a route, and the way it points there: the
 * middle of the route, moved clear of its bends and ends. It lies on a stretch that runs the way
 * the route leaves its box, which is the way the view reads, so an arrow never points across the
 * view on a jog between two such stretches: with its middle on a jog, a route has its arrow on the
 * next stretch towards the target. Without a stretch long enough, it is the middle of the longest.
 */
export function arrowOnRoute(points: readonly Point[], length: number, context: MeasureContext): { point: Point; direction: Point } {
  const stretches: { from: Point; direction: Point; start: number; length: number; lo: number; hi: number }[] = [];
  let total = 0;
  const atEnd = length / 2 + context.tokens.space.arrowBendGap;
  const atCorner = cornerClearance(length, context);
  for (let i = 0; i + 1 < points.length; i += 1) {
    const [a, b] = [points[i], points[i + 1]];
    const size = Math.hypot(b.x - a.x, b.y - a.y);
    if (size === 0) continue;
    const lo = i === 0 ? atEnd : atCorner;
    const hi = size - (i + 2 === points.length ? atEnd : atCorner);
    stretches.push({ from: a, direction: { x: (b.x - a.x) / size, y: (b.y - a.y) / size }, start: total, length: size, lo, hi });
    total += size;
  }
  if (stretches.length === 0) return { point: points[0], direction: { x: 1, y: 0 } };
  const at = (stretch: (typeof stretches)[number], offset: number) => ({
    point: { x: stretch.from.x + stretch.direction.x * offset, y: stretch.from.y + stretch.direction.y * offset },
    direction: stretch.direction,
  });
  const first = stretches[0].direction;
  const reads = ({ direction }: { direction: Point }) => Math.abs(direction.x * first.x + direction.y * first.y) > 0.5;
  const clear = stretches.filter(({ lo, hi }) => lo <= hi);
  const wanted = clear.some(reads) ? clear.filter(reads) : clear;
  if (wanted.length === 0) {
    const longest = stretches.reduce((best, each) => (each.length > best.length ? each : best));
    return at(longest, longest.length / 2);
  }
  const best = wanted.find((stretch) => stretch.start + stretch.length >= total / 2) ?? wanted[wanted.length - 1];
  return at(best, Math.min(best.hi, Math.max(best.lo, total / 2 - best.start)));
}
