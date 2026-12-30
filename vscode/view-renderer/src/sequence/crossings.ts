// Where two solid lines cross without meeting, one goes over the other: a reader follows the solid
// lines from event to event, and must not turn into a line that only passes.
import type { Point } from "../geometry.ts";

export interface SolidLine {
  /** The strokes of the line, each as points close to one another. */
  strokes: readonly (readonly Point[])[];
  /** Where it starts and ends. Lines that touch here do meet. */
  ends: readonly Point[];
}

export interface Crossing {
  over: number;
  under: number;
  /** The part of the line that goes over, on both sides of the crossing. */
  part: Point[];
}

/** How far the line that goes over is drawn again, on each side. */
const REACH = 6;
/** Closer than this to an end of both lines, they meet. */
const MEETS = 3;

export function crossings(lines: readonly SolidLine[]): Crossing[] {
  const strokes = lines.flatMap(({ strokes }, line) => strokes.map((points) => ({ line, points, box: boxOf(points) })));
  const found: (Crossing & { at: Point })[] = [];
  strokes.forEach((one, index) => {
    for (const other of strokes.slice(index + 1)) {
      if (one.line === other.line || !overlap(one.box, other.box)) continue;
      for (let i = 1; i < one.points.length; i += 1) {
        for (let j = 1; j < other.points.length; j += 1) {
          const first = [one.points[i - 1], one.points[i]] as const;
          const second = [other.points[j - 1], other.points[j]] as const;
          const at = meeting(first, second);
          if (!at || [one, other].every(({ line }) => lines[line].ends.some((end) => between(end, at) < MEETS))) continue;
          if (!goesPast(one.points, i, at, second) || !goesPast(other.points, j, at, first)) continue;
          // The one that turns goes over the one that runs down.
          const [over, step, under] = slope(first) <= slope(second) ? [one, i, other] : [other, j, one];
          if (found.some((known) => known.over === over.line && known.under === under.line && between(known.at, at) < 1)) continue;
          found.push({ over: over.line, under: under.line, at, part: around(over.points, step, at, REACH) });
        }
      }
    }
  });
  return found.map(({ over, under, part }) => ({ over, under, part }));
}

const between = (one: Point, other: Point) => Math.hypot(one.x - other.x, one.y - other.y);
const slope = ([from, to]: readonly [Point, Point]) => Math.abs(to.y - from.y) / (Math.abs(to.x - from.x) + 1e-9);

function boxOf(points: readonly Point[]) {
  const [xs, ys] = [points.map(({ x }) => x), points.map(({ y }) => y)];
  return { left: Math.min(...xs), right: Math.max(...xs), top: Math.min(...ys), bottom: Math.max(...ys) };
}

type Box = ReturnType<typeof boxOf>;
const overlap = (one: Box, other: Box) => one.left <= other.right && other.left <= one.right && one.top <= other.bottom && other.top <= one.bottom;

/** Where two segments cross. A point on the other line counts for one of its two sides. */
function meeting([a, b]: readonly [Point, Point], [c, d]: readonly [Point, Point]): Point | undefined {
  const [first, second] = [sideOf([c, d], a), sideOf([c, d], b)];
  if (first >= 0 === second >= 0 || sideOf([a, b], c) >= 0 === sideOf([a, b], d) >= 0) return undefined;
  const along = first / (first - second);
  return { x: a.x + along * (b.x - a.x), y: a.y + along * (b.y - a.y) };
}

const sideOf = ([from, to]: readonly [Point, Point], point: Point) =>
  ((to.x - from.x) * (point.y - from.y) - (to.y - from.y) * (point.x - from.x)) / (between(from, to) || 1);

/** Whether a stroke goes on to the other side of a segment, and does not turn or stop there. */
function goesPast(points: readonly Point[], step: number, at: Point, segment: readonly [Point, Point]): boolean {
  const near = around(points, step, at, 2);
  const [before, after] = [sideOf(segment, near[0]), sideOf(segment, near[near.length - 1])];
  return Math.min(Math.abs(before), Math.abs(after)) > 0.1 && before > 0 !== after > 0;
}

/** The points of a stroke at most this far from a place on its segment before the point `step`. */
function around(points: readonly Point[], step: number, at: Point, reach: number): Point[] {
  const walk = (ahead: readonly Point[]) => {
    const passed: Point[] = [];
    let [last, left] = [at, reach];
    for (const next of ahead) {
      const length = between(last, next);
      if (length >= left) return [...passed, { x: last.x + ((next.x - last.x) * left) / length, y: last.y + ((next.y - last.y) * left) / length }];
      passed.push(next);
      [last, left] = [next, left - length];
    }
    return passed;
  };
  return [...walk(points.slice(0, step).reverse()).reverse(), at, ...walk(points.slice(step))];
}
