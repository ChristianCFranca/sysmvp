// The drawing of a Sequence View. The notation is that of SysML v2 8.2.3.9 and Tables 14 and 34: a
// part's box, its ports on the lower side, dashed lifelines, events as dots, messages as solid
// lines with a hollow notched head and successions as dashed ones with an open head. The solid parts
// of a lifeline, the lines beside it, the phase bands, the marks around a chosen event and the red
// of a contradiction are SysMVP's own (docs/spec-interpretations.md).
import type { PlacedScene, Point } from "../geometry.ts";
import { paintFrame } from "../paint/frame.ts";
import { attrs, n, textLine } from "../paint/svg.ts";
import type { PaintContext } from "../registry.ts";
import type { TextLine } from "../scene.ts";
import { run } from "../scene.ts";
import type { TextMeasurer } from "../text.ts";
import { themeTokens, TOKENS, type Palette, type ThemeName, type Tokens } from "../tokens.ts";
import { crossings, type SolidLine } from "./crossings.ts";
import { focusSequence, orderAround, orderAroundMessage } from "./focus.ts";
import { bendOf, DEFAULT_SEQUENCE_OPTIONS, labelSpan, layoutSequence, PHASE_ARROW_REACH, phaseTitle, portLine, type LifelineHead, type MessageLabel, type PhaseBar, type SequenceLayout, type SequenceOptions } from "./layout.ts";
import { LOOP_SLANT } from "./loops.ts";
import type { SequenceModel } from "./model.ts";

interface Pen {
  model: SequenceModel;
  layout: SequenceLayout;
  context: PaintContext;
  s: Tokens["sequence"];
  colors: Tokens["themes"][ThemeName]["sequence"];
  /** Text colours by role. */
  palette: Palette;
}

type Arrow = { tip: Point; angle: number };

const at = ({ tip, angle }: Arrow) => `translate(${n(tip.x)} ${n(tip.y)}) rotate(${n(angle)})`;
const path = (values: Record<string, string | number | undefined>) => `<path ${attrs({ fill: "none", ...values })}/>`;

/** Text over a line, which it hides around itself. */
function halo(text: string, ground: string, pen: Pen): string {
  return text && `<g ${attrs({ "paint-order": "stroke", stroke: ground, "stroke-width": pen.s.halo, "stroke-linejoin": "round" })}>${text}</g>`;
}

function group(kind: string, node: number | null, parts: readonly string[], extra: Record<string, string | number | undefined> = {}): string {
  return `<g ${attrs({ class: kind, "data-node": node ?? undefined, ...extra })}>${parts.filter(Boolean).join("")}</g>`;
}

/**
 * What may move along its line, between `low` and `high`, to stay in sight when the reader scrolls
 * sideways.
 */
function slides(parts: readonly string[], left: number, right: number, low: number, high: number): string {
  return group("vr-slides", null, parts, { "data-span": [left, right, low, high].map(n).join(" ") });
}

/** Text that starts, ends or is centred at `x`. The measured width keeps it there in any viewer. */
function textAt(line: TextLine, x: number, baseline: number, pen: Pen, anchor: "start" | "middle" | "end" = "start", palette = pen.palette): string {
  const start = anchor === "end" ? x - pen.context.measure.lineWidth(line) : x;
  return textLine(line, start, baseline, pen.context, palette, anchor === "middle" ? "middle" : "start");
}

/** What is under a row. */
function groundOf(pen: Pen, event: number): string {
  const row = pen.layout.rowOf[event];
  return row !== undefined && pen.model.rows[row].phase !== null ? pen.colors.phaseFill : pen.context.theme.canvas;
}

function pointOf(pen: Pen, event: number): Point | undefined {
  const row = pen.layout.rowOf[event];
  return row === undefined ? undefined : { x: pen.layout.lanes[pen.model.events[event].lifeline], y: pen.layout.rows[row] };
}

function direction(from: Point, to: Point): { x: number; y: number; angle: number } {
  const [x, y] = [to.x - from.x, to.y - from.y];
  const length = Math.hypot(x, y) || 1;
  return { x: x / length, y: y / length, angle: (Math.atan2(y, x) * 180) / Math.PI };
}

function dashedLine(pen: Pen, lifeline: number, top: number, bottom: number): string {
  return path({ class: "vr-lifeline", d: `M${n(pen.layout.lanes[lifeline])},${n(top)} V${n(bottom)}`, stroke: pen.colors.lifeline, "stroke-width": pen.s.lifelineStroke, "stroke-dasharray": pen.s.lifelineDash });
}

/** The boxes of the parts with their ports, from the top of the drawing. */
function drawHead(pen: Pen, head: LifelineHead): string {
  const { model, layout, s } = pen;
  const usage = pen.context.theme.usage;
  const box = (x: number, y: number, width: number, height: number, radius: number) =>
    `<rect ${attrs({ x, y, width, height, rx: radius, fill: usage.fill, stroke: usage.stroke, "stroke-width": pen.context.tokens.stroke.usage })}/>`;
  const { node, keyword, name, type } = model.lifelines[head.lifeline];
  const left = layout.lanes[head.lifeline] - head.left;
  const right = layout.lanes[head.ports[head.ports.length - 1] ?? head.lifeline] + head.right;
  const middle = (left + right) / 2;
  const line = (text: string, role: "keyword" | "name" | "type", y: number) => (text ? textAt([run(text, role)], middle, y, pen, "middle") : "");
  const parts = [group("vr-node", node, [
    box(left, 0, right - left, layout.headHeight, pen.context.tokens.radius.usage),
    line(`«${keyword}»`, "keyword", 15),
    line(name, "name", 31),
    line(type, "type", 47),
  ])];
  for (const port of head.ports) {
    const x = layout.lanes[port];
    parts.push(group("vr-port", model.lifelines[port].node, [
      box(x - s.portSize / 2, layout.headHeight - s.portSize / 2, s.portSize, s.portSize, s.portRadius),
      halo(textAt(portLine(model, port), x + 12, layout.headHeight + 14, pen), pen.context.theme.canvas, pen),
    ]));
  }
  return parts.join("");
}

function phaseArea(pen: Pen, bar: PhaseBar): string {
  if (pen.model.phases[bar.phase].closed) return "";
  return `<rect ${attrs({ x: bar.left, y: bar.top, width: bar.right - bar.left, height: bar.bottom - bar.top, rx: pen.s.phaseRadius, fill: pen.colors.phaseFill, stroke: pen.colors.phaseStroke })}/>`;
}

/** The title opens and closes the phase, and the name in it opens its declaration. */
function drawPhaseTitle(pen: Pen, bar: PhaseBar): string {
  const { s, colors, layout, model } = pen;
  const { node, key, closed } = model.phases[bar.phase];
  const usage = pen.context.theme.usage;
  const height = closed ? s.phaseClosedH : bar.namesLifelines ? s.phaseTitleWithNamesH : s.phaseTitleH;
  const middle = bar.top + (closed ? height / 2 : s.phaseTitleH / 2);
  const colours = closed ? { fill: usage.fill, stroke: usage.stroke } : { fill: colors.phaseTitleFill, stroke: colors.phaseStroke };
  const [keyword, name, ...held] = phaseTitle(model.phases[bar.phase]);
  const start = bar.left + 26;
  const widthOf = (line: TextLine) => pen.context.measure.lineWidth(line);
  const nameAt = start + widthOf([keyword]);
  const baseline = middle + 4;
  const again = layout.lanes.map((lane, index) => textAt([run(model.lifelines[index].name, "event")], lane, bar.top + 28, pen, "middle", { event: colors.orderText }));
  return group("vr-phase", null, [
    `<rect ${attrs({ x: bar.left, y: bar.top, width: bar.right - bar.left, height, rx: s.phaseRadius, ...colours })}/>`,
    slides([
      path({ d: closed ? "M0,-4 L5,0 L0,4" : "M-1.5,-2.5 L2.5,2.5 L6.5,-2.5", transform: `translate(${n(bar.left + 11)} ${n(middle)})`, stroke: usage.keyword, "stroke-width": s.chevronStroke, "stroke-linecap": "round", "stroke-linejoin": "round" }),
      textAt([keyword], start, baseline, pen),
      group("vr-node", node, [textAt([name], nameAt, baseline, pen)]),
      held.length > 0 ? textAt(held, nameAt + widthOf([name]) + 8, baseline, pen, "start", { event: colors.orderText }) : "",
    ], bar.left + 8, start + widthOf([keyword, name, ...held]) + 8, bar.left + 8, bar.right - 10),
    ...(bar.namesLifelines ? again : []),
  ], { "data-phase": key });
}

/** A line of the order. */
interface OrderStroke extends SolidLine {
  className: string;
  ground: string;
  d: string;
  /** The part that hides the messages under it. */
  upright: string;
  /** The head, on a line between two phases. */
  arrow?: Arrow;
}

/** The order on the lifelines: solid between neighbours where the model sets it, and beside the
 * lifeline round the events it leaves out. Elsewhere the dashes of the lifeline stay
 * (`sq-lifeline`, 8.2.3.9). */
function lifelineOrder(pen: Pen): OrderStroke[] {
  const { layout } = pen;
  const heightOf = (event: number) => layout.rows[layout.rowOf[event]!];
  const straight = layout.lines.straight.map(([earlier, later]): OrderStroke => {
    const x = layout.lanes[pen.model.events[earlier].lifeline];
    const ends = [{ x, y: heightOf(earlier) }, { x, y: heightOf(later) }];
    const d = `M${n(x)},${n(ends[0].y)} V${n(ends[1].y)}`;
    return { className: "vr-order", ground: groundOf(pen, earlier), d, upright: d, strokes: [ends], ends };
  });
  const beside = layout.lines.bypasses.map(({ lifeline, side, offset, sources, targets }): OrderStroke => {
    const lane = layout.lanes[lifeline];
    const x = lane + side * offset;
    const first = heightOf(sources[0]);
    const last = heightOf(targets[targets.length - 1]);
    // A bypass goes past one event at least, so what joins it has joined before anything leaves.
    const turn = Math.min(BYPASS_TURN, (last - first) / 3);
    const upright = `M${n(x)},${n(first + turn)} V${n(last - turn)}`;
    const curves = [
      ...sources.map(heightOf).map((y) => [{ x: lane, y }, { x, y: y + turn }]),
      ...targets.map(heightOf).map((y) => [{ x, y: y - turn }, { x: lane, y }]),
    ].map(([from, to]) => [from, { x: from.x, y: from.y + turn * 0.7 }, { x: to.x, y: from.y + turn * 0.3 }, to]);
    return {
      className: "vr-order vr-bypass",
      ground: groundOf(pen, sources[0]),
      d: [upright, ...curves.map(([from, one, other, to]) => `M${n(from.x)},${n(from.y)} C${n(one.x)},${n(one.y)} ${n(other.x)},${n(other.y)} ${n(to.x)},${n(to.y)}`)].join(" "),
      upright,
      strokes: [[{ x, y: first + turn }, { x, y: last - turn }], // Each a little into the upright, which it runs on in.
        ...curves.map((controls, index) => (index < sources.length
          ? [...pointsOn(controls), { x, y: controls[3].y + turn / 2 }]
          : [{ x, y: controls[0].y - turn / 2 }, ...pointsOn(controls)]))],
      ends: [...sources, ...targets].map((event) => ({ x: lane, y: heightOf(event) })),
    };
  });
  return [...straight, ...beside];
}

const BYPASS_TURN = 13;

/** Points on a cubic curve. */
function pointsOn(controls: readonly Point[]): Point[] {
  const mix = (at: number, axis: "x" | "y") => [1, 3, 3, 1].reduce((sum, times, index) => sum + times * (1 - at) ** (3 - index) * at ** index * controls[index][axis], 0);
  return Array.from({ length: 17 }, (_, step) => ({ x: mix(step / 16, "x"), y: mix(step / 16, "y") }));
}

/** From phase to phase, when everything in one comes before everything in the other. */
function phaseOrder(pen: Pen): OrderStroke[] {
  const { layout, model, s } = pen;
  return layout.lines.phases.flatMap(({ earlier, later, track }): OrderStroke[] => {
    const from = [...layout.bars].reverse().find(({ phase }) => phase === earlier);
    const to = layout.bars.find(({ phase }) => phase === later);
    if (!from || !to) return [];
    // Closed phases are only as wide as what they hold: one may start past the end of the other.
    const shared = Math.max(from.left, to.left) + 16;
    const start = shared < from.right - 8 ? shared : from.left + 16;
    const tip = track === null ? { x: shared < to.right - 8 ? shared : to.left + 16, y: to.top - 2 } : { x: to.left - 2, y: to.top + s.phaseTitleH / 2 };
    const middle = (from.bottom + to.top) / 2 - 3;
    const margin = layout.margin - s.phaseInset - 8 - PHASE_ARROW_REACH - s.phaseArrowTrackW * (track ?? 0);
    const points = track === null
      ? [{ x: start, y: from.bottom }, ...(start === tip.x ? [] : [{ x: start, y: middle }, { x: tip.x, y: middle }]), tip]
      : [{ x: from.left, y: from.bottom - 8 }, { x: margin, y: from.bottom - 8 }, { x: margin, y: tip.y }, tip];
    const d = through(points);
    return [{
      className: "vr-order",
      ground: model.phases[earlier].owner === null ? pen.context.theme.canvas : pen.colors.phaseFill,
      d,
      upright: d,
      strokes: [points],
      ends: [points[0], tip],
      arrow: { tip, angle: track === null ? 90 : 0 },
    }];
  });
}

const through = (points: readonly Point[]) => points.map(({ x, y }, index) => `${index === 0 ? "M" : "L"}${n(x)},${n(y)}`).join(" ");

/** The order as it is drawn, under the titles of the phases and over them. */
function orderLayers(pen: Pen): { under: string[]; over: string[] } {
  const { colors, s } = pen;
  const stroke = { stroke: colors.order, "stroke-width": s.orderStroke, "stroke-linecap": "round", "stroke-linejoin": "round" };
  const hide = (d: string, ground: string) => path({ d, stroke: ground, "stroke-width": s.orderHalo });
  const onLifelines = lifelineOrder(pen);
  const lines = [...onLifelines, ...phaseOrder(pen)];
  const isPhase = (line: number) => line >= onLifelines.length;
  const passes = crossings(lines).map(({ over, under, part }) => ({
    phases: isPhase(over) || isPhase(under),
    drawing: group("vr-pass", null, [hide(through(part), lines[over].ground), path({ d: through(part), ...stroke, "stroke-linecap": "butt" })]),
  }));
  return {
    under: [
      // The halo stops the messages that pass, so that the solid line reads as one. They pass only
      // the upright part: round a turn, the halo would cut the head of the message that arrives
      // there. Every halo is under every line: one bypass does not cut another.
      ...onLifelines.map(({ upright, ground }) => hide(upright, ground)),
      ...onLifelines.map(({ className, d }) => path({ class: className, d, ...stroke })),
      ...passes.filter(({ phases }) => !phases).map(({ drawing }) => drawing),
    ],
    over: [
      ...lines.slice(onLifelines.length).map(({ d }) => group("vr-phase-order", null, [path({ d, ...stroke })])),
      ...passes.filter(({ phases }) => phases).map(({ drawing }) => drawing),
      // The gap where one line passes over another would cut a head that is near.
      ...lines.flatMap(({ arrow }) => (arrow ? [group("vr-phase-head", null, [path({ d: "M-6,-5 L0,0 L-6,5", transform: at(arrow), ...stroke })])] : [])),
    ],
  };
}

/** A dashed line with an open head from one event to another, clear of the dots of the others. */
function dashedArrow(pen: Pen, from: Point, to: Point, color: string, gap = { start: pen.s.eventGap, end: pen.s.eventGap }): string[] {
  const { s } = pen;
  const { line, arrow } = clearOfEvents(pen, from, to, { ...gap, head: 0 });
  const stroke = { stroke: color, "stroke-width": s.successionStroke };
  return [
    path({ d: line, ...stroke, "stroke-dasharray": s.successionDash }),
    path({ d: "M-8,-4.2 L0,0 L-8,4.2", transform: at(arrow), ...stroke }),
  ];
}

const gapsAt = (pen: Pen, [source, target]: readonly number[]) => ({ start: gapAt(pen, source, pen.s.eventGap), end: gapAt(pen, target, pen.s.eventGap) });

/** Straight, or bent as little as it takes: over the dot of another event, the line would seem to
 * stop there. It leaves `start` and `end` free at the two dots, and `head` for what its head draws. */
function clearOfEvents(pen: Pen, from: Point, to: Point, gap: { start: number; end: number; head: number }): { line: string; arrow: Arrow } {
  const same = (one: Point, other: Point) => one.x === other.x && one.y === other.y;
  const others = pen.model.events.flatMap((_, event) => pointOf(pen, event) ?? []).filter((point) => !same(point, from) && !same(point, to));
  const unit = direction(from, to);
  const start = { x: from.x + unit.x * gap.start, y: from.y + unit.y * gap.start };
  const bend = (bulge: number) => {
    const pull = { x: (from.x + to.x) / 2 - unit.y * bulge * 2, y: (from.y + to.y) / 2 + unit.x * bulge * 2 };
    const end = direction(pull, to);
    const tip = { x: to.x - end.x * gap.end, y: to.y - end.y * gap.end };
    const stop = { x: tip.x - end.x * gap.head, y: tip.y - end.y * gap.head };
    const on = (at: number, axis: "x" | "y") => (1 - at) ** 2 * start[axis] + 2 * at * (1 - at) * pull[axis] + at ** 2 * tip[axis];
    const count = bulge === 0 ? 1 : 40;
    const steps = Array.from({ length: count + 1 }, (_, step) => ({ x: on(step / count, "x"), y: on(step / count, "y") }));
    const clearance = Math.min(Number.POSITIVE_INFINITY, ...others.flatMap((point) => steps.slice(1).map((step, index) => distance(point, steps[index], step))));
    const line = `M${n(start.x)},${n(start.y)} ${bulge === 0 ? "L" : `Q${n(pull.x)},${n(pull.y)} `}${n(stop.x)},${n(stop.y)}`;
    return { clearance, line, arrow: { tip, angle: end.angle } };
  };
  let best = bend(0);
  for (const bulge of [10, -10, 18, -18, 28, -28, 40, -40, 55, -55]) {
    if (best.clearance >= pen.s.eventClearance) break;
    const next = bend(bulge);
    if (next.clearance > best.clearance) best = next;
  }
  return best;
}

/** From a point to the segment between two others. */
function distance(point: Point, from: Point, to: Point): number {
  const [x, y] = [to.x - from.x, to.y - from.y];
  const along = Math.max(0, Math.min(1, ((point.x - from.x) * x + (point.y - from.y) * y) / (x * x + y * y || 1)));
  return Math.hypot(from.x + along * x - point.x, from.y + along * y - point.y);
}

function contradictionOf(model: SequenceModel, index: number) {
  return model.contradictions.find(({ closing }) => closing?.kind === "succession" && closing.succession === index);
}

/**
 * The successions that the lifelines do not already show: those between two lifelines, and one that
 * contradicts the order of its own lifeline.
 */
function drawSuccession(pen: Pen, index: number): string {
  const { model, layout, s, colors } = pen;
  const { ends, source } = model.successions[index];
  const [from, to] = ends.map((event) => pointOf(pen, event));
  if (!from || !to) return "";
  const conflict = contradictionOf(model, index);
  const color = conflict ? colors.contradiction : colors.order;
  const parts = (() => {
    if (from.x !== to.x) return dashedArrow(pen, from, to, color, gapsAt(pen, ends));
    if (!conflict) return [];
    const bend = bendOf(model, layout.names, layout.lines, conflict.events, ends[0]);
    const far = from.x + bend / 0.75;
    const tip = { x: to.x + Math.sign(bend) * 5, y: to.y + 6 };
    const stroke = { stroke: color, "stroke-width": s.successionStroke };
    return [
      path({ d: `M${n(from.x)},${n(from.y)} C${n(far)},${n(from.y)} ${n(far)},${n(to.y + 26)} ${n(tip.x)},${n(tip.y)}`, ...stroke, "stroke-dasharray": s.successionDash }),
      path({ d: "M-8,-4.2 L0,0 L-8,4.2", transform: at({ tip, angle: bend < 0 ? -38 : 218 }), ...stroke }),
    ];
  })();
  if (parts.length === 0) return "";
  return group(`vr-edge vr-succession${conflict ? " vr-contradicted" : ""}`, null, parts, { "data-declared": source ?? undefined });
}

/** How far from an event a line ends: outside the ring, if it has one. */
const gapAt = ({ layout, s }: Pen, event: number, usual: number) => (layout.ringed.has(event) ? s.chosenRing + usual - s.dot : usual);

function drawMessage(pen: Pen, index: number): string {
  const { model, layout, s, colors } = pen;
  const message = model.messages[index];
  const [source, target] = message.ends;
  const from = pointOf(pen, source);
  const to = pointOf(pen, target);
  if (!from || !to) return "";
  const contradicted = isContradicted(layout, message.ends);
  const color = contradicted ? colors.contradiction : colors.message;
  // The line stops short of a dot.
  const start = gapAt(pen, source, s.dot + 1);
  const end = gapAt(pen, target, s.dot + 2);
  const reach = s.arrow.length - s.arrow.notch;
  let line: string;
  let arrow: Arrow;
  if (layout.shapes[index] === "loop") {
    ({ line, arrow } = loopLine(from, to, layout.labels[index], s.loopW, { start, end, head: reach }));
  } else {
    ({ line, arrow } = clearOfEvents(pen, from, to, { start, end, head: reach }));
  }
  const isChosen = layout.chosenMessage === index;
  return group(`vr-edge vr-message${isChosen ? " vr-chosen" : ""}${contradicted ? " vr-contradicted" : ""}`, message.node, [
    path({ d: line, stroke: color, "stroke-width": isChosen ? s.chosenStroke : s.messageStroke }),
    messageHead(pen, arrow, color, groundOf(pen, source)),
  ]);
}

/** Out to the right, down and back. At an event that another message is at, the line is aslant. */
function loopLine(from: Point, to: Point, { room, slant }: MessageLabel, width: number, gap: { start: number; end: number; head: number }): { line: string; arrow: Arrow } {
  const down = to.y < from.y ? -1 : 1;
  const far = from.x + room[0] + width;
  const flat = { x: 1, y: 0 };
  const leave = slant[0] ? { x: from.x + LOOP_SLANT.start.x, y: from.y + down * LOOP_SLANT.start.y } : from;
  const back = slant[1] ? { x: to.x + LOOP_SLANT.end.x, y: to.y - down * LOOP_SLANT.end.y } : to;
  const out = slant[0] ? direction(from, leave) : flat;
  const into = slant[1] ? direction(to, back) : flat;
  const at = (point: Point, unit: { x: number; y: number }, by: number) => ({ x: point.x + unit.x * by, y: point.y + unit.y * by });
  const [first, tip, stop] = [at(from, out, gap.start), at(to, into, gap.end), at(to, into, gap.end + gap.head)];
  const line = [
    `M${n(first.x)},${n(first.y)}`,
    slant[0] ? `L${n(leave.x)},${n(leave.y)}` : "",
    `H${n(far)} V${n(back.y)}`,
    slant[1] ? `H${n(back.x)} L${n(stop.x)},${n(stop.y)}` : `H${n(stop.x)}`,
  ].filter(Boolean).join(" ");
  return { line, arrow: { tip, angle: direction(back === to ? { x: to.x + 1, y: to.y } : back, to).angle } };
}

function messageHead({ s }: Pen, arrow: Arrow, color: string, ground: string): string {
  const { length, width, notch } = s.arrow;
  return `<path ${attrs({ d: `M0,0 L${-length},${-width / 2} L${notch - length},0 L${-length},${width / 2} Z`, transform: at(arrow), fill: ground, stroke: color, "stroke-width": s.successionStroke, "stroke-linejoin": "round" })}/>`;
}

const isContradicted = (layout: SequenceLayout, ends: readonly number[]) => ends.every((event) => layout.contradicted.has(event));

/** `name of Item`, on one line or on two. It is over the lifelines, and its line under them. */
function drawLabel(pen: Pen, index: number): string {
  const { ends, node } = pen.model.messages[index];
  const [from, to] = ends.map((event) => pointOf(pen, event));
  if (!from || !to) return "";
  const contradicted = isContradicted(pen.layout, ends);
  const label = pen.layout.labels[index];
  const { left, right, anchor } = labelSpan(pen.model, pen.layout.lanes, pen.context.tokens, pen.model.messages[index], label);
  const below = (label.lines.length - 1) * 13;
  // The baseline of the last line.
  const base = (() => {
    switch (label.place) {
      case "middle":
      case "above-source":
        return from.y - 6 - label.lift;
      case "under-middle":
      case "below-source":
        return from.y + 16 + below + label.lift;
      case "below-target":
        return to.y + 16 + below + label.lift;
      case "beside-loop":
        return label.middle + 4 + below / 2;
    }
  })();
  const x = anchor === "start" ? left : anchor === "end" ? right : (left + right) / 2;
  const palette = contradicted ? { ...pen.palette, message: pen.colors.contradiction } : pen.palette;
  const text = label.lines.map((line, position) => textAt(line, x, base - (label.lines.length - 1 - position) * 13, pen, anchor, palette));
  if (text.length === 0) return "";
  const kept = label.place === "beside-loop" ? text.join("") : slides(text, left, right, Math.min(from.x, to.x) + 14, Math.max(from.x, to.x) - 14);
  return group(`vr-edge vr-message vr-message-label${contradicted ? " vr-contradicted" : ""}`, node, [halo(kept, groundOf(pen, ends[0]), pen)]);
}

/** An event is a dot. Against a chosen event or message, its shape says where it stands. */
function drawEvent(pen: Pen, event: number, standing: Standing | undefined): string {
  const point = pointOf(pen, event);
  if (!point) return "";
  const { node, key } = pen.model.events[event];
  const contradicted = pen.layout.contradicted.has(event);
  const label = pen.layout.names.get(event);
  const color = pen.colors.contradiction;
  const palette = contradicted ? { ...pen.palette, event: color } : pen.palette;
  return group(`vr-node vr-event${standing ? ` vr-${standing}` : ""}${contradicted ? " vr-contradicted" : ""}`, node, [
    standing ? standingMark(pen, standing, point) : `<circle ${attrs({ cx: point.x, cy: point.y, r: pen.s.dot, fill: contradicted ? color : pen.colors.dot })}/>`,
    label ? halo(textAt(label.line, point.x + label.side * (9 + label.away), point.y + 3.6 + label.drop, pen, label.side < 0 ? "end" : "start", palette), groundOf(pen, event), pen) : "",
  ], { "data-event": key });
}

/** Where an event stands against what is chosen, which has a ring. */
type Standing = "chosen" | "before" | "after" | "free";

function standingMark(pen: Pen, standing: Standing, { x, y }: Point): string {
  const { s, colors } = pen;
  const canvas = pen.context.theme.canvas;
  const circle = (r: number, fill: string, stroke?: string) => `<circle ${attrs({ cx: x, cy: y, r, fill, stroke, "stroke-width": stroke && s.successionStroke })}/>`;
  if (standing === "chosen") return circle(s.chosenRing, canvas, colors.dot) + circle(s.dot, colors.dot);
  if (standing === "free") return circle(s.freeDot, canvas, colors.event);
  // Up is earlier, down is later.
  const down = standing === "before" ? -1 : 1;
  const r = s.orderMark;
  return `<path ${attrs({ d: `M${n(x - r)},${n(y - down * r * 0.7)} H${n(x + r)} L${n(x)},${n(y + down * r)} Z`, fill: standing === "before" ? colors.order : colors.dot, stroke: canvas, "stroke-width": 1 })}/>`;
}

function standings(model: SequenceModel, { chosen, chosenMessage, ringed }: SequenceLayout): (Standing | undefined)[] {
  const marks: (Standing | undefined)[] = model.events.map(() => undefined);
  const around = chosen !== undefined ? orderAround(model, chosen) : chosenMessage !== undefined ? orderAroundMessage(model, chosenMessage) : undefined;
  if (!around) return marks;
  const { before, after, free } = around;
  for (const event of ringed) marks[event] = "chosen";
  for (const event of before) marks[event] = "before";
  for (const event of after) marks[event] = "after";
  for (const event of free) marks[event] = "free";
  return marks;
}

/** How to read the order, inside the image. It stands under the lifelines. */
function legend(pen: Pen): { width: number; height: number; svg: string } {
  const { model, layout, colors, s, context } = pen;
  if (model.rows.reduce((sum, { events }) => sum + events.length, 0) < 2) return { width: 0, height: 0, svg: "" };
  const top = layout.height + 14;
  const wide = (words: string) => context.measure.width(words, "event");
  let width = 0;
  const say = (words: string, x: number, y: number) => {
    width = Math.max(width, x + wide(words));
    return textAt([run(words, "event")], x, y + 3.5, pen);
  };
  const parts: string[] = [];
  let red = { dot: 12, words: 30 };
  if (layout.ringed.size > 0) {
    if (layout.chosenMessage !== undefined) {
      parts.push(
        standingMark(pen, "chosen", { x: 12, y: top }),
        path({ d: `M22,${n(top)} H37`, stroke: colors.message, "stroke-width": s.chosenStroke }),
        messageHead(pen, { tip: { x: 46, y: top }, angle: 0 }, colors.message, context.theme.canvas),
        say(model.messages[layout.chosenMessage].name || "This message", 54, top),
      );
    } else {
      const { name, lifeline } = model.events[layout.chosen!];
      parts.push(standingMark(pen, "chosen", { x: 12, y: top }), say(name || model.lifelines[lifeline].name, 30, top));
    }
    let x = 12;
    const next = top + LEGEND_LINE + 6;
    for (const [standing, words] of [["before", "always before it"], ["after", "always after it"], ["free", "free: before or after it"]] as const) {
      parts.push(standingMark(pen, standing, { x, y: next }), say(words, x + 12, next));
      x += 12 + wide(words) + 26;
    }
  } else {
    // An arrow with no message is dashed too, as a lifeline is: the legend shows which is which.
    const dashed = layout.lines.across.length > 0 || model.successions.some(({ ends }, index) => {
      const [from, to] = ends.map((event) => pointOf(pen, event));
      return from && to && from.x !== to.x && !contradictionOf(model, index);
    });
    const words = dashed ? 88 : 56;
    red = { dot: words / 2 - 4, words };
    if (dashed) parts.push(...dashedArrow(pen, { x: 52, y: top }, { x: 86, y: top }, colors.order));
    parts.push(
      path({ d: `M2,${n(top)} H20`, stroke: colors.order, "stroke-width": s.orderStroke, "stroke-linecap": "round" }),
      path({ d: `M27,${n(top)} H40`, stroke: colors.message, "stroke-width": s.messageStroke }),
      messageHead(pen, { tip: { x: 49, y: top }, angle: 0 }, colors.message, context.theme.canvas),
      say("The order is set when solid lines and arrows lead from one event to the other, on any lifeline.", words, top),
      path({ d: `M2,${n(top + LEGEND_LINE)} H46`, stroke: colors.lifeline, "stroke-width": s.lifelineStroke, "stroke-dasharray": s.lifelineDash }),
      say("When none do, either may come first, whatever their height.", words, top + LEGEND_LINE),
    );
  }
  let height = 14 + LEGEND_LINE + (layout.ringed.size === 0 ? 8 : 14);
  if (layout.contradicted.size > 0) {
    const y = layout.height + height + 10;
    parts.push(
      `<circle ${attrs({ cx: red.dot, cy: y, r: s.dot, fill: colors.contradiction })}/>`,
      say("Red: the model orders these events in a circle, so no run can follow all of it.", red.words, y),
    );
    height += LEGEND_LINE;
  }
  return { width, height, svg: group("vr-legend", null, parts) };
}

const LEGEND_LINE = 18;

/** The content of the frame, from its own origin: the heads, and what hangs under them. */
export function paintSequence(model: SequenceModel, layout: SequenceLayout, context: PaintContext): { heads: string; body: string; width: number; height: number } {
  const { sequence: colors, usage, port } = context.theme;
  const pen: Pen = {
    model,
    layout,
    context,
    s: context.tokens.sequence,
    colors,
    palette: { keyword: usage.keyword, name: usage.name, type: usage.type, port: port.label, portType: port.labelType, message: colors.label, messageItem: colors.item, event: colors.event, phase: usage.name },
  };
  const lines = layout.heads.flatMap((head) => [
    dashedLine(pen, head.lifeline, layout.headHeight, layout.height),
    ...head.ports.map((lifeline) => dashedLine(pen, lifeline, layout.headHeight + pen.s.portSize / 2, layout.height)),
  ]);
  const marks = standings(model, layout);
  const { width, height, svg } = legend(pen);
  const order = orderLayers(pen);
  return {
    width: Math.max(layout.width, width),
    height: layout.height + height,
    heads: layout.heads.map((head) => drawHead(pen, head)).join("\n"),
    body: [
      ...layout.bars.map((bar) => phaseArea(pen, bar)),
      ...lines,
      ...model.messages.map((_, index) => drawMessage(pen, index)),
      ...order.under,
      ...layout.bars.map((bar) => drawPhaseTitle(pen, bar)),
      // Over the halos of the solid lines and the titles, which would hide a dash or a head.
      ...model.successions.map((_, index) => drawSuccession(pen, index)),
      ...layout.lines.across.map(([earlier, later]) => group("vr-order-across", null, dashedArrow(pen, pointOf(pen, earlier)!, pointOf(pen, later)!, colors.order, gapsAt(pen, [earlier, later])))),
      ...order.over,
      ...model.messages.map((_, index) => drawLabel(pen, index)),
      ...model.events.map((_, event) => drawEvent(pen, event, marks[event])),
      svg,
    ].filter(Boolean).join("\n"),
  };
}

export interface SequenceSvgOptions {
  measure: TextMeasurer;
  theme: ThemeName;
  tokens?: Tokens;
  /** `@font-face` rules to embed, for a self-contained file. */
  fontFaceCss?: string;
  /** Leave the canvas unpainted, for an image placed on a slide or page of another colour. */
  transparent?: boolean;
  view?: SequenceOptions;
  /** For a page, where the heads do not follow the reader down. */
  repeatNames?: boolean;
}

export interface SequenceDrawing {
  width: number;
  height: number;
  svg: string;
  /** What is drawn: the model without what the reader closed or left out. */
  model: SequenceModel;
  /** Where the content starts in the drawing, and the height of the heads over it. */
  content: { left: number; top: number; heads: number };
}

/** The view inside its «view» frame. */
export function drawSequence(whole: SequenceModel, options: SequenceSvgOptions): SequenceDrawing {
  const tokens = options.tokens ?? TOKENS;
  const view = options.view ?? DEFAULT_SEQUENCE_OPTIONS;
  const model = focusSequence(whole, view);
  const { measure } = options;
  const theme = themeTokens(tokens, options.theme);
  const context: PaintContext = { tokens, measure, theme, idPrefix: "vr-" };
  const s = tokens.space;
  const { frame } = model;
  const rows = [...frame.specification, ...frame.warnings];
  const header = s.frameTabH + (rows.length > 0 ? rows.reduce((sum, line) => sum + measure.lineHeightOf(line), 0) + 2 * s.frameSpecPadY : 0) + s.frameSpecGap;
  const left = s.frameInset + s.framePad;
  const top = s.frameInset + header + s.framePad;

  const nothing = [run("No part or port with a lifeline in the exposed elements.", "frame")];
  const layout = model.lifelines.length > 0 ? layoutSequence(model, measure, tokens, view, options.repeatNames) : undefined;
  const content = layout
    ? paintSequence(model, layout, context)
    : { width: measure.lineWidth(nothing), height: measure.lineHeightOf(nothing), heads: textLine(nothing, 0, tokens.text.frame.size, context, { frame: theme.frame.muted }), body: "" };

  const frameWidth = Math.max(content.width + 2 * s.framePad, measure.lineWidth(frame.title) + 2 * s.frameTabPadX + 8, ...rows.map((line) => measure.lineWidth(line) + 2 * s.frameTabPadX));
  const width = Math.ceil(frameWidth + 2 * s.frameInset);
  const height = Math.ceil(top + content.height + s.framePad + s.frameInset);
  const placed = { width, height, frame: { x: s.frameInset, y: s.frameInset, width: width - 2 * s.frameInset, height: height - 2 * s.frameInset }, frameHeaderHeight: header, nodes: [], edges: [] } satisfies PlacedScene;
  const svg = [
    `<svg xmlns="http://www.w3.org/2000/svg" ${attrs({ width, height, viewBox: `0 0 ${width} ${height}`, "data-theme": options.theme, "data-view-kind": "sequence-view" })}>`,
    options.fontFaceCss ? `<defs><style>${options.fontFaceCss}</style></defs>` : "",
    options.transparent ? "" : `<rect class="vr-canvas" ${attrs({ width, height, fill: theme.canvas })}/>`,
    paintFrame(frame, placed, context),
    `<g transform="translate(${n(left)} ${n(top)})">`,
    content.body,
    group("vr-heads", null, [content.heads]),
    "</g>",
    "</svg>",
    "",
  ].filter((part, index, parts) => part || index === parts.length - 1).join("\n");
  return { width, height, svg, model, content: { left, top, heads: layout?.top ?? 0 } };
}
