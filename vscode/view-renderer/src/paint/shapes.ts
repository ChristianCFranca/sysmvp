// The core shape painters: the SysML v2 box shapes every view uses (8.2.3 graphical notation).
// Definition: square corners. Usage: rounded corners with the accent stripe. Reference usage:
// rounded, dashed. Package: folder tab. Annotation: folded corner. A view-kind or notation module
// registers more (use case shapes, actor figure, state, pseudostates...).
import type { PlacedNode } from "../geometry.ts";
import type { MeasureContext, PaintContext, ShapeMetrics, ShapePainter } from "../registry.ts";
import type { SceneCompartment, SceneNode, TextLine } from "../scene.ts";
import { run } from "../scene.ts";
import { wrapLine } from "../text.ts";
import type { Palette, ThemeTokens } from "../tokens.ts";
import { attrs, baselineOf, n, textLine } from "./svg.ts";

type PaletteKey = "definition" | "usage" | "reference" | "package" | "note" | "unsupported";

export interface BoxStyle {
  id: string;
  palette: PaletteKey;
  radius: (context: MeasureContext) => number;
  stroke: (context: MeasureContext) => number;
  dash?: (context: MeasureContext) => string;
  accent?: boolean;
  shadow?: boolean;
}

/** Height and width of a node's header block. */
export function headerExtent(header: readonly TextLine[], context: MeasureContext): { width: number; height: number } {
  const s = context.tokens.space;
  const lines = header.reduce((sum, line) => sum + context.measure.lineHeightOf(line), 0);
  const gaps = Math.max(0, header.length - 1) * s.nodeHeaderGap;
  const width = header.reduce((max, line) => Math.max(max, context.measure.lineWidth(line)), 0);
  return { width, height: 2 * s.nodePadY + lines + gaps };
}

export function compartmentExtent(compartment: SceneCompartment, context: MeasureContext): { width: number; height: number } {
  const s = context.tokens.space;
  const title = compartment.title ? [run(compartment.title, "compartmentTitle")] : undefined;
  const lines = [...(title ? [title] : []), ...compartment.lines];
  return {
    width: lines.reduce((max, line) => Math.max(max, context.measure.lineWidth(line)), 0),
    height: 2 * s.compartmentPadY + lines.reduce((sum, line) => sum + context.measure.lineHeightOf(line), 0),
  };
}

/** Header plus compartments, the common measure of every box-like shape. */
export function measureBox(node: SceneNode, context: MeasureContext, extraWidth = 0, extraHeight = 0): ShapeMetrics {
  const s = context.tokens.space;
  const header = headerExtent(node.header, context);
  const compartments = node.compartments.map((compartment) => compartmentExtent(compartment, context));
  const contentWidth = Math.max(header.width, ...compartments.map((c) => c.width));
  const height = header.height + compartments.reduce((sum, c) => sum + c.height, 0) + extraHeight;
  return {
    width: Math.max(s.nodeMinW, contentWidth + 2 * s.nodePadX + extraWidth),
    height: Math.max(s.nodeMinH, height),
    header: { top: s.nodePadY, width: header.width, height: header.height - 2 * s.nodePadY },
    childInset: {
      top: node.children.length > 0 ? s.childGap : 0,
      right: s.childPad,
      bottom: s.childPad,
      left: s.childPad,
    },
  };
}

function paletteOf(theme: ThemeTokens, key: PaletteKey): Palette {
  return theme[key] as Palette;
}

/**
 * Header lines centred from `top`, on `centreX` or where the layout found room for them beside
 * the lines that cross the header; returns the y below the header.
 */
export function paintHeader(node: PlacedNode, top: number, context: PaintContext, palette: Palette, centreX: number): { svg: string; bottom: number } {
  const s = context.tokens.space;
  const x = node.headerCentre ?? centreX;
  let y = top + s.nodePadY;
  const parts: string[] = [];
  node.node.header.forEach((line, index) => {
    if (index > 0) y += s.nodeHeaderGap;
    parts.push(textLine(line, x, baselineOf(line, y, context), context, palette, "middle"));
    y += context.measure.lineHeightOf(line);
  });
  return { svg: parts.join(""), bottom: y + s.nodePadY };
}

/** Compartments stacked from `top`, each under a rule. */
export function paintCompartments(node: PlacedNode, top: number, context: PaintContext, left: number, right: number): string {
  const s = context.tokens.space;
  const theme = context.theme;
  const compartmentPalette = { ...theme.compartment, member: theme.compartment.text, memberType: theme.compartment.type, compartmentTitle: theme.compartment.title } as Palette;
  const parts: string[] = [];
  let y = top;
  for (const compartment of node.node.compartments) {
    parts.push(`<line ${attrs({ x1: left, y1: y, x2: right, y2: y, stroke: theme.compartment.rule, "stroke-width": context.tokens.stroke.rule })}/>`);
    y += s.compartmentPadY;
    if (compartment.title) {
      const title = [run(compartment.title, "compartmentTitle")];
      parts.push(textLine(title, (left + right) / 2, baselineOf(title, y, context), context, compartmentPalette, "middle"));
      y += context.measure.lineHeightOf(title);
    }
    for (const line of compartment.lines) {
      parts.push(textLine(line, left + s.nodePadX, baselineOf(line, y, context), context, compartmentPalette));
      y += context.measure.lineHeightOf(line);
    }
    y += s.compartmentPadY;
  }
  return parts.join("");
}

/** The `<g>` every node is wrapped in, so the webview can find and navigate it. */
export function nodeGroup(node: PlacedNode, body: string): string {
  const ref = node.node.ref?.node;
  return `<g ${attrs({ class: `vr-node vr-shape-${node.node.shape}`, "data-id": node.node.id, "data-node": ref })}>${body}</g>`;
}

export function boxPainter(style: BoxStyle): ShapePainter {
  return {
    id: style.id,
    measure: (node, context) => measureBox(node, context, style.accent ? context.tokens.space.accentW : 0),
    paint(placed, context) {
      const { box } = placed;
      const palette = paletteOf(context.theme, style.palette);
      const radius = style.radius(context);
      const parts: string[] = [];
      const shadow = style.shadow ? `url(#${context.idPrefix}shadow)` : undefined;
      parts.push(`<rect ${attrs({ x: box.x, y: box.y, width: box.width, height: box.height, rx: radius, fill: palette.fill, stroke: palette.stroke, "stroke-width": style.stroke(context), "stroke-dasharray": style.dash?.(context), filter: shadow })}/>`);
      if (style.accent) {
        const clip = `${context.idPrefix}clip-${placed.node.id}`;
        parts.push(`<clipPath id="${clip}"><rect ${attrs({ x: box.x, y: box.y, width: box.width, height: box.height, rx: radius })}/></clipPath>`);
        parts.push(`<rect ${attrs({ x: box.x, y: box.y, width: context.tokens.space.accentW, height: box.height, fill: (palette as Record<string, string>).accent, "clip-path": `url(#${clip})` })}/>`);
      }
      const accent = style.accent ? context.tokens.space.accentW : 0;
      const header = paintHeader(placed, box.y, context, palette, box.x + accent / 2 + box.width / 2);
      parts.push(header.svg);
      parts.push(paintCompartments(placed, header.bottom, context, box.x + accent, box.x + box.width));
      return nodeGroup(placed, parts.join(""));
    },
  };
}

/** The node with those of its compartment lines that `wraps` accepts wrapped to the text width. */
function wrapped(node: SceneNode, context: MeasureContext, wraps: (line: TextLine) => boolean): SceneNode {
  const width = context.tokens.space.requirementTextW;
  return {
    ...node,
    compartments: node.compartments.map((compartment) => ({
      ...compartment,
      lines: compartment.lines.flatMap((line) => (wraps(line) ? wrapLine(line, width, context.measure) : [line])),
    })),
  };
}

/** Whether a compartment line is a text to read, a documentation or a metadata value, which wraps. */
export const isProse = (line: TextLine) => line[0]?.role === "docText";

/**
 * A box shape whose compartment text wraps, so a requirement's text or a documentation keeps a
 * readable width. `wraps` says which lines may; every line does when it is left out.
 */
export function wrappingBox(base: ShapePainter, wraps: (line: TextLine) => boolean = () => true): ShapePainter {
  return {
    id: base.id,
    measure: (node, context) => base.measure(wrapped(node, context, wraps), context),
    paint: (placed, context) => base.paint({ ...placed, node: wrapped(placed.node, context, wraps) }, context),
  };
}

const packagePainter: ShapePainter = {
  id: "package",
  measure(node, context) {
    const s = context.tokens.space;
    const metrics = measureBox(node, context, 0, s.packageTabH);
    return { ...metrics, header: { ...metrics.header!, top: metrics.header!.top + s.packageTabH } };
  },
  paint(placed, context) {
    const { box } = placed;
    const s = context.tokens.space;
    const palette = context.theme.package as Palette;
    const tabWidth = Math.min(box.width * 0.6, Math.max(60, context.measure.lineWidth(placed.node.header[0] ?? []) + 2 * s.packageTabPadX));
    const stroke = context.tokens.stroke.definition;
    const body = { y: box.y + s.packageTabH, height: box.height - s.packageTabH };
    const parts = [
      `<rect ${attrs({ x: box.x, y: box.y, width: tabWidth, height: s.packageTabH + 1, rx: context.tokens.radius.package, fill: palette.tabFill, stroke: palette.stroke, "stroke-width": stroke })}/>`,
      `<rect ${attrs({ x: box.x, y: body.y, width: box.width, height: body.height, rx: context.tokens.radius.package, fill: palette.fill, stroke: palette.stroke, "stroke-width": stroke })}/>`,
    ];
    const header = paintHeader(placed, body.y, context, palette, box.x + box.width / 2);
    parts.push(header.svg);
    parts.push(paintCompartments(placed, header.bottom, context, box.x, box.x + box.width));
    return nodeGroup(placed, parts.join(""));
  },
};

const notePainter: ShapePainter = {
  id: "note",
  measure: (node, context) => measureBox(node, context, context.tokens.space.noteFold),
  paint(placed, context) {
    const { box } = placed;
    const fold = context.tokens.space.noteFold;
    const palette = context.theme.note as Palette;
    const right = box.x + box.width;
    const bottom = box.y + box.height;
    const outline = `M${n(box.x)},${n(box.y)} H${n(right - fold)} L${n(right)},${n(box.y + fold)} V${n(bottom)} H${n(box.x)} Z`;
    const corner = `M${n(right - fold)},${n(box.y)} V${n(box.y + fold)} H${n(right)}`;
    const parts = [
      `<path ${attrs({ d: outline, fill: palette.fill, stroke: palette.stroke, "stroke-width": context.tokens.stroke.definition })}/>`,
      `<path ${attrs({ d: corner, fill: "none", stroke: palette.stroke, "stroke-width": context.tokens.stroke.definition })}/>`,
    ];
    const header = paintHeader(placed, box.y, context, palette, box.x + box.width / 2);
    parts.push(header.svg, paintCompartments(placed, header.bottom, context, box.x, right));
    return nodeGroup(placed, parts.join(""));
  },
};

export const CORE_SHAPES: ShapePainter[] = [
  wrappingBox(boxPainter({ id: "definition", palette: "definition", radius: (c) => c.tokens.radius.definition, stroke: (c) => c.tokens.stroke.definition }), isProse),
  wrappingBox(boxPainter({ id: "usage", palette: "usage", radius: (c) => c.tokens.radius.usage, stroke: (c) => c.tokens.stroke.usage, accent: true, shadow: true }), isProse),
  wrappingBox(boxPainter({ id: "reference", palette: "reference", radius: (c) => c.tokens.radius.usage, stroke: (c) => c.tokens.stroke.usage, dash: (c) => c.tokens.dash.reference }), isProse),
  boxPainter({ id: "unsupported", palette: "unsupported", radius: (c) => c.tokens.radius.usage, stroke: (c) => c.tokens.stroke.usage, dash: (c) => c.tokens.dash.unsupported }),
  packagePainter,
  notePainter,
];
