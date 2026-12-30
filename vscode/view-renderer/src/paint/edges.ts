// The core port and edge painters. A port is a small square on its owner's border with a
// direction arrow; an edge is an orthogonal route with rounded corners, an end glyph by style
// and its labels in pills. Modules register more styles (membership, allocation...).
import type { PlacedEdge, PlacedLabel } from "../geometry.ts";
import type { EdgePainter, PaintContext, PortPainter } from "../registry.ts";
import type { Palette } from "../tokens.ts";
import { arrowHead, arrowOnRoute, attrs, baselineOf, headStretch, n, roundedPath, shorten, textLine, type ArrowKind } from "./svg.ts";

export const corePort: PortPainter = {
  id: "port",
  size: (port, context) => {
    const size = context.tokens.space.portSize;
    const long = size + ((port.lanes ?? 1) - 1) * context.tokens.space.flowLaneGap;
    return port.side === "north" || port.side === "south" ? { width: long, height: size } : { width: size, height: long };
  },
  paint(placed, _owner, context) {
    const { box, port, side } = placed;
    const theme = context.theme;
    const parts = [
      `<rect ${attrs({ x: box.x, y: box.y, width: box.width, height: box.height, rx: context.tokens.radius.port, fill: theme.port.fill, stroke: theme.port.stroke, "stroke-width": context.tokens.stroke.port })}/>`,
    ];
    // The arrow points along the port's direction: into the owner for `in`, out of it for `out`.
    const inward = side === "west" ? { x: 1, y: 0 } : side === "east" ? { x: -1, y: 0 } : side === "north" ? { x: 0, y: 1 } : { x: 0, y: -1 };
    const sign = port.direction === "in" ? 1 : port.direction === "out" ? -1 : 0;
    const cx = box.x + box.width / 2;
    const cy = box.y + box.height / 2;
    const half = context.tokens.portArrow.length / 2;
    const wing = context.tokens.portArrow.width / 2;
    const glyph = { fill: "none", stroke: theme.port.glyph, "stroke-width": context.tokens.portArrow.stroke, "stroke-linecap": "round", "stroke-linejoin": "round" };
    if (sign === 0) {
      const d = inward.x !== 0 ? `M${n(cx - half)},${n(cy)} H${n(cx + half)}` : `M${n(cx)},${n(cy - half)} V${n(cy + half)}`;
      parts.push(`<path ${attrs({ d, ...glyph })}/>`);
    } else {
      const dx = inward.x * sign;
      const dy = inward.y * sign;
      const tip = { x: cx + dx * half, y: cy + dy * half };
      const tail = { x: cx - dx * half, y: cy - dy * half };
      const back = { x: tip.x - dx * wing, y: tip.y - dy * wing };
      const d = `M${n(tail.x)},${n(tail.y)} L${n(tip.x)},${n(tip.y)} M${n(back.x - dy * wing)},${n(back.y + dx * wing)} L${n(tip.x)},${n(tip.y)} L${n(back.x + dy * wing)},${n(back.y - dx * wing)}`;
      parts.push(`<path ${attrs({ d, ...glyph })}/>`);
    }
    if (port.label && placed.labelBox) {
      const palette = { port: theme.port.label, portType: theme.port.labelType } as Palette;
      const label = placed.labelBox;
      parts.push(textLine(port.label, label.x, baselineOf(port.label, label.y, context), context, palette));
    }
    return `<g ${attrs({ class: "vr-port", "data-id": port.id, "data-node": port.ref?.node })}>${parts.join("")}</g>`;
  },
};

/** Edge labels in pills at the places the layout gave them. */
export function paintLabels(labels: readonly PlacedLabel[], context: PaintContext, palette: Palette, pillFill: string): string {
  return labels
    .map(({ label, box }) => {
      let top = box.y + context.tokens.space.edgeLabelPadY;
      const lines = [label.line, ...(label.below ?? [])].map((line) => {
        const text = textLine(line, box.x + box.width / 2, baselineOf(line, top, context), context, palette, "middle");
        top += context.measure.lineHeightOf(line);
        return text;
      });
      return `<rect ${attrs({ x: box.x, y: box.y, width: box.width, height: box.height, rx: context.tokens.radius.pill, fill: pillFill })}/>` + lines.join("");
    })
    .join("");
}

export function edgeGroup(placed: PlacedEdge, body: string): string {
  // The ends' scene ids let a viewer light the ports or boxes an edge joins together with it.
  const { id, source, target, style, ref } = placed.edge;
  return `<g ${attrs({ class: `vr-edge vr-edge-${style}`, "data-id": id, "data-node": ref?.node, "data-source": source, "data-target": target })}>${body}</g>`;
}

interface LineStyle {
  id: string;
  dash?: (context: PaintContext) => string;
  /** The glyph at the target end. */
  head?: ArrowKind;
  /** The glyph at the source end. */
  tail?: ArrowKind;
}

/** An edge painter for a plain line with optional end glyphs. */
export function lineStyle(style: LineStyle): EdgePainter {
  return {
    id: style.id,
    glyphStretch: (context) => Math.max(0, ...[style.head, style.tail].map((kind) => (kind ? headStretch(kind, context) : 0))),
    paint(placed, context) {
      if (placed.points.length < 2) return "";
      const theme = context.theme;
      const stroke = theme.edge.stroke;
      let route = placed.points;
      const glyphs: string[] = [];
      if (style.head) {
        const head = arrowHead(route, true, style.head, context, stroke, theme.canvas);
        glyphs.push(head.svg);
        route = shorten(route, true, head.inset);
      }
      if (style.tail) {
        const tail = arrowHead(route, false, style.tail, context, stroke, theme.canvas);
        glyphs.push(tail.svg);
        route = shorten(route, false, tail.inset);
      }
      const line = `<path ${attrs({ d: roundedPath(route, context.tokens.radius.edgeCorner), fill: "none", stroke, "stroke-width": context.tokens.stroke.edge, "stroke-dasharray": style.dash?.(context), "stroke-linejoin": "round" })}/>`;
      const palette = { edgeLabel: theme.edge.label, edgeKeyword: theme.edge.keyword, verdictMet: theme.edge.met, verdictUnmet: theme.edge.unmet } as Palette;
      return edgeGroup(placed, line + glyphs.join("") + paintLabels(placed.labels, context, palette, theme.edge.labelFill));
    },
  };
}

/**
 * A flow: one line, a filled triangle near its middle along the flow, on a straight stretch clear
 * of the bends (`arrowOnRoute`). A succession flow is the same
 * with a dashed line (8.2.3.16 `flow`, `succession-flow`).
 */
function flowPainter(id: string, dash?: (context: PaintContext) => string): EdgePainter {
  return {
    id,
    // The triangle can sit on the stretch next to a box, as far from the box as from the bend.
    glyphStretch: (context) => context.tokens.space.arrowBendGap + context.tokens.arrow.filled.length,
    paint(placed, context) {
      if (placed.points.length < 2) return "";
      const theme = context.theme;
      const line = `<path ${attrs({ d: roundedPath(placed.points, context.tokens.radius.edgeCorner), fill: "none", stroke: theme.edge.stroke, "stroke-width": context.tokens.stroke.edge, "stroke-dasharray": dash?.(context), "stroke-linejoin": "round" })}/>`;
      const size = context.tokens.arrow.filled;
      const { point, direction } = arrowOnRoute(placed.points, size.length, context);
      const tip = { x: point.x + (direction.x * size.length) / 2, y: point.y + (direction.y * size.length) / 2 };
      const base = { x: point.x - (direction.x * size.length) / 2, y: point.y - (direction.y * size.length) / 2 };
      const nx = -direction.y * (size.width / 2);
      const ny = direction.x * (size.width / 2);
      const arrow = `<path ${attrs({ d: `M${n(tip.x)},${n(tip.y)} L${n(base.x + nx)},${n(base.y + ny)} L${n(base.x - nx)},${n(base.y - ny)} Z`, fill: theme.flow.arrow })}/>`;
      const palette = { edgeLabel: theme.flow.label, edgeKeyword: theme.flow.label } as Palette;
      return edgeGroup(placed, line + arrow + paintLabels(placed.labels, context, palette, theme.flow.pillFill));
    },
  };
}

export const flowStyle = flowPainter("flow");
export const successionFlowStyle = flowPainter("succession-flow", (c) => c.tokens.dash.succession);

export const CORE_EDGE_STYLES: EdgePainter[] = [
  lineStyle({ id: "relationship", head: "open" }),
  lineStyle({ id: "connection" }),
  lineStyle({ id: "binding" }),
  // 8.2.3.9 `sq-succession`, 8.2.3.17 `aflow-succession`: a dashed line with an open head.
  lineStyle({ id: "succession", head: "open", dash: (c) => c.tokens.dash.succession }),
  lineStyle({ id: "transition", head: "open" }),
  lineStyle({ id: "dependency", head: "open", dash: (c) => c.tokens.dash.dependency }),
  lineStyle({ id: "specialization", head: "hollow" }),
  flowStyle,
  successionFlowStyle,
];
