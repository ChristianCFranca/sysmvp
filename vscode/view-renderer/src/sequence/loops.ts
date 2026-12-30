// The messages from a lifeline to itself. Each is a line that leaves its lifeline to the right, goes
// down and comes back, so it must keep clear of the other messages at its two events.
import type { Tokens } from "../tokens.ts";
import { labelSpan, type MessageLabel, type MessageShape } from "./layout.ts";
import type { SequenceModel } from "./model.ts";
import type { OrderLines } from "./order.ts";

/** From the line of a loop to its label, and from there to the line of a loop around it. */
export const LOOP_GAP = 8;

/** A loop leaves an event aslant, or comes back to it so, when something else is there too. */
export const LOOP_SLANT = { start: { x: 10, y: 12 }, end: { x: 17, y: 22 } } as const;

type Rows = readonly (number | undefined)[];

interface Loop {
  message: number;
  lane: number;
  /** Its highest and its lowest row. */
  top: number;
  bottom: number;
}

function loopsOf(model: SequenceModel, shapes: readonly MessageShape[], rowOf: Rows): Loop[] {
  return model.messages.flatMap(({ ends: [source, target] }, message) => {
    const [from, to] = [rowOf[source], rowOf[target]];
    if (shapes[message] !== "loop" || from === undefined || to === undefined) return [];
    return [{ message, lane: model.events[source].lifeline, top: Math.min(from, to), bottom: Math.max(from, to) }];
  });
}

/**
 * Whether each loop starts and ends aslant. Level with the event, its line would lie on that of
 * another message there, and one arrowhead on the other line.
 */
export function slantLoops(model: SequenceModel, shapes: readonly MessageShape[], lines: OrderLines, labels: readonly MessageLabel[]): void {
  const laneOf = (event: number) => model.events[event].lifeline;
  /** What each event has on its right: level lines, what leaves downwards, what arrives. */
  const level = new Set<number>();
  const leaves = new Set<number>();
  const arrives = new Set<number>();
  const starts = new Set<number>();
  const ends = new Set<number>();
  const aside = ([source, target]: readonly number[]) => {
    if (laneOf(source) < laneOf(target)) leaves.add(source);
    else if (laneOf(target) < laneOf(source)) arrives.add(target);
  };
  model.messages.forEach(({ ends: [source, target] }, index) => {
    if (shapes[index] === "loop") starts.add(source), ends.add(target);
    else if (shapes[index] === "level") level.add(laneOf(source) < laneOf(target) ? source : target);
    else aside([source, target]);
  });
  for (const { ends } of model.successions) aside(ends);
  for (const ends of lines.across) aside(ends);
  model.messages.forEach(({ ends: [source, target] }, index) => {
    if (shapes[index] !== "loop") return;
    labels[index].slant = [
      level.has(source) || arrives.has(source) || ends.has(source),
      level.has(target) || arrives.has(target) || leaves.has(target) || starts.has(target),
    ];
  });
}

/** Two loops of one lifeline at the same heights: the longer one goes round the other and its label. */
export function nestLoops(model: SequenceModel, shapes: readonly MessageShape[], rowOf: Rows, labels: readonly MessageLabel[]): void {
  const loops = loopsOf(model, shapes, rowOf).sort((one, other) => one.bottom - one.top - (other.bottom - other.top));
  loops.forEach((loop, index) => {
    for (const inner of loops.slice(0, index)) {
      if (inner.lane !== loop.lane || inner.bottom <= loop.top || loop.bottom <= inner.top) continue;
      const { room, width } = labels[inner.message];
      labels[loop.message].room[0] = Math.max(labels[loop.message].room[0], room[0] + LOOP_GAP + width + LOOP_GAP);
    }
  });
}

/** How far to the right of a lifeline its loops take the place of a label over or under a row. */
export function loopRoom(model: SequenceModel, shapes: readonly MessageShape[], rowOf: Rows, labels: readonly MessageLabel[], tokens: Tokens): (event: number, isAbove: boolean) => number {
  const loops = loopsOf(model, shapes, rowOf);
  return (event, isAbove) => {
    const row = rowOf[event]!;
    const beside = loops.filter(({ lane, top, bottom }) => lane === model.events[event].lifeline && (isAbove ? top < row && row <= bottom : top <= row && row < bottom));
    return Math.max(0, ...beside.map(({ message }) => labels[message].room[0] + tokens.sequence.loopW));
  };
}

/** What stands at the height of a row beside a loop, up and down from that height. */
export type Beside = (row: number) => { up: number; down: number };

/** For each loop, what keeps its label from the heights of the rows it goes past. */
export function besideLoops(model: SequenceModel, shapes: readonly MessageShape[], rowOf: Rows, lanes: readonly number[], labels: readonly MessageLabel[], tokens: Tokens, heightOf: (label: MessageLabel) => number): (message: number) => Beside {
  const loops = loopsOf(model, shapes, rowOf);
  /** How far the slants of a loop reach down from its highest row, and up from its lowest. */
  const slantsOf = (message: number): number[] => {
    const { slant } = labels[message];
    const slants = [slant[0] ? LOOP_SLANT.start.y : 0, slant[1] ? LOOP_SLANT.end.y : 0];
    const [source, target] = model.messages[message].ends;
    return rowOf[source]! <= rowOf[target]! ? slants : slants.reverse();
  };
  return (index) => (row) => {
    const span = labelSpan(model, lanes, tokens, model.messages[index], labels[index]);
    const crosses = (left: number, right: number) => left < span.right + LOOP_GAP && span.left - LOOP_GAP < right;
    let [up, down] = [0, 0];
    const line = (above = 0, below = 0) => ([up, down] = [Math.max(up, above + 4), Math.max(down, below + 4)]);
    model.messages.forEach((message, other) => {
      if (shapes[other] === "loop" || other === index) return;
      const [source, target] = message.ends;
      const [from, to] = [source, target].map((event) => lanes[model.events[event].lifeline]);
      if (shapes[other] === "level" && rowOf[source] === row && crosses(Math.min(from, to), Math.max(from, to))) line();
      const label = labels[other];
      const { left, right } = labelSpan(model, lanes, tokens, message, label);
      if (label.lines.length === 0 || rowOf[label.place === "below-target" ? target : source] !== row || !crosses(left, right)) return;
      const height = label.lift + heightOf(label) + 5;
      if (label.place === "middle" || label.place === "above-source") up = Math.max(up, height);
      else down = Math.max(down, height);
    });
    for (const { message, lane, top, bottom } of loops) {
      const start = lanes[lane];
      if (message === index || (top !== row && bottom !== row) || !crosses(start, start + labels[message].room[0] + tokens.sequence.loopW)) continue;
      const [first, last] = slantsOf(message);
      if (top === row) line(0, first);
      else line(last, 0);
    }
    const [source, target] = model.messages[index].ends.map((event) => rowOf[event]!);
    const [first, last] = slantsOf(index);
    if (row === Math.min(source, target)) down = Math.max(down, first);
    if (row === Math.max(source, target)) up = Math.max(up, last);
    return { up, down };
  };
}

/** The middle of the label of each loop: where nothing crosses it, near half the height of the loop. */
export function placeLoopLabels(model: SequenceModel, shapes: readonly MessageShape[], rowOf: Rows, rows: readonly number[], labels: readonly MessageLabel[], beside: (message: number) => Beside, heightOf: (label: MessageLabel) => number): void {
  for (const { message, top, bottom } of loopsOf(model, shapes, rowOf)) {
    const at = beside(message);
    const free: [number, number][] = [];
    let from = rows[top] + at(top).down;
    for (let row = top + 1; row <= bottom; row += 1) {
      const { up, down } = at(row);
      if (row < bottom && up === 0 && down === 0) continue;
      free.push([from, rows[row] - up]);
      from = rows[row] + down;
    }
    const height = heightOf(labels[message]);
    const half = (rows[top] + rows[bottom]) / 2;
    const wide = free.filter(([start, end]) => end - start >= height);
    const middleIn = ([start, end]: [number, number]) => (end - start < height ? (start + end) / 2 : Math.min(end - height / 2, Math.max(start + height / 2, half)));
    const choices = (wide.length > 0 ? wide : free.sort((one, other) => other[1] - other[0] - (one[1] - one[0])).slice(0, 1)).map(middleIn);
    labels[message].middle = choices.reduce((best, middle) => (Math.abs(middle - half) < Math.abs(best - half) ? middle : best));
  }
}
