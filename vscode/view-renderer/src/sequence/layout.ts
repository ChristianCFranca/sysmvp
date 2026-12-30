// Where everything of a Sequence View stands. Time runs down the page (9.2.20.2.7), so a row's
// height follows from the product's order, and a column is as wide as the names and labels beside
// it need. There is no graph to lay out, so this view does not go through ELK.
import type { SequenceFocus } from "./focus.ts";
import type { SequenceMessageLine, SequenceModel, SequencePhaseBand } from "./model.ts";
import { bypassRoom, orderLines, type OrderLines } from "./order.ts";
import { besideLoops, LOOP_GAP, loopRoom, nestLoops, placeLoopLabels, slantLoops, type Beside } from "./loops.ts";
import type { TextMeasurer } from "../text.ts";
import type { TextLine } from "../scene.ts";
import { run } from "../scene.ts";
import type { Tokens } from "../tokens.ts";

/** What the reader chooses to see. */
export interface SequenceOptions extends SequenceFocus {
  /** Which events are named: those whose name tells something, or all of them. */
  names: "telling" | "all";
  /** The `key` of the event that the others are marked against: before it, after it or free. All
   * the events are then named. A key the view does not have changes nothing. */
  event: string | null;
  /** The same for the `key` of a message, when there is no such event. */
  message: string | null;
}

export const DEFAULT_SEQUENCE_OPTIONS: SequenceOptions = { names: "telling", closed: [], isolated: null, event: null, message: null };

/** `level`: both ends at one height. `loop`: from a lifeline to itself. */
export type MessageShape = "level" | "slanted" | "loop";

/**
 * Where the label of a message stands against its line: over the middle of a line between
 * neighbours, over its start when it runs past other lifelines, and under it when another message
 * has the place above.
 */
type LabelPlace = "middle" | "under-middle" | "above-source" | "below-source" | "below-target" | "beside-loop";

export interface MessageLabel {
  /** One line, or the name over the item. */
  lines: TextLine[];
  width: number;
  place: LabelPlace;
  /** How far it moves away from the line for the labels already there. */
  lift: number;
  /** What the bypasses and the loops take of the line, from its source and from its target. */
  room: [number, number];
  /** Whether a loop leaves its first event aslant, and comes back so to its second. */
  slant: [boolean, boolean];
  /** The height of the middle of the label of a loop. */
  middle: number;
}

/** The name beside the dot of an event. */
export interface EventLabel {
  event: number;
  line: TextLine;
  width: number;
  /** -1 on the left of the lifeline, 1 on the right. */
  side: -1 | 1;
  /** How far under the height of the event the name stands, out of the way of a line. */
  drop: number;
  /** How far from its usual place it stands, on the other side of the bypasses. */
  away: number;
}

/** The box of a part and the ports on its lower side (8.2.3.9 `sq-head-node`). */
export interface LifelineHead {
  lifeline: number;
  ports: number[];
  /** How far the box reaches from its first and from its last lifeline. */
  left: number;
  right: number;
}

export interface PhaseBar {
  phase: number;
  depth: number;
  left: number;
  right: number;
  top: number;
  bottom: number;
  /** Whether its title repeats the names of the lifelines. */
  namesLifelines: boolean;
}

export interface SequenceLayout {
  width: number;
  height: number;
  headHeight: number;
  /** Where the heads, with the names of their ports, make room for the first row. */
  top: number;
  /** The margin on the left, where an arrow goes past a phase. */
  margin: number;
  /** The horizontal place of each lifeline. */
  lanes: number[];
  /** The height of each row. */
  rows: number[];
  rowOf: (number | undefined)[];
  shapes: MessageShape[];
  lines: OrderLines;
  labels: MessageLabel[];
  names: Map<number, EventLabel>;
  heads: LifelineHead[];
  bars: PhaseBar[];
  contradicted: Set<number>;
  /** The event of `SequenceOptions.event`, when it is drawn. */
  chosen: number | undefined;
  chosenMessage: number | undefined;
  /** The events with a ring: the chosen one, or the two of the chosen message. */
  ringed: ReadonlySet<number>;
}

/** Room for the head of an arrow between its line in the margin and the phase. */
export const PHASE_ARROW_REACH = 5;

const LINE_H = 13;
const LABEL_ROOM = 15;

const heightOf = (label: MessageLabel) => LABEL_ROOM + (label.lines.length - 1) * LINE_H;
const isAbove = (label: MessageLabel) => label.place === "middle" || label.place === "above-source";

/** The two parts of a port's name, as an interconnection view writes them. */
export function portLine(model: SequenceModel, lifeline: number): TextLine {
  const { name, type } = model.lifelines[lifeline];
  return type ? [run(name, "port"), run(` ${type}`, "portType")] : [run(name, "port")];
}

/** The title of a phase. That of a closed one says what it holds. */
export function phaseTitle({ name, closed }: SequencePhaseBand): TextLine {
  const count = (many: number, what: string) => `${many} ${what}${many === 1 ? "" : "s"}`;
  const held = closed && `${count(closed.messages, "message")}, ${count(closed.lifelines, "lifeline")}`;
  return [run("«timeslice» ", "keyword"), run(name, "phase"), ...(held ? [run(held, "event")] : [])];
}

/** `repeatNames` is for a page, where the heads do not follow the reader down. */
export function layoutSequence(model: SequenceModel, measure: TextMeasurer, tokens: Tokens, options: Pick<SequenceOptions, "names" | "event" | "message"> = DEFAULT_SEQUENCE_OPTIONS, repeatNames = false): SequenceLayout {
  const s = tokens.sequence;
  const laneOf = (event: number) => model.events[event].lifeline;
  const rowOf: (number | undefined)[] = model.events.map(() => undefined);
  model.rows.forEach((row, index) => row.events.forEach((event) => (rowOf[event] = index)));
  const shapes = model.messages.map(({ ends: [source, target] }): MessageShape =>
    laneOf(source) === laneOf(target) ? "loop" : rowOf[source] === rowOf[target] ? "level" : "slanted");
  const contradicted = new Set(model.contradictions.flatMap((conflict) => conflict.events));
  const found = options.event === null ? -1 : model.events.findIndex(({ key }, event) => key === options.event && rowOf[event] !== undefined);
  const chosen = found < 0 ? undefined : found;
  const follows = model.messages.findIndex(({ key, ends }) => key === options.message && ends.every((event) => rowOf[event] !== undefined));
  const chosenMessage = chosen !== undefined || follows < 0 ? undefined : follows;
  const ringed = new Set(chosen !== undefined ? [chosen] : chosenMessage !== undefined ? model.messages[chosenMessage].ends : []);
  const lines = orderLines(model, rowOf);
  const labels = messageLabels(model, shapes, rowOf, measure);
  const names = eventLabels(model, shapes, rowOf, contradicted, measure, ringed.size === 0 ? options.names : "all");
  for (const name of names.values()) {
    name.away = bypassRoom(lines, rowOf, laneOf(name.event), name.side, name.event) + (ringed.has(name.event) ? s.chosenRing - s.dot : 0);
    name.width += name.away;
  }
  model.messages.forEach(({ ends: [source, target] }, index) => {
    const side = laneOf(target) < laneOf(source) ? -1 : 1;
    // A loop goes round the names of the events between its ends.
    const inside = [...names.values()].filter(({ event, side }) => side > 0 && laneOf(event) === laneOf(source) && rowOf[event]! > rowOf[source]! && rowOf[event]! < rowOf[target]!);
    labels[index].room = shapes[index] === "loop"
      ? [Math.max(bypassRoom(lines, rowOf, laneOf(source), 1, source, target), ...inside.map(({ width }) => width - s.loopW)), 0]
      : [bypassRoom(lines, rowOf, laneOf(source), side, source), bypassRoom(lines, rowOf, laneOf(target), -side, target)];
  });
  slantLoops(model, shapes, lines, labels);
  nestLoops(model, shapes, rowOf, labels);
  const besideLoop = loopRoom(model, shapes, rowOf, labels, tokens);
  model.messages.forEach(({ ends }, index) => {
    if (shapes[index] === "loop" || ends.some((event) => rowOf[event] === undefined)) return;
    const { room, place } = labels[index];
    const first = laneOf(ends[0]) < laneOf(ends[1]) ? 0 : 1;
    // Of a line that is not level, the label is at one end only.
    if (shapes[index] === "slanted" && (place === "below-target" ? 1 : 0) !== first) return;
    room[first] = Math.max(room[first], besideLoop(ends[first], isAbove(labels[index])));
  });
  const heads = lifelineHeads(model, measure, tokens);
  const hasPorts = heads.some((head) => head.ports.length > 0);
  const headHeight = hasPorts ? s.headWithPortsH : s.headH;
  const past = lines.phases.flatMap(({ track }) => (track === null ? [] : [track]));
  const margin = s.marginW + (past.length > 0 ? s.phaseArrowTrackW * (Math.max(...past) + 1) + PHASE_ARROW_REACH : 0);

  const { lanes, width: used } = columns(model, shapes, lines, labels, names, rowOf, heads, margin, measure, tokens);
  const titles = model.phases.map((phase) => measure.lineWidth(phaseTitle(phase)) + s.phaseTitlePadX);
  const width = Math.max(used, ...titles.map((title) => margin + title + 2 * s.phaseInset + 8));
  liftLabels(model, lanes, rowOf, labels, tokens);
  const top = headHeight + 10 + (hasPorts ? s.portNamesH : 0);
  const sides = (phase: number, depth: number) => phaseSides(model.phases[phase], depth, titles[phase], lanes, { left: margin, right: width - 8 }, tokens);
  const beside = besideLoops(model, shapes, rowOf, lanes, labels, tokens, heightOf);
  const { rows, bars, bottom } = heights(model, top, shapes, lines, labels, names, rowOf, beside, tokens, repeatNames, sides);
  placeLoopLabels(model, shapes, rowOf, rows, labels, beside, heightOf);
  return { width, height: bottom + 14, headHeight, top, margin, lanes, rows, rowOf, shapes, lines, labels, names, heads, bars, contradicted, chosen, chosenMessage, ringed };
}

function messageLabels(model: SequenceModel, shapes: readonly MessageShape[], rowOf: readonly (number | undefined)[], measure: TextMeasurer): MessageLabel[] {
  const lanesOf = (message: SequenceMessageLine) => {
    const [source, target] = message.ends.map((event) => model.events[event].lifeline);
    return [Math.min(source, target), Math.max(source, target)];
  };
  const overlap = (one: SequenceMessageLine, other: SequenceMessageLine) => {
    const [first, second] = [lanesOf(one), lanesOf(other)];
    return first[0] < second[1] && second[0] < first[1];
  };
  // The more lifelines, the more a long label on one line widens the page.
  const count = model.lifelines.length;
  const oneLine = count <= 6 ? 240 : count <= 8 ? 165 : 125;

  return model.messages.map((message, index) => {
    const [source, target] = message.ends;
    const shape = shapes[index];
    const [left, right] = lanesOf(message);
    const span = right - left;
    const others = model.messages.map((other, at) => ({ other, at })).filter(({ other, at }) => at !== index && overlap(message, other));
    const startsWithAnother = () => others.some(({ other, at }) => rowOf[other.ends[0]] === rowOf[source] && (shapes[at] === "level" || at < index));
    const anotherComesDown = () => others.some(({ other, at }) => shapes[at] === "slanted" && rowOf[other.ends[1]] === rowOf[target] && rowOf[other.ends[0]]! < rowOf[target]!);

    const name: TextLine = message.name ? [run(message.name, "message")] : [];
    const item: TextLine = message.item ? [run(message.item, "messageItem")] : [];
    const whole: TextLine = name.length > 0 && item.length > 0 ? [...name, run(" ", "message"), ...item] : [...name, ...item];
    const both = name.length > 0 && item.length > 0;
    const twoLines = both && (shape !== "level" || measure.lineWidth(whole) > (span > 1 ? 230 : oneLine));
    const lines = twoLines ? [name, item] : whole.length > 0 ? [whole] : [];
    const place = ((): LabelPlace => {
      if (shape === "loop") return "beside-loop";
      if (shape === "level") {
        if (anotherComesDown()) return span === 1 ? "under-middle" : "below-source";
        return span === 1 ? "middle" : "above-source";
      }
      // A line that goes up, against the order.
      if (rowOf[target]! < rowOf[source]!) return "below-source";
      return startsWithAnother() ? "below-target" : "above-source";
    })();
    return { lines, width: Math.max(0, ...lines.map((line) => measure.lineWidth(line))), place, lift: 0, room: [0, 0], slant: [false, false], middle: 0 };
  });
}

/**
 * The names beside the lifelines. By default only those that tell something: at the ends of a line
 * that is not level or of a succession between lifelines, on an event without a message, with a
 * multiplicity, and in a contradiction.
 */
function eventLabels(model: SequenceModel, shapes: readonly MessageShape[], rowOf: readonly (number | undefined)[], contradicted: ReadonlySet<number>, measure: TextMeasurer, which: SequenceOptions["names"]): Map<number, EventLabel> {
  const laneOf = (event: number) => model.events[event].lifeline;
  const between = model.successions.map(({ ends }) => ends).filter(([source, target]) => laneOf(source) !== laneOf(target));
  const labels = new Map<number, EventLabel>();
  model.events.forEach((event, index) => {
    if (rowOf[index] === undefined) return;
    const lane = event.lifeline;
    // The sides its messages leave or arrive on.
    const taken = new Set<-1 | 1>();
    let slanted = false;
    model.messages.forEach(({ ends: [source, target] }, message) => {
      for (const [end, other] of [[source, target], [target, source]]) {
        if (end !== index) continue;
        taken.add(laneOf(other) < lane ? -1 : 1);
        slanted ||= shapes[message] !== "level";
      }
    });
    if (!event.name && taken.size > 0) return;
    const telling = taken.size === 0 || slanted || event.hasMultiplicity || contradicted.has(index) || between.some((ends) => ends.includes(index));
    if (!telling && which === "telling") return;

    // The sides on which a succession leaves and another arrives, one on each side of the height.
    const crowded = (side: number) => between.some(([source, target]) => source === index && Math.sign(laneOf(target) - lane) === side)
      && between.some(([source, target]) => target === index && Math.sign(laneOf(source) - lane) === side);
    // A loop that starts here goes down on the right.
    const startsLoop = model.messages.some(({ ends }, message) => shapes[message] === "loop" && ends[0] === index);
    const side = startsLoop || (!taken.has(-1) && (taken.has(1) || (crowded(1) && !crowded(-1)))) ? -1 : 1;
    let drop = taken.has(side) ? 12 : 0;
    // A succession that leaves on the side of the name goes down, one that arrives there comes
    // from above.
    const toward = (other: number) => Math.sign(laneOf(other) - lane) === side;
    const leaves = between.some(([source, target]) => source === index && toward(target));
    const arrives = between.some(([source, target]) => target === index && toward(source));
    if (leaves && !arrives) drop -= 8;
    else if (arrives && !leaves) drop += 9;
    const line: TextLine = event.performed ? [run("«perform» ", "keyword"), run(event.name, "event")] : [run(event.name, "event")];
    labels.set(index, { event: index, line, width: measure.lineWidth(line) + 20, side, drop, away: 0 });
  });
  return labels;
}

function lifelineHeads(model: SequenceModel, measure: TextMeasurer, tokens: Tokens): LifelineHead[] {
  const s = tokens.sequence;
  const heads: LifelineHead[] = [];
  model.lifelines.forEach((lifeline, index) => {
    const last = heads[heads.length - 1];
    if (lifeline.owner !== null && last) last.ports.push(index);
    else heads.push({ lifeline: index, ports: [], left: 0, right: 0 });
  });
  for (const head of heads) {
    const { keyword, name, type } = model.lifelines[head.lifeline];
    const widest = Math.max(measure.width(`«${keyword}»`, "keyword"), measure.width(name, "name"), measure.width(type, "type"), s.headMinW);
    const half = widest / 2 + s.headPadX;
    const last = head.ports[head.ports.length - 1];
    head.left = last === undefined ? half : Math.min(half, 60);
    head.right = last === undefined ? half : portWidth(model, last, measure) + s.headGap;
  }
  return heads;
}

const portWidth = (model: SequenceModel, lifeline: number, measure: TextMeasurer) => 14 + measure.lineWidth(portLine(model, lifeline));

/**
 * How far from its lifeline the line of a contradicting succession bends, past the names of the
 * events on the way and the bypasses. Negative on the left.
 */
export function bendOf(model: SequenceModel, names: ReadonlyMap<number, EventLabel>, lines: OrderLines, events: readonly number[], source: number): number {
  const side = names.get(source)?.side ?? 1;
  const bypasses = Math.max(0, ...lines.bypasses.map((bypass) => (bypass.lifeline === model.events[source].lifeline && bypass.side === side ? bypass.offset : 0)));
  const widest = Math.max(0, ...events.map((event) => names.get(event)).map((name) => (name?.side === side ? name.width + 6 : 0)));
  return side * Math.max(widest, 34, bypasses + 14);
}

function columns(model: SequenceModel, shapes: readonly MessageShape[], lines: OrderLines, labels: readonly MessageLabel[], names: ReadonlyMap<number, EventLabel>, rowOf: readonly (number | undefined)[], heads: readonly LifelineHead[], margin: number, measure: TextMeasurer, tokens: Tokens): { lanes: number[]; width: number } {
  const s = tokens.sequence;
  const laneOf = (event: number) => model.events[event].lifeline;
  const last = model.lifelines.length - 1;
  /** Room that lifeline `to` needs to the right of `from`. */
  const needs: { from: number; to: number; width: number }[] = [];
  let beforeFirst = heads[0]?.left ?? 0;
  let afterLast = heads[heads.length - 1]?.right ?? 0;
  const beside = (lane: number, side: number, width: number) => {
    if (side < 0) {
      if (lane === 0) beforeFirst = Math.max(beforeFirst, width);
      else needs.push({ from: lane - 1, to: lane, width });
    } else if (lane === last) afterLast = Math.max(afterLast, width);
    else needs.push({ from: lane, to: lane + 1, width });
  };
  /** What stands beside a lifeline, between the heights of two events. */
  const taken: { lane: number; side: number; width: number; from: number; to: number }[] = [];
  const take = (lane: number, side: number, width: number, events: readonly number[]) => {
    const at = events.flatMap((event) => rowOf[event] ?? []);
    taken.push({ lane, side: Math.sign(side), width, from: Math.min(...at), to: Math.max(...at) });
  };
  for (const name of names.values()) take(laneOf(name.event), name.side, name.width, [name.event]);
  for (const { lifeline, side, offset, sources, targets } of lines.bypasses) take(lifeline, side, offset + 10, [...sources, ...targets]);
  for (const { closing, events } of model.contradictions) {
    if (closing?.kind !== "succession") continue;
    const { ends } = model.successions[closing.succession];
    if (laneOf(ends[0]) !== laneOf(ends[1])) continue;
    const bend = bendOf(model, names, lines, events, ends[0]);
    take(laneOf(ends[0]), bend, Math.abs(bend) + 10, ends);
  }
  model.messages.forEach(({ ends }, index) => {
    const { room, width } = labels[index];
    if (shapes[index] === "loop") take(laneOf(ends[0]), 1, s.loopW + width + room[0] + room[1] + 24, ends);
  });
  for (const { lane, side, width } of taken) beside(lane, side, width);
  // At one height, what is on the right of a lifeline and what is on the left of the next both fit.
  for (const right of taken) {
    if (right.side < 0) continue;
    for (const left of taken) {
      if (left.side < 0 && left.lane === right.lane + 1 && left.from <= right.to && right.from <= left.to) needs.push({ from: right.lane, to: left.lane, width: right.width + left.width });
    }
  }
  model.messages.forEach(({ ends }, index) => {
    const [source, target] = ends.map(laneOf);
    const { room } = labels[index];
    const width = labels[index].width + room[0] + room[1];
    if (shapes[index] === "loop") return;
    // A slanted line crosses its own height, so its label has half of it.
    needs.push({ from: Math.min(source, target), to: Math.max(source, target), width: shapes[index] === "slanted" ? 2 * width + 50 : width + 34 });
  });
  heads.forEach((head, index) => {
    head.ports.forEach((port, position) => needs.push({ from: port - 1, to: port, width: position === 0 ? 90 : portWidth(model, port - 1, measure) + 26 }));
    const before = heads[index - 1];
    if (before) needs.push({ from: before.ports[before.ports.length - 1] ?? before.lifeline, to: head.lifeline, width: before.right + head.left + s.headGap });
  });
  const lanes: number[] = [];
  for (let lane = 0; lane <= last; lane += 1) {
    const least = lane === 0 ? margin + beforeFirst + 6 : lanes[lane - 1] + s.laneW;
    lanes.push(Math.max(least, ...needs.filter((need) => need.to === lane).map((need) => lanes[need.from] + need.width)));
  }
  return { lanes, width: (lanes[last] ?? margin) + afterLast + 22 };
}

/** The left and right ends of the label of a message, and the side of its line it keeps to. */
export function labelSpan(model: SequenceModel, lanes: readonly number[], tokens: Tokens, message: SequenceMessageLine, label: MessageLabel): { left: number; right: number; anchor: "start" | "middle" | "end" } {
  const [source, target] = message.ends.map((event) => lanes[model.events[event].lifeline]);
  const direction = target < source ? -1 : 1;
  const from = (start: number, towards: number) => ({
    left: Math.min(start, start + towards * label.width),
    right: Math.max(start, start + towards * label.width),
    anchor: towards > 0 ? "start" as const : "end" as const,
  });
  switch (label.place) {
    case "middle":
    case "under-middle": {
      // Off the middle, away from the arrowhead and from what the bypasses take.
      const middle = (source + target) / 2 + direction * ((label.room[0] - label.room[1]) / 2 - 3);
      return { left: middle - label.width / 2, right: middle + label.width / 2, anchor: "middle" };
    }
    case "above-source":
    case "below-source":
      return from(source + direction * (16 + label.room[0]), direction);
    case "below-target":
      return from(target - direction * (16 + label.room[1]), -direction);
    case "beside-loop":
      return from(source + label.room[0] + tokens.sequence.loopW + LOOP_GAP, 1);
  }
}

/** Labels on one side of one row that would overlap stand one over the other. */
function liftLabels(model: SequenceModel, lanes: readonly number[], rowOf: readonly (number | undefined)[], labels: readonly MessageLabel[], tokens: Tokens): void {
  const placed: { row: number; above: boolean; left: number; right: number; end: number }[] = [];
  model.messages.forEach((message, index) => {
    const label = labels[index];
    const row = rowOf[message.ends[label.place === "below-target" ? 1 : 0]];
    if (label.place === "beside-loop" || label.lines.length === 0 || row === undefined) return;
    const above = isAbove(label);
    const { left, right } = labelSpan(model, lanes, tokens, message, label);
    label.lift = Math.max(0, ...placed.filter((other) => other.row === row && other.above === above && other.left < right && left < other.right).map((other) => other.end));
    placed.push({ row, above, left, right, end: label.lift + heightOf(label) });
  });
}

/**
 * An open phase is as wide as the page. A closed one covers the lifelines it uses, or the whole
 * page when some of them are not drawn.
 */
function phaseSides({ closed }: SequencePhaseBand, depth: number, title: number, lanes: readonly number[], page: { left: number; right: number }, tokens: Tokens): { left: number; right: number } {
  const s = tokens.sequence;
  const whole = { left: page.left + s.phaseInset * (depth - 1), right: page.right - s.phaseInset * depth };
  if (!closed || closed.visible.length === 0 || closed.visible.length < closed.lifelines) return whole;
  const least = lanes[closed.visible[0]] - s.phaseReach;
  const right = Math.min(whole.right, Math.max(lanes[closed.visible[closed.visible.length - 1]] + s.phaseReach, least + title));
  return { left: Math.max(whole.left, Math.min(least, right - title)), right };
}

/** The height of each row, the phases around them, and where the last one ends. */
function heights(model: SequenceModel, top: number, shapes: readonly MessageShape[], lines: OrderLines, labels: readonly MessageLabel[], names: ReadonlyMap<number, EventLabel>, rowOf: readonly (number | undefined)[], beside: (message: number) => Beside, tokens: Tokens, repeatNames: boolean, sides: (phase: number, depth: number) => { left: number; right: number }): { rows: number[]; bars: PhaseBar[]; bottom: number } {
  const s = tokens.sequence;
  const laneOf = (event: number) => model.events[event].lifeline;
  const rows: number[] = [];
  const bars: PhaseBar[] = [];
  const open: PhaseBar[] = [];
  let cursor = top;
  const close = (keep: number) => {
    if (open.length <= keep) return;
    while (open.length > keep) {
      open.pop()!.bottom = cursor + 2;
      cursor += 6;
    }
    cursor += 6;
  };
  const follows = new Set(lines.phases.flatMap(({ later, track }) => (track === null ? [later] : [])));
  const reached = new Set(model.successions.filter(({ ends: [source, target] }) => laneOf(source) !== laneOf(target)).map(({ ends }) => ends[1]));
  model.rows.forEach((row, index) => {
    const path: number[] = [];
    for (let phase = row.phase; phase !== null; phase = model.phases[phase].owner) path.unshift(phase);
    let same = 0;
    while (same < open.length && same < path.length && open[same].phase === path[same]) same += 1;
    close(same);
    for (const phase of path.slice(same)) {
      const depth = open.length;
      if (follows.delete(phase)) cursor += s.phaseArrowH;
      // The first phase is right under the heads.
      const namesLifelines = repeatNames && depth === 0 && bars.length > 0 && !model.phases[phase].closed;
      const bar = { phase, depth, ...sides(phase, depth), top: cursor, bottom: cursor, namesLifelines };
      open.push(bar);
      bars.push(bar);
      if (!model.phases[phase].closed) cursor += (namesLifelines ? s.phaseTitleWithNamesH : s.phaseTitleH) + 4;
    }
    if (row.phase !== null && model.phases[row.phase].closed) {
      rows.push(cursor + s.phaseClosedH / 2);
      cursor += s.phaseClosedH - 2;
      return;
    }

    let above = 13;
    let below = 9;
    let least = Number.NEGATIVE_INFINITY;
    model.messages.forEach(({ ends: [source, target] }, message) => {
      const label = labels[message];
      const shape = shapes[message];
      const starts = rowOf[source] === index;
      const ends = rowOf[target] === index;
      if (label.lines.length > 0 && label.place !== "beside-loop" && (label.place === "below-target" ? ends : starts)) {
        if (isAbove(label)) above = Math.max(above, label.lift + heightOf(label) + 5);
        else below = Math.max(below, label.lift + heightOf(label) + 8);
      }
      if (shape !== "level" && (starts || ends)) below = Math.max(below, 11);
      const start = rowOf[source] === undefined ? undefined : rows[rowOf[source]];
      if (start === undefined || !ends) return;
      if (shape === "loop") {
        const taken = beside(message)(rowOf[source]!).down + beside(message)(index).up;
        least = Math.max(least, start + taken + Math.max(heightOf(label) + (taken > 0 ? 0 : 8), taken > 0 ? 0 : 28));
      }
      else if (shape === "slanted") least = Math.max(least, start + s.transitH);
    });
    // The arrow of a succession comes down to the event, next to the label.
    if (above > 13 && row.events.some((event) => reached.has(event))) above += 9;
    for (const event of row.events) below = Math.max(below, (names.get(event)?.drop ?? 0) + 8);
    const place = Math.max(least, cursor + above);
    rows.push(place);
    cursor = place + below;
  });
  close(0);
  return { rows, bars, bottom: Math.max(cursor, top + 30) };
}
