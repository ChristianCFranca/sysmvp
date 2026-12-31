// Whether a Sequence View says the order of the model, and nothing else. The tests read the order
// back from the drawing alone, as a person with a pen would: from a dot, down the solid lines and
// along the arrows. The model is asked only afterwards.
import { describe, expect, it } from "vitest";
import { buildSequence, DEFAULT_SEQUENCE_OPTIONS, drawSequence, focusSequence, orderAround, orderAroundMessage, orderOf, type SequenceModel, type SequenceOptions, TOKENS, type ViewInput } from "../src/index.ts";
import { labelSpan, layoutSequence } from "../src/sequence/layout.ts";
import { rightAfter } from "../src/sequence/order.ts";
import { fixture, measurer } from "./support.ts";

const FIXTURES = ["alarm-call", "readings-in-any-order", "crossing-messages", "use-case-ports", "twelve-lifelines", "phases", "contradiction", "events-without-message", "free-event-between"];

interface Point { x: number; y: number }
interface Box { left: number; right: number; top: number; bottom: number }

/** The parts of the drawing of one class, each up to the end of its group. */
function groups(svg: string, className: string): string[] {
  return svg.split("\n").filter((line) => new RegExp(`^<g class="[^"]*\\b${className}(?![\\w-])[^"]*"`).test(line));
}

const numbers = (text: string) => (text.match(/-?\d+(?:\.\d+)?/g) ?? []).map(Number);
const near = (one: number, other: number, by = 0.11) => Math.abs(one - other) <= by;

/** The points of a path of M, L, H, V, C and Q, with curves cut into small steps. */
function trace(d: string): Point[][] {
  const pieces: Point[][] = [];
  let at: Point = { x: 0, y: 0 };
  for (const [, command, text] of d.matchAll(/([MLHVCQ])([^MLHVCQ]*)/g)) {
    const values = numbers(text);
    if (command === "M") {
      at = { x: values[0], y: values[1] };
      pieces.push([at]);
      continue;
    }
    const points: Point[] = [];
    if (command === "H") points.push({ x: values[0], y: at.y });
    else if (command === "V") points.push({ x: at.x, y: values[0] });
    else for (let index = 0; index < values.length; index += 2) points.push({ x: values[index], y: values[index + 1] });
    if (command === "C" || command === "Q") {
      const controls = [at, ...points];
      const on = (points: Point[], t: number): Point => (points.length === 1 ? points[0]
        : on(points.slice(1).map((point, index) => ({ x: points[index].x + (point.x - points[index].x) * t, y: points[index].y + (point.y - points[index].y) * t })), t));
      for (let step = 1; step <= 40; step += 1) pieces[pieces.length - 1].push(on(controls, step / 40));
    } else pieces[pieces.length - 1].push(...points);
    at = points[points.length - 1];
  }
  return pieces;
}

/** From each dot, the dots that solid lines and arrows lead to. The keys are those of the events. */
function readOrder(svg: string): { dots: Map<string, Point>; leads: (earlier: string, later: string) => boolean; crossed: number } {
  const dots = new Map(groups(svg, "vr-event").map((group) => {
    const circle = group.match(/<circle [^>]*cx="([^"]+)" cy="([^"]+)"/);
    if (!circle) throw new Error(`An event without a dot: ${group}`);
    return [group.match(/data-event="([^"]*)"/)![1], { x: Number(circle[1]), y: Number(circle[2]) }];
  }));
  /** The one dot at a place, or a failure: a line that ends nowhere, or between two dots, misleads. */
  const dotAt = (point: Point, within: number): string => {
    const found = [...dots].filter(([, dot]) => Math.hypot(dot.x - point.x, dot.y - point.y) <= within).map(([key]) => key);
    if (found.length !== 1) throw new Error(`${found.length} dots at ${point.x}, ${point.y}`);
    return found[0];
  };
  const next = new Map<string, Set<string>>([...dots.keys()].map((key) => [key, new Set()]));
  const passesOver = (points: Point[], ends: string[]) => [...dots].filter(([key, dot]) => !ends.includes(key) && points.slice(1).some((to, index) => {
    const from = points[index];
    const [x, y] = [to.x - from.x, to.y - from.y];
    const along = Math.max(0, Math.min(1, ((dot.x - from.x) * x + (dot.y - from.y) * y) / (x * x + y * y || 1)));
    return Math.hypot(from.x + along * x - dot.x, from.y + along * y - dot.y) < TOKENS.sequence.dot + 1;
  })).map(([key]) => key);

  // The solid lines, whatever path they are drawn by: two that share a place would lead to both.
  const solid = [...svg.matchAll(/<path [^>]*class="vr-order[^"]*"[^>]*>/g)].map(([element]) => element);
  const runs: { x: number; top: number; bottom: number }[] = [];
  const joins: { from: string; to: Point }[] = [];
  const leaves: { from: Point; to: string }[] = [];
  for (const element of solid) {
    for (const points of trace(element.match(/ d="([^"]+)"/)![1])) {
      const [first, last] = [points[0], points[points.length - 1]];
      expect(last.y, "a solid line goes down").toBeGreaterThan(first.y);
      if (element.includes("vr-bypass")) {
        if (points.length === 2) runs.push({ x: first.x, top: first.y, bottom: last.y });
        else if ([...dots.values()].some((dot) => near(dot.x, first.x) && near(dot.y, first.y))) joins.push({ from: dotAt(first, 0.2), to: last });
        else leaves.push({ from: first, to: dotAt(last, 0.2) });
      } else {
        const ends = [dotAt(first, 0.2), dotAt(last, 0.2)];
        expect(passesOver(points, ends), "a solid line passes over an event").toEqual([]);
        next.get(ends[0])!.add(ends[1]);
      }
    }
  }
  for (const { x, top, bottom } of runs) {
    expect(passesOver([{ x, y: top }, { x, y: bottom }], []), "a bypass passes over an event").toEqual([]);
    for (const other of runs) {
      const overlap = other !== runs.find((run) => run.x === x && run.top === top && run.bottom === bottom) && other.top < bottom && top < other.bottom;
      if (overlap) expect(Math.abs(other.x - x), "two bypasses side by side").toBeGreaterThan(8);
    }
  }
  for (const join of joins) {
    for (const leave of leaves) {
      const run = runs.find(({ x, top, bottom }) => near(x, join.to.x) && near(x, leave.from.x) && top <= join.to.y + 0.11 && bottom >= leave.from.y - 0.11 && join.to.y <= leave.from.y + 0.11);
      if (run) next.get(join.from)!.add(leave.to);
    }
  }

  // Two solid lines that cross do not meet: one of them goes over the other.
  const passes = groups(svg, "vr-pass").map((group) => trace(group.match(/ d="([^"]+)"/)![1])[0]);
  const lines = solid.concat(groups(svg, "vr-phase-order").map((group) => group.match(/<path [^>]*>/)![0]))
    .map((element) => trace(element.match(/ d="([^"]+)"/)![1]).flatMap((points) => points.slice(1).map((to, index) => [points[index], to] as const)));
  let crossed = 0;
  lines.forEach((one, index) => {
    for (const other of lines.slice(index + 1)) for (const [a, b] of one) for (const [c, d] of other) {
      const side = (from: Point, to: Point, point: Point) => (to.x - from.x) * (point.y - from.y) - (to.y - from.y) * (point.x - from.x);
      const [start, end] = [side(c, d, a), side(c, d, b)];
      if (start * end >= -1e-6 || side(a, b, c) * side(a, b, d) >= -1e-6) continue;
      const at = { x: a.x + ((b.x - a.x) * start) / (start - end), y: a.y + ((b.y - a.y) * start) / (start - end) };
      if ([...dots.values()].some((dot) => Math.hypot(dot.x - at.x, dot.y - at.y) < 3)) continue;
      crossed += 1;
      expect(passes.some((points) => points.some((point) => Math.hypot(point.x - at.x, point.y - at.y) < 2)), `two lines seem to meet at ${at.x}, ${at.y}`).toBe(true);
    }
  });

  // Arrows, with those in the red of a contradiction.
  for (const group of [...groups(svg, "vr-message"), ...groups(svg, "vr-succession"), ...groups(svg, "vr-order-across")]) {
    if (group.includes("vr-message-label")) continue;
    const [points] = trace(group.match(/ d="([^"]+)"/)![1]);
    const [x, y] = numbers(group.match(/translate\(([^)]+)\)/)![1]);
    const ends = [dotAt(points[0], 8), dotAt({ x, y }, 8)];
    expect(passesOver(points, ends), "an arrow passes over an event").toEqual([]);
    next.get(ends[0])!.add(ends[1]);
  }

  // An arrow between two phases: from all that is inside one to all that is inside the other.
  const boxes = svg.split("\n").filter((line) => line.startsWith("<rect ") && line.includes(`rx="${TOKENS.sequence.phaseRadius}"`)).concat(
    groups(svg, "vr-phase").map((group) => group.match(/<rect [^>]*>/)![0])).map((rect): Box => {
    const value = (name: string) => Number(rect.match(new RegExp(` ${name}="([^"]+)"`))![1]);
    return { left: value("x"), top: value("y"), right: value("x") + value("width"), bottom: value("y") + value("height") };
  });
  const inside = (box: Box) => [...dots].filter(([, { x, y }]) => x > box.left && x < box.right && y > box.top && y < box.bottom).map(([key]) => key);
  const bands: { from: Box; to: Box }[] = [];
  for (const group of groups(svg, "vr-phase-order")) {
    const [points] = trace(group.match(/ d="([^"]+)"/)![1]);
    const [first, last] = [points[0], points[points.length - 1]];
    const edge = (at: Point, down: boolean) => boxes.filter(({ left, right, top, bottom }) => first.x === points[1].x
      ? at.x > left && at.x < right && near(at.y, down ? bottom : top - 2)
      : near(at.x, down ? left : left - 2) && at.y > top && at.y < bottom);
    // The area of an open phase and its title start at one height: the area is the taller one.
    const whole = (found: Box[]) => found.sort((one, other) => other.bottom - other.top - (one.bottom - one.top))[0];
    const [from, to] = [whole(edge(first, true)), whole(edge(last, false))];
    if (!from || !to) throw new Error("An arrow between phases that ends nowhere");
    bands.push({ from, to });
  }
  const isIn = (inner: Box, outer: Box) => inner.top >= outer.top && inner.bottom <= outer.bottom;
  // Through a phase that holds no dot, the arrows still lead on.
  const bandsAfter = (box: Box, seen = new Set<Box>()): Set<Box> => {
    for (const band of bands) if (isIn(box, band.from) && !seen.has(band.to)) bandsAfter(band.to, seen.add(band.to));
    return seen;
  };
  for (const { from } of bands) for (const to of bandsAfter(from)) for (const earlier of inside(from)) for (const later of inside(to)) next.get(earlier)!.add(later);

  const leads = (earlier: string, later: string) => {
    const seen = new Set<string>();
    const pending = [earlier];
    while (pending.length > 0) for (const key of next.get(pending.pop()!)!) if (!seen.has(key)) pending.push(key), seen.add(key);
    return seen.has(later);
  };
  return { dots, leads, crossed };
}

const draw = (model: SequenceModel, view: Partial<SequenceOptions> = {}) =>
  drawSequence(model, { measure: measurer, theme: "light", view: { ...DEFAULT_SEQUENCE_OPTIONS, ...view }, repeatNames: true });

/** The order with what contradicts it, which the product leaves out and the drawing shows in red. */
function withContradictions(model: SequenceModel): SequenceModel {
  const events = model.events.map((event) => ({ ...event, follows: [...event.follows] }));
  for (const { closing } of model.contradictions) {
    if (closing?.kind === "succession" || closing?.kind === "message") {
      const [source, target] = closing.kind === "succession" ? model.successions[closing.succession].ends : model.messages[closing.message].ends;
      events[target].follows.push(source);
    }
  }
  return { ...model, events };
}

/** Every pair of events of the drawing against the whole model. Returns how many of each it saw. */
function compare(whole: SequenceModel, view: Partial<SequenceOptions> = {}): { ordered: number; free: number; crossed: number } {
  const { svg, model: part } = draw(whole, view);
  const { dots, leads, crossed } = readOrder(svg);
  const isWhole = part.events.length === whole.events.length;
  const order = orderOf(isWhole ? withContradictions(whole) : whole);
  const indexOf = new Map(whole.events.map(({ key }, index) => [key, index]));
  const seen = { ordered: 0, free: 0, crossed };
  for (const earlier of dots.keys()) {
    for (const later of dots.keys()) {
      if (earlier === later) continue;
      const [one, other] = [indexOf.get(earlier)!, indexOf.get(later)!];
      const stated = order.precedes(one, other);
      if (leads(earlier, later) !== stated) throw new Error(`${earlier} → ${later}: the drawing says ${!stated}, the model ${stated}`);
      if (stated) seen.ordered += 1;
      else if (!order.precedes(other, one)) seen.free += 1;
    }
  }
  return seen;
}

/** No name of an event stands on a solid line beside a lifeline. */
function expectClearNames(model: SequenceModel, view: Partial<SequenceOptions>): void {
  const { lanes, rowOf, names, lines } = layoutSequence(model, measurer, TOKENS, { ...DEFAULT_SEQUENCE_OPTIONS, ...view }, true);
  for (const { event, side, away, line } of names.values()) {
    const start = lanes[model.events[event].lifeline] + side * (9 + away);
    const [left, right] = [start, start + side * measurer.lineWidth(line)].sort((one, other) => one - other);
    for (const { lifeline, side: beside, offset, sources, targets } of lines.bypasses) {
      const x = lanes[lifeline] + beside * offset;
      const passes = rowOf[sources[0]]! <= rowOf[event]! && rowOf[targets[targets.length - 1]]! >= rowOf[event]!;
      if (passes && x > left && x < right) throw new Error(`the name of ${model.events[event].key} cuts a line`);
    }
  }
}

/** Of two loops of one lifeline, neither has its line on the line or on the name of the other. */
function expectClearLoops(model: SequenceModel, view: Partial<SequenceOptions>): number {
  const { rowOf, labels, shapes } = layoutSequence(model, measurer, TOKENS, { ...DEFAULT_SEQUENCE_OPTIONS, ...view }, true);
  const loops = model.messages.flatMap(({ ends: [source, target] }, index) => (shapes[index] === "loop" ? [{ lane: model.events[source].lifeline, from: rowOf[source]!, to: rowOf[target]!, line: labels[index].room[0] + TOKENS.sequence.loopW, width: labels[index].width }] : []));
  let together = 0;
  loops.forEach((one, index) => {
    for (const other of loops.slice(index + 1)) {
      if (one.lane !== other.lane || one.to <= other.from || other.to <= one.from) continue;
      together += 1;
      const [inner, outer] = [one, other].sort((a, b) => a.line - b.line);
      if (outer.line <= inner.line + inner.width + 8) throw new Error(`two loops on lifeline ${one.lane} cover each other`);
    }
  });
  return together;
}

/** Numbers that look random and are the same on every run. */
function dice(seed: number): (sides: number) => number {
  let state = seed * 2654435761 + 1;
  return (sides) => {
    state = Math.imul(state ^ (state >>> 15), state | 1);
    state ^= state + Math.imul(state ^ (state >>> 7), state | 61);
    return ((state ^ (state >>> 14)) >>> 0) % sides;
  };
}

/** A model nobody would write: events and messages on a few lifelines, successions at random, and
 * phases one after another with or without an order between them. */
function tangled(seed: number): SequenceModel {
  const roll = dice(seed);
  const base = buildSequence(fixture("sequence/alarm-call"));
  const lanes = 1 + roll(5);
  const phases = roll(2) === 0 ? 0 : 2 + roll(3);
  const model: SequenceModel = {
    ...base,
    lifelines: Array.from({ length: lanes }, (_, index) => ({ ...base.lifelines[0], node: index, key: `l${index}`, name: `lane${index}`, owner: null })),
    events: [], messages: [], successions: [], rows: [], contradictions: [],
    phases: Array.from({ length: phases }, (_, index) => ({ node: 100 + index, key: `p${index}`, name: `phase${index}`, owner: null, follows: [], closed: null })),
  };
  const phaseOf: (number | null)[] = [];
  const event = (lifeline: number, phase: number | null) => {
    const index = model.events.length;
    phaseOf.push(phase);
    model.events.push({ ...base.events[0], node: 200 + index, key: `e${index}`, name: `event${index}${"x".repeat((index * 7 + seed) % 40)}`, lifeline, hasMultiplicity: false, performed: false, follows: [] });
    return index;
  };
  const leads: [number, number][] = [];
  const height = 3 + roll(14);
  for (let row = 0; row < height; row += 1) {
    const phase = phases === 0 ? null : Math.min(phases - 1, Math.floor((row * phases) / height));
    const source = event(roll(lanes), phase);
    const events = [source];
    if (roll(3) > 0) {
      const target = event(roll(lanes), phase);
      const isLevel = model.events[source].lifeline !== model.events[target].lifeline && roll(4) > 0;
      if (isLevel) events.push(target);
      model.messages.push({ node: 300 + row, key: `m${row}`, name: `message${row}`, item: "", ends: [source, target] });
      leads.push([source, target]);
      model.rows.push({ events, phase });
      if (!isLevel) model.rows.push({ events: [target], phase });
    } else model.rows.push({ events, phase });
  }
  const rowOf = model.events.map((_, index) => model.rows.findIndex(({ events }) => events.includes(index)));
  for (let count = roll(2 * height); count > 0; count -= 1) {
    const [one, other] = [roll(model.events.length), roll(model.events.length)].sort((a, b) => rowOf[a] - rowOf[b]);
    if (rowOf[one] === rowOf[other]) continue;
    model.successions.push({ ends: [one, other], source: null });
    leads.push([one, other]);
  }
  const phaseLeads: [number, number][] = [];
  model.phases.forEach((_, later) => {
    for (let earlier = 0; earlier < later; earlier += 1) if (roll(5) < 2) phaseLeads.push([earlier, later]);
  });
  // The whole order, step by step, and then what the product publishes of it.
  const closure = (count: number, pairs: readonly [number, number][]) => {
    const before = Array.from({ length: count }, () => new Set<number>());
    for (const [one, other] of pairs) before[one].add(other);
    for (let changed = true; changed;) {
      changed = false;
      for (const later of before) for (const one of [...later]) for (const other of before[one]) if (!later.has(other)) changed = !!later.add(other);
    }
    return (one: number, other: number) => before[one].has(other);
  };
  const phasePrecedes = closure(phases, phaseLeads);
  const byPhase = (one: number, other: number) => phaseOf[one] !== null && phaseOf[other] !== null && phasePrecedes(phaseOf[one], phaseOf[other]);
  const all = model.events.flatMap((_, one) => model.events.flatMap((_, other): [number, number][] => (byPhase(one, other) ? [[one, other]] : [])));
  const precedes = closure(model.events.length, [...leads, ...all]);
  rightAfter(phases, phasePrecedes).forEach((follows, phase) => (model.phases[phase].follows = follows));
  rightAfter(model.events.length, precedes).forEach((follows, index) => (model.events[index].follows = follows.filter((earlier) => !byPhase(earlier, index))));
  return model;
}

/** Messages from one lifeline to itself, some of them during others. */
function nested(seed: number): SequenceModel {
  const roll = dice(seed);
  const base = tangled(seed);
  const rows = 4 + roll(6);
  const events = Array.from({ length: rows }, (_, index) => ({ ...tangled(1).events[0], key: `e${index}`, name: `event${index}`, lifeline: 0, follows: [] }));
  const messages = Array.from({ length: 2 + roll(3) }, (_, index) => {
    const source = roll(rows - 1);
    return { node: 300 + index, key: `m${index}`, name: `message${"x".repeat(roll(20))}`, item: "", ends: [source, source + 1 + roll(rows - source - 1)] as [number, number] };
  });
  return { ...base, events, messages, successions: [], phases: [], contradictions: [], rows: events.map((_, index) => ({ events: [index], phase: null })) };
}

/** Messages that share their events: each row takes up events of the rows over it. */
function shared(seed: number): SequenceModel {
  const roll = dice(seed);
  const base = tangled(seed);
  const lanes = 2 + roll(2);
  const model: SequenceModel = {
    ...base,
    lifelines: Array.from({ length: lanes }, (_, index) => ({ ...tangled(1).lifelines[0], node: index, key: `l${index}`, name: `lane${index}` })),
    events: [], messages: [], successions: [], rows: [], phases: [], contradictions: [],
  };
  const last: (number | undefined)[] = Array.from({ length: lanes });
  const event = (lifeline: number, row: number) => {
    const index = model.events.length;
    model.events.push({ ...tangled(1).events[0], node: 200 + index, key: `e${index}`, name: `event${index}`, lifeline, follows: [] });
    model.rows[row] = { events: [...(model.rows[row]?.events ?? []), index], phase: null };
    return (last[lifeline] = index);
  };
  const message = (source: number, target: number) => {
    const index = model.messages.length;
    model.messages.push({ node: 300 + index, key: `m${index}`, name: `message${"x".repeat(roll(30))}`, item: roll(3) === 0 ? "Item" : "", ends: [source, target] });
  };
  for (let row = 0; row < 4 + roll(5); row += 1) {
    const before = [...last];
    // Mostly from the event right before, and now and then from one further up, past others.
    const loops = before.flatMap((nearest, lane) => {
      if (nearest === undefined || roll(2) === 0) return [];
      const all = model.events.flatMap((event, index) => (event.lifeline === lane ? [index] : []));
      return [[roll(3) === 0 ? all[roll(all.length)] : nearest, event(lane, row)] as const];
    });
    const lane = roll(lanes - 1);
    const here = [lane, lane + 1].map((lane) => loops.find(([, later]) => model.events[later].lifeline === lane)?.[1] ?? event(lane, row));
    message(...((roll(2) === 0 ? here : here.reverse()) as [number, number]));
    for (const ends of loops) message(...ends);
  }
  for (const { ends: [source, target] } of model.messages) model.events[target].follows = [...model.events[target].follows, source];
  return model;
}

/** No message lies on another: neither along its line nor on its head, but two loops from one event
 * or to one. Returns how many loops meet another message at an event. */
function expectClearMessages(model: SequenceModel): number {
  const { svg } = draw(model);
  const { dots } = readOrder(svg);
  const near = (one: Point, other: Point) => Math.hypot(one.x - other.x, one.y - other.y);
  const arrows = groups(svg, "vr-message").filter((group) => !group.includes("vr-message-label")).map((group) => {
    const [points] = trace(group.match(/ d="([^"]+)"/)![1]);
    const [x, y] = numbers(group.match(/translate\(([^)]+)\)/)![1]);
    const angle = (Number(group.match(/rotate\(([^)]+)\)/)![1]) * Math.PI) / 180;
    const { length, width } = TOKENS.sequence.arrow;
    const line = points.slice(1).flatMap((to, index) => {
      const from = points[index];
      const steps = Math.max(1, Math.round(near(from, to)));
      return Array.from({ length: steps }, (_, step) => ({ x: from.x + ((to.x - from.x) * step) / steps, y: from.y + ((to.y - from.y) * step) / steps }));
    });
    // The two back corners of the head, and the sides from them to the tip.
    const head = [-1, 1].flatMap((side) => Array.from({ length: length }, (_, step) => {
      const [back, across] = [-step - 1, (side * (step + 1) * width) / 2 / length];
      return { x: x + back * Math.cos(angle) - across * Math.sin(angle), y: y + back * Math.sin(angle) + across * Math.cos(angle) };
    }));
    return { line, head, start: points[0], tip: { x, y }, isLoop: points.length > 2 };
  });
  let meets = 0;
  arrows.forEach((one, index) => {
    if (!one.isLoop) return;
    const dotOf = (point: Point) => [...dots.values()].find((dot) => near(dot, point) < 8)!;
    arrows.forEach((other, at) => {
      if (at === index) return;
      const [starts, ends] = [dotOf(one.start) === dotOf(other.start), dotOf(one.tip) === dotOf(other.tip)];
      if (other.isLoop && (starts || ends)) return;
      if (starts || ends || dotOf(one.start) === dotOf(other.tip) || dotOf(one.tip) === dotOf(other.start)) meets += 1;
      const along = one.line.filter((point) => other.line.some((place) => near(point, place) < 2)).length;
      if (along > 8) throw new Error(`message ${index} lies on message ${at} for ${along} px`);
      for (const [{ head }, { line }] of [[one, other], [other, one]]) {
        if (head.some((point) => line.some((place) => near(point, place) < 1.2))) throw new Error(`a head of message ${index} or ${at} is on the line of the other`);
      }
    });
  });
  // The labels stand clear of the vertical lines of the loops.
  const { lanes, rows, rowOf, labels, shapes } = layoutSequence(model, measurer, TOKENS, DEFAULT_SEQUENCE_OPTIONS, true);
  model.messages.forEach(({ ends: [source, target] }, index) => {
    if (shapes[index] !== "loop") return;
    const x = lanes[model.events[source].lifeline] + labels[index].room[0] + TOKENS.sequence.loopW;
    const place = labelSpan(model, lanes, TOKENS, model.messages[index], labels[index]);
    const cut = arrows.findIndex(({ line }) => line.some((point) => point.x > place.left && point.x < place.right && Math.abs(point.y - labels[index].middle) < 4));
    if (cut >= 0) throw new Error(`message ${cut} cuts the label of ${index}, beside its loop`);
    model.messages.forEach((message, other) => {
      const label = labels[other];
      if (shapes[other] === "loop" || label.lines.length === 0) return;
      const { left, right } = labelSpan(model, lanes, TOKENS, message, label);
      const line = rows[rowOf[message.ends[label.place === "below-target" ? 1 : 0]]!];
      const isAbove = label.place === "middle" || label.place === "above-source";
      const middle = line + (isAbove ? -1 : 1) * (label.lift + 10);
      if (x > left && x < right && middle > rows[rowOf[source]!] && middle < rows[rowOf[target]!]) throw new Error(`message ${index} cuts the label of ${other}`);
      // Its own label, against the lines and the labels of the others.
      const own = labelSpan(model, lanes, TOKENS, model.messages[index], labels[index]);
      if (own.left < right && left < own.right && Math.abs(labels[index].middle - middle) < 10) throw new Error(`the labels of ${index} and ${other} cover each other`);
    });
  });
  return meets;
}

describe("The order that a Sequence View says", () => {
  it.each(FIXTURES)("is that of the model: %s", (name) => {
    const model = buildSequence(fixture(`sequence/${name}`));
    const { ordered, free } = compare(model);
    expect(ordered + free).toBeGreaterThan(5);
    compare(model, { names: "all" });
    for (const { key } of model.phases) compare(model, { closed: [key] });
    for (const { key } of model.lifelines) compare(model, { isolated: key });
  });

  it("is that of the model in tangled ones, whole or in part", () => {
    const seen = { ordered: 0, free: 0, crossed: 0 };
    for (let seed = 1; seed <= 150; seed += 1) {
      const model = tangled(seed);
      const roll = dice(seed + 1000);
      try {
        for (const view of [{}, { closed: model.phases.filter(() => roll(2) === 0).map(({ key }) => key) }, { isolated: `l${roll(model.lifelines.length)}` }]) {
          const { ordered, free, crossed } = compare(model, view);
          seen.crossed += crossed;
          seen.ordered += ordered;
          seen.free += free;
        }
      } catch (error) {
        throw new Error(`model ${seed}: ${error instanceof Error ? error.message : error}`);
      }
    }
    // Enough of both, so that neither "always" nor "never" passes.
    expect(seen.ordered).toBeGreaterThan(5000);
    expect(seen.free).toBeGreaterThan(5000);
    expect(seen.crossed).toBeGreaterThan(100);
  });

  it("keeps the names off the solid lines", () => {
    for (let seed = 1; seed <= 400; seed += 1) for (const names of ["telling", "all"] as const) expectClearNames(tangled(seed), { names });
  });

  it("draws a message to oneself inside another one beside it", () => {
    let together = 0;
    for (let seed = 1; seed <= 400; seed += 1) together += expectClearLoops(nested(seed), {});
    expect(together).toBeGreaterThan(200);
  });

  it("keeps a message to oneself off the others at its events", () => {
    let meets = 0;
    for (let seed = 1; seed <= 150; seed += 1) {
      const model = shared(seed);
      try {
        compare(model);
        meets += expectClearMessages(model);
      } catch (error) {
        throw new Error(`model ${seed}: ${error instanceof Error ? error.message : error}`);
      }
    }
    expect(meets).toBeGreaterThan(200);
  });

  it("names what a contradiction goes through, also when none of it is an event", () => {
    const input = structuredClone(fixture("sequence/phases"));
    const { nodes, scene } = input.product.projection as Extract<ViewInput["product"]["projection"], { kind: "sequence-view" }>;
    const [first, second] = scene.phases.map(({ node }) => node);
    input.product.completeness = { status: "incomplete", reasons: [{ code: "sequence-ordering-cycle", elements: [first, second] }] };
    const [notice] = buildSequence(input).frame.warnings.map((line) => line.map(({ text }) => text).join(""));
    const [one, other] = [first, second].map((node) => nodes[node].name);
    expect(notice).toBe(`The order contradicts itself: ${one} → ${other} → ${one}.`);
  });

  it("shows two events in order with a free one between them", () => {
    const model = buildSequence(fixture("sequence/free-event-between"));
    const [first, between, last] = ["valveOpened", "pressureRead", "flowSettled"].map((name) => model.events.findIndex((event) => event.name === name));
    const rowOf = (event: number) => model.rows.findIndex(({ events }) => events.includes(event));
    expect([rowOf(first) < rowOf(between), rowOf(between) < rowOf(last)]).toEqual([true, true]);
    const { leads } = readOrder(draw(model).svg);
    const key = (event: number) => model.events[event].key;
    expect(leads(key(first), key(last))).toBe(true);
    expect([leads(key(first), key(between)), leads(key(between), key(last))]).toEqual([false, false]);
  });

  it("says how to read it, inside the image", () => {
    const { svg } = draw(buildSequence(fixture("sequence/alarm-call")));
    expect(svg).toContain("The order is set when solid lines and arrows lead from one event to the other");
    expect(svg).toContain("When none do, either may come first");
    expect(svg).not.toContain("Red:");
    expect(draw(buildSequence(fixture("sequence/contradiction"))).svg).toContain("Red: the model orders these events in a circle");
  });

  it("marks every event against a chosen one, with a legend and all the names", () => {
    for (const name of FIXTURES) {
      const model = buildSequence(fixture(`sequence/${name}`));
      const order = orderOf(model);
      const drawn = model.rows.flatMap(({ events }) => events);
      for (const chosen of drawn) {
        const { svg } = draw(model, { event: model.events[chosen].key });
        const marked = (standing: string) => groups(svg, `vr-${standing}`).map((group) => group.match(/data-event="([^"]*)"/)![1]).sort();
        const keys = (events: number[]) => events.map((event) => model.events[event].key).sort();
        expect(marked("chosen")).toEqual(keys([chosen]));
        expect(marked("before")).toEqual(keys(drawn.filter((event) => order.precedes(event, chosen))));
        expect(marked("after")).toEqual(keys(drawn.filter((event) => order.precedes(chosen, event))));
        expect(marked("free")).toEqual(keys(drawn.filter((event) => event !== chosen && !order.precedes(event, chosen) && !order.precedes(chosen, event))));
        for (const text of ["always before it", "always after it", "free: before or after it"]) expect(svg).toContain(text);
      }
    }
  });

  it("marks every event against a chosen message, with its line, a legend and all the names", () => {
    for (const name of FIXTURES) {
      const model = buildSequence(fixture(`sequence/${name}`));
      const order = orderOf(model);
      const drawn = model.rows.flatMap(({ events }) => events);
      model.messages.forEach(({ key, name: label, ends: [source, target] }, index) => {
        const { svg } = draw(model, { message: key });
        const marked = (standing: string) => groups(svg, `vr-event vr-${standing}`).map((group) => group.match(/data-event="([^"]*)"/)![1]).sort();
        const keys = (events: number[]) => events.map((event) => model.events[event].key).sort();
        const others = drawn.filter((event) => event !== source && event !== target);
        const isFree = (one: number, other: number) => !order.precedes(one, other) && !order.precedes(other, one);
        expect(marked("chosen")).toEqual(keys([source, target]));
        expect(marked("before")).toEqual(keys(others.filter((event) => order.precedes(event, source))));
        expect(marked("after")).toEqual(keys(others.filter((event) => order.precedes(target, event))));
        const { before, after, free } = orderAroundMessage(model, index);
        expect(free).toEqual(model.events.flatMap((_, event) => (others.includes(event) && (isFree(event, source) || isFree(event, target)) ? [event] : [])));
        expect(new Set([...before, ...after, ...free]).size, "no event has two marks").toBe(before.length + after.length + free.length);
        expect(groups(svg, "vr-message vr-chosen")).toHaveLength(1);
        for (const text of [label, "always before it", "always after it", "free: before or after it"]) expect(svg).toContain(text);
      });
    }
  });

  it("ends every line outside the ring of what is chosen", () => {
    for (const name of FIXTURES) {
      const model = buildSequence(fixture(`sequence/${name}`));
      for (const view of [...model.events.map(({ key }) => ({ event: key })), ...model.messages.map(({ key }) => ({ message: key }))]) {
        const { svg } = draw(model, view);
        const rings = groups(svg, "vr-event vr-chosen").map((group) => numbers(group.match(/cx="[^"]+" cy="[^"]+"/)![0]));
        const arrows = [...groups(svg, "vr-message"), ...groups(svg, "vr-succession"), ...groups(svg, "vr-order-across")].filter((group) => !group.includes("vr-message-label") && !group.includes("vr-contradicted"));
        for (const group of arrows) {
          const start = trace(group.match(/ d="([^"]+)"/)![1])[0][0];
          const [x, y] = numbers(group.match(/translate\(([^)]+)\)/)![1]);
          for (const [cx, cy] of rings) for (const end of [start, { x, y }]) expect(Math.hypot(end.x - cx, end.y - cy)).toBeGreaterThan(TOKENS.sequence.chosenRing + 0.7);
        }
      }
    }
  });

  it("marks the same around an event when a phase is closed", () => {
    const model = buildSequence(fixture("sequence/phases"));
    const closed = [model.phases[1].key];
    const part = focusSequence(model, { closed, isolated: null });
    part.events.forEach(({ key }, event) => {
      const whole = orderAround(model, model.events.findIndex((other) => other.key === key));
      const keys = (of: SequenceModel, events: number[]) => events.map((index) => of.events[index].key).filter((other) => part.events.some((kept) => kept.key === other)).sort();
      const { before, after, free } = orderAround(part, event);
      expect([before, after, free].map((events) => keys(part, events))).toEqual([whole.before, whole.after, whole.free].map((events) => keys(model, events)));
    });
  });

  it("is worked out in a moment for a thousand events with a phase closed", () => {
    const small = buildSequence(fixture("sequence/phases"));
    const count = 1200;
    const base = small.events[0];
    const model: SequenceModel = {
      ...small,
      messages: [], successions: [], contradictions: [],
      events: Array.from({ length: count }, (_, index) => ({ ...base, key: `e${index}`, follows: index === 0 ? [] : [index - 1] })),
      phases: [0, 1].map((index) => ({ ...small.phases[0], key: `p${index}`, owner: null, follows: [], closed: null })),
      rows: Array.from({ length: count }, (_, index) => ({ events: [index], phase: index < 10 ? 0 : 1 })),
    };
    const start = performance.now();
    const part = focusSequence(model, { closed: ["p0"], isolated: null });
    expect(part.events.slice(1).every(({ follows }, index) => follows.length === 1 && follows[0] === index)).toBe(true);
    expect(performance.now() - start).toBeLessThan(5000);
  });

  it("draws nothing about an event the view does not have", () => {
    const model = buildSequence(fixture("sequence/alarm-call"));
    for (const view of [{ event: "elsewhere" }, { message: "elsewhere" }]) expect(draw(model, view).svg).toBe(draw(model).svg);
  });
});
