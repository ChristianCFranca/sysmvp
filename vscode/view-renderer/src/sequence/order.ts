// The order of a sequence: what the product says of it (`follows`), ready to ask about any two
// events, and how it is drawn on the lifelines.
import type { SequenceEventMark, SequenceModel, SequencePhaseBand } from "./model.ts";

type Ordered = {
  events: readonly Pick<SequenceEventMark, "follows">[];
  phases: readonly Pick<SequencePhaseBand, "owner" | "follows">[];
  rows: SequenceModel["rows"];
};

export interface EventOrder {
  /** Whether the first event comes before the second in every run of the interaction. */
  precedes(earlier: number, later: number): boolean;
  /** Whether everything in the first phase comes before everything in the second. */
  phasePrecedes(earlier: number, later: number): boolean;
}

/**
 * Two events have an order exactly when `follows` leads from one to the other. What is in a phase
 * comes after the start of the phase and before its end, and `follows` between two phases goes
 * from the end of one to the start of the other.
 */
export function orderOf({ events, phases, rows }: Ordered): EventOrder {
  const start = (phase: number) => events.length + 2 * phase;
  const next: number[][] = Array.from({ length: events.length + 2 * phases.length }, () => []);
  events.forEach(({ follows }, event) => follows.forEach((earlier) => next[earlier].push(event)));
  phases.forEach(({ owner, follows }, phase) => {
    next[start(phase)].push(start(phase) + 1);
    if (owner !== null) {
      next[start(owner)].push(start(phase));
      next[start(phase) + 1].push(start(owner) + 1);
    }
    follows.forEach((earlier) => next[start(earlier) + 1].push(start(phase)));
  });
  for (const { events: held, phase } of rows) {
    if (phase === null) continue;
    for (const event of held) {
      next[start(phase)].push(event);
      next[event].push(start(phase) + 1);
    }
  }
  const reached: (Set<number> | undefined)[] = [];
  const after = (node: number): Set<number> => {
    const known = reached[node];
    if (known) return known;
    const found = new Set<number>();
    const pending = [node];
    while (pending.length > 0) {
      for (const later of next[pending.pop()!]) {
        if (found.has(later)) continue;
        found.add(later);
        pending.push(later);
      }
    }
    return (reached[node] = found);
  };
  return {
    precedes: (earlier, later) => after(earlier).has(later),
    phasePrecedes: (earlier, later) => earlier !== later && after(start(earlier) + 1).has(start(later)),
  };
}

/** For each of `count` things, those it comes right after, with nothing else between the two. */
export function rightAfter(count: number, precedes: (earlier: number, later: number) => boolean): number[][] {
  const all = Array.from({ length: count }, (_, index) => index);
  const before = all.map((later) => all.filter((earlier) => precedes(earlier, later)));
  // One bit for each thing: a large view has thousands of events.
  const bits = before.map((earliers) => {
    const set = new Uint32Array(Math.ceil(count / 32));
    for (const earlier of earliers) set[earlier >>> 5] |= 1 << (earlier & 31);
    return set;
  });
  return before.map((earliers) => {
    const further = new Uint32Array(Math.ceil(count / 32));
    for (const between of earliers) bits[between].forEach((word, at) => (further[at] |= word));
    return earliers.filter((earlier) => (further[earlier >>> 5] & (1 << (earlier & 31))) === 0);
  });
}

/** The line beside a lifeline that takes an order round the events it does not include. */
export interface Bypass {
  lifeline: number;
  /** -1 on the left of the lifeline, 1 on the right. */
  side: -1 | 1;
  /** How far from the lifeline it runs. */
  offset: number;
  /** Each of these events comes before each of the targets. From top to bottom. */
  sources: number[];
  targets: number[];
}

/** From the bottom of one phase to the top of a later one. */
export interface PhaseArrow {
  earlier: number;
  later: number;
  /** The place in the margin of an arrow that goes past other phases, or `null` between two
   * neighbours. */
  track: number | null;
}

/** What draws the order, beside the messages and the successions between lifelines. */
export interface OrderLines {
  /** Neighbours on one lifeline, joined by a solid line. */
  straight: [number, number][];
  bypasses: Bypass[];
  /** Between lifelines, where no message and no succession of the model says it. */
  across: [number, number][];
  phases: PhaseArrow[];
}

/** From the lifeline to the first bypass, without and with room for the head of an arrow. */
const BYPASS = 13;
const BYPASS_PAST_ARROW = 27;
const BYPASS_TRACK = 10;

export function orderLines(model: SequenceModel, rowOf: readonly (number | undefined)[]): OrderLines {
  const { events, messages, successions } = model;
  const order = orderOf(model);
  // What the arrows between the phases already say.
  const byPhases = orderOf({ ...model, events: events.map(() => ({ follows: [] })) });
  const laneOf = (event: number) => events[event].lifeline;
  const row = (event: number) => rowOf[event]!;
  const drawn = events.flatMap((_, event) => (rowOf[event] === undefined ? [] : [event])).sort((one, other) => row(one) - row(other) || one - other);
  const pair = (ends: readonly number[]) => ends.join();
  const told = new Set([...messages, ...successions.filter(({ ends }) => laneOf(ends[0]) !== laneOf(ends[1]))].map(({ ends }) => pair(ends)));

  const straight: [number, number][] = [];
  model.lifelines.forEach((_, lifeline) => {
    const on = drawn.filter((event) => laneOf(event) === lifeline);
    on.slice(1).forEach((event, index) => {
      if (order.precedes(on[index], event) && !byPhases.precedes(on[index], event)) straight.push([on[index], event]);
    });
  });
  straight.forEach((ends) => told.add(pair(ends)));

  const left = drawn.flatMap((later) => events[later].follows.map((earlier) => [earlier, later] as [number, number])).filter((ends) => !told.has(pair(ends)));
  const across = left.filter(([earlier, later]) => laneOf(earlier) !== laneOf(later));
  const arrows = [...messages.map(({ ends }) => ends), ...successions.map(({ ends }) => ends).filter(([source, target]) => laneOf(source) !== laneOf(target)), ...across];
  return {
    straight,
    bypasses: bypasses(arrows, laneOf, row, drawn, left.filter(([earlier, later]) => laneOf(earlier) === laneOf(later))),
    across,
    phases: phaseArrows(model, byPhases),
  };
}

/** Events that wait for the same ones share a line. Lines that would overlap run side by side, on
 * the side where fewer arrows leave or arrive. */
function bypasses(arrows: readonly (readonly number[])[], laneOf: (event: number) => number, row: (event: number) => number, drawn: readonly number[], pairs: readonly [number, number][]): Bypass[] {
  const groups = new Map<string, { sources: number[]; targets: number[] }>();
  for (const target of new Set(pairs.map(([, later]) => later))) {
    const sources = pairs.filter(([, later]) => later === target).map(([earlier]) => earlier).sort((one, other) => row(one) - row(other));
    const known = groups.get(sources.join());
    if (known) known.targets.push(target);
    else groups.set(sources.join(), { sources, targets: [target] });
  }
  // The short ones first, so that they are nearer to the lifeline than those that go round them.
  const reach = ({ sources, targets }: { sources: number[]; targets: number[] }) => [row(sources[0]), row(targets[targets.length - 1])];
  const sorted = [...groups.values()].map((group) => ({ ...group, lifeline: laneOf(group.sources[0]), from: reach(group)[0], to: reach(group)[1] }))
    .sort((one, other) => one.lifeline - other.lifeline || one.to - one.from - (other.to - other.from) || one.from - other.from);
  const placed: (Bypass & { from: number; to: number; track: number; heads: boolean })[] = [];
  for (const { sources, targets, lifeline, from, to } of sorted) {
    const inside = new Set(drawn.filter((event) => laneOf(event) === lifeline && row(event) >= from && row(event) <= to));
    const on = (side: number) => arrows.flatMap(([source, target]) => {
      const touches = (event: number, other: number) => inside.has(event) && (laneOf(other) < lifeline ? -1 : 1) === side;
      return touches(source, target) || touches(target, source) ? [touches(target, source)] : [];
    });
    const [best] = ([-1, 1] as const).map((side) => {
      const beside = placed.filter((other) => other.lifeline === lifeline && other.side === side && other.from <= to && from <= other.to);
      const taken = beside.map(({ track }) => track);
      let track = 0;
      while (taken.includes(track)) track += 1;
      const ends = on(side);
      // Two that overlap in part cross, which is harder to read than a message that passes.
      const crossed = beside.filter((other) => (other.from < from && from < other.to && other.to < to) || (from < other.from && other.from < to && to < other.to));
      return { side, track, heads: ends.includes(true), price: 2 * ends.length + 3 * track + 5 * crossed.length };
    }).sort((one, other) => one.price - other.price);
    placed.push({ lifeline, side: best.side, offset: 0, sources, targets, from, to, track: best.track, heads: best.heads });
  }
  return placed.map(({ lifeline, side, sources, targets, track }) => {
    const heads = placed.some((other) => other.lifeline === lifeline && other.side === side && other.heads);
    return { lifeline, side, sources, targets, offset: (heads ? BYPASS_PAST_ARROW : BYPASS) + BYPASS_TRACK * track };
  });
}

/** The arrows between the phases that are drawn. One that goes past another phase runs in the
 * margin, so that it does not seem to pass through it. */
function phaseArrows({ phases, rows }: SequenceModel, order: EventOrder): PhaseArrow[] {
  const extents = phases.map((_, phase) => {
    const held = rows.flatMap((row, index) => {
      for (let at = row.phase; at !== null; at = phases[at].owner) if (at === phase) return [index];
      return [];
    });
    return { first: held[0], last: held[held.length - 1] };
  });
  // A phase can have nothing to draw, and still be between two others.
  const drawn = phases.flatMap((_, phase) => (extents[phase].first === undefined ? [] : [phase]));
  const follows = rightAfter(drawn.length, (earlier, later) => phases[drawn[earlier]].owner === phases[drawn[later]].owner && order.phasePrecedes(drawn[earlier], drawn[later]));
  const taken: { from: number; to: number; track: number }[] = [];
  return follows.flatMap((earliers, index) => earliers.map((position): PhaseArrow => {
    const [earlier, later] = [drawn[position], drawn[index]];
    const [from, to] = [extents[earlier].last, extents[later].first];
    if (to === from + 1) return { earlier, later, track: null };
    let track = 0;
    while (taken.some((other) => other.track === track && other.from <= to && from <= other.to)) track += 1;
    taken.push({ from, to, track });
    return { earlier, later, track };
  }));
}

/** How far the bypasses reach from the lifeline on one side of it, between the heights of two of
 * its events. */
export function bypassRoom({ bypasses }: OrderLines, rowOf: readonly (number | undefined)[], lifeline: number, side: number, from: number, to = from): number {
  const [top, bottom] = [rowOf[from], rowOf[to]];
  if (top === undefined || bottom === undefined) return 0;
  const beside = bypasses.filter((bypass) => bypass.lifeline === lifeline && bypass.side === side
    && rowOf[bypass.sources[0]]! <= Math.max(top, bottom) && rowOf[bypass.targets[bypass.targets.length - 1]]! >= Math.min(top, bottom));
  return Math.max(0, ...beside.map(({ offset }) => offset));
}
