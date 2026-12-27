// Connections between elements (SysML v2 8.2.3.13, Table 7), in a General View:
//
// - `connection-graphical`: a connection with two ends is a plain line, labelled with its
//   declaration (`connection-label = UsageDeclaration`: `<id> name : Type`);
// - `n-ary-connection`: one with three ends or more is a dot, labelled the same way, with a line
//   (`n-ary-segment`) to each end.
//
// A connection declared with a keyword of the model's own (`#conflict connection`) keeps the
// symbol of a connection and says the keyword in its label, as the specification's own example
// writes `«connection»`: without it, a conflict would read as any other connection.
import { keywordLine, nodeId, prefixKeywords, typeLabels } from "../generic.ts";
import type { ProductEdge, Projection } from "../input.ts";
import type { EdgeNotation, PaintContext, PortPainter, RendererModule, ShapePainter } from "../registry.ts";
import { run, type SceneNode, type TextLine } from "../scene.ts";
import { nodeGroup } from "../paint/shapes.ts";
import { attrs, baselineOf, textLine } from "../paint/svg.ts";
import type { Palette } from "../tokens.ts";

/** An edge from an n-ary connection to one of its ends. */
export const SEGMENT_EDGE_KIND = "connectorEnd";
export const DOT_SHAPE = "connection-dot";
const DOT_PORT = "connection-dot-side";

/** The lines of a connection's label: its keywords, if the model adds any, and its declaration. */
export function connectionLabelLines(projection: Projection, index: number): TextLine[] {
  const node = projection.nodes[index];
  const keywords = prefixKeywords(projection, index);
  const lines: TextLine[] = [];
  if (keywords.length > 0) lines.push([run(keywordLine(node, keywords)[0].text, "edgeKeyword")]);
  const types = typeLabels(node);
  const declaration: TextLine = [];
  if (node.shortName) declaration.push(run(`<${node.shortName}>${node.name ? " " : ""}`, "edgeKeyword"));
  if (node.name) declaration.push(run(node.name, "edgeLabel"));
  if (types.length > 0) declaration.push(run(`${declaration.length > 0 ? " " : ""}: ${types.join(", ")}`, "edgeKeyword"));
  if (declaration.length > 0) lines.push(declaration);
  return lines;
}

/** The connections `edges` draw as a dot: those with an edge to each of their ends. */
export function connectionDots(edges: readonly ProductEdge[]): Set<number> {
  return new Set(edges.filter((edge) => edge.kind === SEGMENT_EDGE_KIND).map((edge) => edge.source));
}

/** The box drafted for an n-ary connection, as the dot its segments meet in. */
export function connectionDot(draft: SceneNode, lines: TextLine[]): SceneNode {
  return {
    ...draft,
    shape: DOT_SHAPE,
    header: [],
    compartments: [],
    label: lines,
    ports: [
      { id: dotSide(draft.id, "before"), shape: DOT_PORT, side: "north", ratio: { x: 0.5, y: 0 } },
      { id: dotSide(draft.id, "after"), shape: DOT_PORT, side: "south", ratio: { x: 0.5, y: 1 } },
    ],
  };
}

const dotSide = (id: string, side: "before" | "after") => `${id}:${side}`;

/**
 * The ends of one segment, at place `position` of the `count` places around the dot. A connection
 * has no direction, so half of the places are laid out before the dot and half after it, which
 * leaves the dot between the elements it joins.
 */
export function segmentEnds(dot: number, end: string, position: number, count: number): { source: string; target: string } {
  return position < Math.floor(count / 2)
    ? { source: end, target: dotSide(nodeId(dot), "before") }
    : { source: dotSide(nodeId(dot), "after"), target: end };
}

/**
 * The places around `dot` of the boxes its connection ends at. Ends inside one box that the dot is
 * outside of, such as a package, share a place: on both sides of the dot, one of their lines would
 * have to go around the whole box. `around` gives the boxes around a node, the outermost first.
 */
export function segmentPlaces(dot: string, ends: readonly string[], around: (id: string) => readonly string[]): { position: number; count: number }[] {
  const outside = new Set(around(dot));
  const places = ends.map((end) => around(end).find((box) => !outside.has(box)) ?? end);
  const distinct = [...new Set(places)];
  return places.map((place) => ({ position: distinct.indexOf(place), count: distinct.length }));
}

const connectionLine: EdgeNotation = {
  id: "connection.line",
  appliesTo: (edge, context) => edge.kind === "connector" && context.projection.kind === "general-view",
  decorate(draft, edge, _index, context) {
    const [line, ...below] = connectionLabelLines(context.projection, edge.origin);
    return { ...draft, style: "connection", labels: line ? [below.length > 0 ? { line, below } : { line }] : [] };
  },
};

const connectionSegment: EdgeNotation = {
  id: "connection.segment",
  appliesTo: (edge) => edge.kind === SEGMENT_EDGE_KIND,
  decorate: (draft) => ({ ...draft, style: "connection", labels: [] }),
};

const dotPainter: ShapePainter = {
  id: DOT_SHAPE,
  measure: (_node, context) => {
    const size = context.tokens.glyph.connectionDot;
    return { width: size, height: size, childInset: { top: 0, right: 0, bottom: 0, left: 0 } };
  },
  paint(placed, context: PaintContext) {
    const { box, node, labelBox } = placed;
    const edge = context.theme.edge;
    const parts = [`<circle ${attrs({ cx: box.x + box.width / 2, cy: box.y + box.height / 2, r: box.width / 2, fill: edge.stroke })}/>`];
    if (labelBox) {
      const palette = { edgeLabel: edge.label, edgeKeyword: edge.keyword } as Palette;
      let top = labelBox.y + context.tokens.space.edgeLabelPadY;
      for (const line of node.label ?? []) {
        parts.push(textLine(line, labelBox.x + context.tokens.space.edgeLabelPadX, baselineOf(line, top, context), context, palette));
        top += context.measure.lineHeightOf(line);
      }
    }
    return nodeGroup(placed, parts.join(""));
  },
};

/** Where the segments meet the dot; nothing to see of its own. */
const dotPort: PortPainter = { id: DOT_PORT, size: () => ({ width: 0, height: 0 }), paint: () => "" };

export const connectionModule: RendererModule = {
  id: "connection",
  edges: [connectionLine, connectionSegment],
  shapes: [dotPainter],
  ports: [dotPort],
};
