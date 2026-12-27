// The drawing of a Sequence View. The notation is that of SysML v2 8.2.3.9 and Tables 14 and 34: a
// part's box, its ports on the lower side, dashed lifelines, events as dots, messages as solid
// lines with a hollow notched head and successions as dashed ones with an open head. The column on
// the left, the phase bands and the red of a contradiction are SysMVP's own (docs/spec-interpretations.md).
import type { PlacedScene, Point } from "../geometry.ts";
import { paintFrame } from "../paint/frame.ts";
import { attrs, n, textLine } from "../paint/svg.ts";
import type { PaintContext } from "../registry.ts";
import type { TextLine } from "../scene.ts";
import { run } from "../scene.ts";
import type { TextMeasurer } from "../text.ts";
import { themeTokens, TOKENS, type Palette, type ThemeName, type Tokens } from "../tokens.ts";
import { focusSequence } from "./focus.ts";
import { bendOf, DEFAULT_SEQUENCE_OPTIONS, labelSpan, layoutSequence, phaseTitle, portLine, type EventLabel, type LifelineHead, type PhaseBar, type SequenceLayout, type SequenceOptions } from "./layout.ts";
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

/** The column on the left: what the model orders, and what it leaves open. */
function orderColumn(pen: Pen): string[] {
  const { model, layout, s, colors } = pen;
  const x = layout.rail - 22;
  const parts = model.rows.slice(1).map((row, above) => {
    const open = row.unorderedWith.includes(above);
    return path({
      class: open ? "vr-order-open" : "vr-order-set",
      d: `M${n(x)},${n(layout.rows[above])} V${n(layout.rows[above + 1])}`,
      stroke: colors.order,
      "stroke-width": s.orderStroke,
      "stroke-dasharray": open ? s.orderOpenDash : undefined,
      "stroke-linecap": open ? "round" : undefined,
    });
  });
  parts.push(...layout.rows.map((y, row) => `<circle ${attrs({ class: "vr-tick", "data-row": row, cx: x, cy: y, r: s.tick, fill: colors.order })}/>`));
  for (const { first, last, unordered } of model.stretches) {
    const [top, bottom] = [layout.rows[first], layout.rows[last]];
    parts.push(path({ class: "vr-order-brace", d: `M${n(x - 8)},${n(top - 5)} h-5 V${n(bottom + 5)} h5`, stroke: colors.orderText }));
    const middle = (top + bottom) / 2;
    const words = unordered ? ["any", "order"] : ["order", "partly set"];
    words.forEach((word, index) => parts.push(textAt([run(word, "event")], x - 19, middle - 2 + index * 13, pen, "end", { event: colors.orderText })));
  }
  return parts;
}

/**
 * The successions that vertical order does not already show: those between two lifelines, and one
 * that contradicts the order of its own lifeline.
 */
function drawSuccession(pen: Pen, index: number): string {
  const { model, layout, s, colors } = pen;
  const { ends, source } = model.successions[index];
  const [from, to] = ends.map((event) => pointOf(pen, event));
  if (!from || !to) return "";
  const conflict = model.contradictions.find(({ closing }) => closing?.kind === "succession" && closing.succession === index);
  let line: string;
  let arrow: Arrow;
  if (from.x !== to.x) {
    const unit = direction(from, to);
    const tip = { x: to.x - unit.x * 6, y: to.y - unit.y * 6 };
    line = `M${n(from.x + unit.x * 6)},${n(from.y + unit.y * 6)} L${n(tip.x)},${n(tip.y)}`;
    arrow = { tip, angle: unit.angle };
  } else if (conflict) {
    const bend = bendOf(model, layout.names, conflict.events, ends[0]);
    const far = from.x + bend / 0.75;
    const tip = { x: to.x + Math.sign(bend) * 5, y: to.y + 6 };
    line = `M${n(from.x)},${n(from.y)} C${n(far)},${n(from.y)} ${n(far)},${n(to.y + 26)} ${n(tip.x)},${n(tip.y)}`;
    arrow = { tip, angle: bend < 0 ? -38 : 218 };
  } else return "";
  const stroke = { stroke: conflict ? colors.contradiction : colors.order, "stroke-width": s.successionStroke };
  return group(`vr-edge vr-succession${conflict ? " vr-contradicted" : ""}`, null, [
    path({ d: line, ...stroke, "stroke-dasharray": s.successionDash }),
    path({ d: "M-8,-4.2 L0,0 L-8,4.2", transform: at(arrow), ...stroke }),
  ], { "data-declared": source ?? undefined });
}

function drawMessage(pen: Pen, index: number): string {
  const { model, layout, s, colors } = pen;
  const message = model.messages[index];
  const [source, target] = message.ends;
  const from = pointOf(pen, source);
  const to = pointOf(pen, target);
  if (!from || !to) return "";
  const contradicted = layout.contradicted.has(source) && layout.contradicted.has(target);
  const color = contradicted ? colors.contradiction : colors.message;
  // The line stops short of a dot.
  const start = layout.names.has(source) ? s.dot + 1 : 0;
  const end = layout.names.has(target) ? s.dot + 2 : 0;
  const { length, width, notch } = s.arrow;
  const reach = length - notch;
  let line: string;
  let arrow: Arrow;
  if (layout.shapes[index] === "loop") {
    const tip = { x: to.x + end, y: to.y };
    line = `M${n(from.x + start)},${n(from.y)} H${n(from.x + s.loopW)} V${n(to.y)} H${n(tip.x + reach)}`;
    arrow = { tip, angle: 180 };
  } else {
    const unit = direction(from, to);
    const tip = { x: to.x - unit.x * end, y: to.y - unit.y * end };
    line = `M${n(from.x + unit.x * start)},${n(from.y + unit.y * start)} L${n(tip.x - unit.x * reach)},${n(tip.y - unit.y * reach)}`;
    arrow = { tip, angle: unit.angle };
  }
  const ground = groundOf(pen, source);
  return group(`vr-edge vr-message${contradicted ? " vr-contradicted" : ""}`, message.node, [
    path({ d: line, stroke: color, "stroke-width": s.messageStroke }),
    `<path ${attrs({ d: `M0,0 L${-length},${-width / 2} L${-reach},0 L${-length},${width / 2} Z`, transform: at(arrow), fill: ground, stroke: color, "stroke-width": s.successionStroke, "stroke-linejoin": "round" })}/>`,
    halo(drawLabel(pen, index, from, to, contradicted), ground, pen),
  ]);
}

/** `name of Item`, on one line or on two. */
function drawLabel(pen: Pen, index: number, from: Point, to: Point, contradicted: boolean): string {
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
        return (from.y + to.y) / 2 + 4 + below / 2;
    }
  })();
  const x = anchor === "start" ? left : anchor === "end" ? right : (left + right) / 2;
  const palette = contradicted ? { ...pen.palette, message: pen.colors.contradiction } : pen.palette;
  const text = label.lines.map((line, position) => textAt(line, x, base - (label.lines.length - 1 - position) * 13, pen, anchor, palette));
  if (text.length === 0 || label.place === "beside-loop") return text.join("");
  return slides(text, left, right, Math.min(from.x, to.x) + 14, Math.max(from.x, to.x) - 14);
}

function drawEvent(pen: Pen, label: EventLabel): string {
  const point = pointOf(pen, label.event);
  if (!point) return "";
  const contradicted = pen.layout.contradicted.has(label.event);
  const color = pen.colors.contradiction;
  const palette = contradicted ? { ...pen.palette, event: color } : pen.palette;
  return group(`vr-node vr-event${contradicted ? " vr-contradicted" : ""}`, pen.model.events[label.event].node, [
    `<circle ${attrs({ cx: point.x, cy: point.y, r: pen.s.dot, fill: contradicted ? color : pen.colors.dot })}/>`,
    halo(textAt(label.line, point.x + label.side * 9, point.y + 3.6 + label.drop, pen, label.side < 0 ? "end" : "start", palette), groundOf(pen, label.event), pen),
  ]);
}

/** The content of the frame, from its own origin: the heads, and what hangs under them. */
export function paintSequence(model: SequenceModel, layout: SequenceLayout, context: PaintContext): { heads: string; body: string } {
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
  return {
    heads: layout.heads.map((head) => drawHead(pen, head)).join("\n"),
    body: [
      ...layout.bars.map((bar) => phaseArea(pen, bar)),
      ...lines,
      ...layout.bars.map((bar) => drawPhaseTitle(pen, bar)),
      ...orderColumn(pen),
      ...model.successions.map((_, index) => drawSuccession(pen, index)),
      ...model.messages.map((_, index) => drawMessage(pen, index)),
      ...[...layout.names.values()].map((label) => drawEvent(pen, label)),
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
    ? { width: layout.width, height: layout.height, ...paintSequence(model, layout, context) }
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
