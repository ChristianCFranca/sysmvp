// General View (SysML v2 9.2.20.2.1 GeneralView; graphical notation 8.2.3.2-8.2.3.10).
//
// Owner: the "general view" work stream (R1). What this module draws, and the clause for each:
//
// - Packages (8.2.3.5, package-with-name-in-tab): an exposed package is a box with its owned
//   definitions, usages and packages drawn inside it, so ownership is shown by nesting and no
//   owned-membership line is needed.
// - Definitions and usages (8.2.3.6-8.2.3.8): boxes with a name compartment and the features
//   compartments the product reports (`attributes`, `ports`, `enums`...). A feature line is the
//   usage declaration (`name : Type [m]`) followed by the subsetting (`:>`), reference
//   subsetting (`::>`) or redefinition (`:>>`) it was declared with, whether or not the general
//   feature is in the view, and its value (`= 600 [m]`). Members inherited from a type that is
//   itself drawn in the view are shown on that type, not repeated (`^` marks the inherited
//   members of a node whose general type is not drawn, first in their compartment).
//   Metadata has a compartment with its values (Table 26); a doc or a comment is not listed.
// - Decomposition (8.2.3.6 composite-feature-membership and noncomposite-feature-membership): a
//   part, item or occurrence usage owned by a drawn definition or usage is drawn as its own node
//   below its owner, joined by a filled diamond (composite) or a hollow diamond (reference) at
//   the owner. Two levels below each exposed element are drawn this way; deeper usages stay as
//   lines in their owner's compartments.
// - Type relationships (8.2.3.6): subclassification (hollow triangle), definition / feature
//   typing (hollow triangle with two dots), subsetting (hollow triangle), reference subsetting
//   (hollow triangle with four dots), redefinition (hollow triangle with a bar). They are drawn
//   only between two drawn nodes; otherwise the specific end's name or feature line says it in
//   text.
// - Members a notation module places `beside` their owner (ElementNotation.placement) are drawn
//   as boxes next to it, whatever their depth.
// - Connections (8.2.3.13): a line between two ends, a dot with a line to each end for more
//   (notations/connection.ts).
// - Flows (8.2.3.16 `flow`, `succession-flow`; a General View draws what an Interconnection View
//   does, 8.2.3.11 `general-view =| interconnection-view`): one line per flow, however many run
//   between the same two boxes, each with its label and a filled head where it goes.
// - What a part performs or exhibits (8.2.3.17 `perform-edge`, 8.2.3.18 `exhibit-edge`) and what a
//   requirement requires or assumes (8.2.3.21 `require-edge`, 8.2.3.20 `assume-edge`): when the action,
//   state or requirement that `perform a;`, `exhibit s;` or `require r;` names is a box, an arrow
//   to it with that keyword, instead of a line of the owner's compartments.
// - A view rendered as a tree diagram: see general-tree.ts.
// - Other relationships (dependencies, satisfy...) keep the core rule: an end that is not
//   drawn attaches to its nearest drawn owner, and the notation modules pick their glyphs.
//
// Everything here is read from typed product facts: exposed roots, ownership, compartments,
// notation roles, membership edges and relationship edges. Nothing is inferred from names.
import { MEMBERSHIP_EDGE_KINDS, compartmentsOf, declaredRelationships, draftNode, drawnEdgeKind, edgeElementNodes, edgeId, flowLabel, identificationLine, isPrefixAnnotation, memberLine, metadataLines, nodeId, prefixKeywords, withObjective, withoutBoxesDrawnAsEdges } from "../generic.ts";
import { isUseCase } from "../notations/use-case.ts";
import type { Point } from "../geometry.ts";
import type { ProductEdge, ProductNode } from "../input.ts";
import type { BuildContext, EdgeNotation, EdgePainter, MeasureContext, PaintContext, RendererModule, ShapePainter } from "../registry.ts";
import { boxesAround, run, type SceneCompartment, type SceneContent, type SceneEdge, type SceneNode, type TextLine } from "../scene.ts";
import { connectionDot, connectionDots, connectionLabelLines, SEGMENT_EDGE_KIND, segmentEnds, segmentPlaces } from "../notations/connection.ts";
import { edgeGroup, paintLabels } from "../paint/edges.ts";
import { compartmentExtent, nodeGroup, paintCompartments } from "../paint/shapes.ts";
import { arrowHead, headStretch, attrs, baselineOf, endDirection, n, roundedPath, shorten, textLine, tipClearance } from "../paint/svg.ts";
import type { Palette } from "../tokens.ts";
import { arrangeTree, isTraced, treeOf } from "./general-tree.ts";

/** Usages drawn as nodes of their own under a drawn owner (decomposition). */
const DECOMPOSED_METACLASSES: ReadonlySet<string> = new Set(["PartUsage", "ItemUsage", "OccurrenceUsage"]);
/** Compartments whose members may be decomposed into nodes. */
const DECOMPOSED_COMPARTMENTS: ReadonlySet<string> = new Set(["parts", "items", "occurrences"]);
/** Levels of decomposition drawn below each exposed element. */
export const DECOMPOSITION_DEPTH = 2;

/** The type relationships of 8.2.3.6 and the edge style each is drawn with. */
const TYPE_RELATIONSHIP_STYLES: Record<string, string> = {
  specializes: "subclassification",
  typing: "feature-typing",
  subsetting: "subsetting",
  "reference-subsetting": "reference-subsetting",
  redefinition: "redefinition",
};

/**
 * The keyword of the arrow from the owner of `member` to the element that `member` only names:
 * `perform a;`, `exhibit s;`, `require r;`, `assume r;`. One with a name of its own is an element
 * of its owner, and keeps its line there.
 */
function referenceKeyword(member: ProductNode, edge: ProductEdge, named: ProductNode): string | undefined {
  if (edge.kind === "reference-subsetting") {
    if (member.metaclass === "PerformActionUsage") return "perform";
    if (member.metaclass === "ExhibitStateUsage") return "exhibit";
  }
  if ((member.name && !member.nameIsImplied) || !(edge.kind === "reference-subsetting" || edge.kind === "subsetting")) return undefined;
  const requirement = named.metaclass === "RequirementUsage";
  if (requirement && member.requirementConstraintKind === "requirement") return "require";
  const constraint = requirement || named.metaclass === "ConstraintUsage";
  return constraint && member.requirementConstraintKind === "assumption" ? "assume" : undefined;
}

const isTypeNode = (node: ProductNode) =>
  node.notationRole === "definition" || node.notationRole === "usage" || node.notationRole === "reference-usage";

/**
 * Import relationships are owned members of a namespace but are relationships, not elements: a
 * package does not draw them as boxes. Their «import» edge (8.2.3.5) needs the import's
 * visibility and recursion, which the product does not carry yet.
 */
const IMPORT_METACLASSES: ReadonlySet<string> = new Set(["Import", "NamespaceImport", "MembershipImport"]);

/** The style of the membership edge from a drawn owner to a decomposed usage. */
function membershipStyle(edge: ProductEdge): string {
  return edge.kind === "containment" ? "composite-membership" : "noncomposite-membership";
}

interface Planned {
  index: number;
  children: Planned[];
}

/** Builds the General View scene from the canonical product. */
export function generalContent(context: BuildContext): SceneContent {
  const { projection, registry } = context;
  const nodes = projection.nodes;
  const edgeElements = edgeElementNodes(projection.edges);

  const owned = new Map<number, number[]>();
  nodes.forEach((node, index) => {
    if (node.owner === null) return;
    const list = owned.get(node.owner) ?? [];
    list.push(index);
    owned.set(node.owner, list);
  });

  // Membership edges by owner and member, and type relationships by their specific end.
  const membership = new Map<string, number>();
  const typeRelationships = new Map<number, number[]>();
  projection.edges.forEach((edge, index) => {
    if (MEMBERSHIP_EDGE_KINDS.has(edge.kind)) {
      const key = `${edge.source}>${edge.target}`;
      if (!membership.has(key)) membership.set(key, index);
    } else if (edge.kind in TYPE_RELATIONSHIP_STYLES) {
      const list = typeRelationships.get(edge.source) ?? [];
      list.push(index);
      typeRelationships.set(edge.source, list);
    }
  });

  const listed = (index: number) =>
    nodes[index].notationRole !== "annotation" && !edgeElements.has(index) && !IMPORT_METACLASSES.has(nodes[index].metaclass);

  const tree = treeOf(context);
  const apart = new Set(tree?.apart);

  // Pass 1: which product nodes are drawn, and where.
  const drawn = new Set<number>();
  const decompositionEdges: { owner: number; member: number; edge: number }[] = [];
  const plan = (index: number, level: number): Planned[] => {
    drawn.add(index);
    const node = nodes[index];
    if (node.notationRole === "namespace") {
      const children = (owned.get(index) ?? []).filter((member) => listed(member) && !drawn.has(member)).flatMap((member) => plan(member, 0));
      return [{ index, children }];
    }
    const placed: Planned[] = [{ index, children: [] }];
    // In a tree, what is exposed by name stands for itself and nothing it holds.
    if (apart.has(index)) return placed;
    // Members a notation places beside their owner (the actors and subject of a use case,
    // 8.2.3.25) are drawn next to it at every level, before the decomposition policy applies.
    for (const member of owned.get(index) ?? []) {
      if (drawn.has(member) || !listed(member)) continue;
      if (registry.element(nodes[member], context)?.placement?.(nodes[member], member, context) === "beside") placed.push(...plan(member, level));
    }
    if (!isTypeNode(node) || level >= DECOMPOSITION_DEPTH) return placed;
    for (const compartment of node.compartments) {
      if (compartment.provenance !== "direct" || !DECOMPOSED_COMPARTMENTS.has(compartment.kind)) continue;
      for (const member of compartment.members) {
        const memberNode = nodes[member];
        if (drawn.has(member) || !DECOMPOSED_METACLASSES.has(memberNode.metaclass) || memberNode.direction) continue;
        const edge = membership.get(`${index}>${member}`);
        if (edge === undefined) continue;
        decompositionEdges.push({ owner: index, member, edge });
        placed.push(...plan(member, level + 1));
      }
    }
    return placed;
  };
  const dots = connectionDots(projection.edges);
  // A connection with a keyword is in the view because its ends are, exposed or not.
  const roots = [...new Set([
    ...apart,
    ...projection.exposedRoots.filter((root) => nodes[root].notationRole !== "annotation"),
    ...[...dots].filter((dot) => nodes[dot].owner === null),
  ])];
  const planned = roots.filter((root) => !drawn.has(root)).flatMap((root) => plan(root, 0));

  for (const member of apart) {
    const owner = nodes[member].owner;
    const edge = owner === null ? undefined : membership.get(`${owner}>${member}`);
    if (owner !== null && edge !== undefined && drawn.has(owner) && nodes[owner].notationRole !== "namespace") decompositionEdges.push({ owner, member, edge });
  }

  // A node whose general type (typing, specialization, subsetting...) is drawn shows its
  // inherited members there.
  const generalDrawn = (index: number) => (typeRelationships.get(index) ?? []).some((edge) => drawn.has(projection.edges[edge].target));

  /** ` :> name` for each relationship in the node's declaration that is not drawn as an edge. */
  const relationshipRuns = (index: number): TextLine =>
    declaredRelationships(context, index)
      .filter(({ target }) => target === undefined || !drawn.has(target))
      .map(({ symbol, label }) => run(` ${symbol} ${label}`, "type"));

  const compartmentTitle = (node: ProductNode, kind: string, members: readonly number[]): string =>
    kind === "attributes" && members.length > 0 && members.every((member) => nodes[member].metaclass === "EnumerationUsage") ? "enums" : kind;

  const attach = (index: number): string | undefined => {
    let current: number | null = index;
    while (current !== null) {
      const box = tree?.boxOf(current);
      if (box !== undefined) return nodeId(box);
      if (drawn.has(current)) return nodeId(current);
      current = nodes[current]?.owner ?? null;
    }
    return undefined;
  };

  const indexOf = (id: string | undefined) => Number(id?.slice(1));

  // The segments of each connection drawn as a dot, one for each box its ends are drawn as.
  // Without one, the connection keeps its box.
  const segments = new Map<number, { edge: number; end: string }[]>();
  projection.edges.forEach((edge, index) => {
    if (edge.kind !== SEGMENT_EDGE_KIND || !drawn.has(edge.source)) return;
    const end = attach(edge.target);
    const known = segments.get(edge.source) ?? [];
    if (!end || end === nodeId(edge.source) || known.some((segment) => segment.end === end)) return;
    segments.set(edge.source, [...known, { edge: index, end }]);
  });
  const drawnDots = new Set(segments.keys());

  // A satisfy is an arrow only between two boxes. One whose requirement is drawn inside the element
  // that satisfies it is a line of that element's compartments instead.
  const isDrawnSatisfy = (edge: ProductEdge) => {
    const [from, to] = [attach(edge.source), attach(edge.target)];
    return from !== undefined && to !== undefined && from !== to;
  };
  const satisfyEdges = projection.edges.filter((edge) => edge.kind === "satisfy" || edge.kind === "not-satisfy");
  const satisfyArrows = new Set(satisfyEdges.filter(isDrawnSatisfy).map((edge) => edge.origin));
  const satisfyLines = new Set(satisfyEdges.map((edge) => edge.origin).filter((origin) => !satisfyArrows.has(origin)));

  // The members that only name an element with a box, drawn as an arrow to it.
  const references = new Map<number, { edge: number; owner: number; keyword: string }>();
  projection.edges.forEach((edge, index) => {
    const member = nodes[edge.source];
    const { owner } = member;
    if (owner === null || owner === edge.target || !drawn.has(owner) || !drawn.has(edge.target) || drawn.has(edge.source)) return;
    const keyword = referenceKeyword(member, edge, nodes[edge.target]);
    const direct = nodes[owner].compartments.some(({ provenance, members }) => provenance === "direct" && members.includes(edge.source));
    if (keyword && direct && !references.has(edge.source)) references.set(edge.source, { edge: index, owner, keyword });
  });
  const shown = new Set([...drawn, ...references.keys()]);
  const nodeContext: BuildContext = { ...context, shown };
  const textOnly = context.input.specification?.tree?.compartments === false;

  // Pass 2: scene nodes.
  const emit = (item: Planned): SceneNode => {
    const node = nodes[item.index];
    const draft = draftNode(node, item.index, prefixKeywords(context.projection, item.index));
    if (drawnDots.has(item.index)) return connectionDot(draft, connectionLabelLines(projection, item.index));
    const hideInherited = generalDrawn(item.index);
    draft.header = draft.header.map((line, position) =>
      position === draft.header.length - 1 ? [...line, ...relationshipRuns(item.index)] : line,
    );
    draft.children = item.children.map(emit);
    draft.compartments = compartmentsOf(context.projection, node)
      .map(({ kind, members }): SceneCompartment => {
        const isMetadata = kind === "metadata";
        const listedHere = members.filter(
          ({ index, inherited }) => !(hideInherited && inherited) && (isMetadata || listed(index) || satisfyLines.has(index)) && !shown.has(index) && !isPrefixAnnotation(nodes[index]),
        );
        return {
          title: compartmentTitle(node, kind, listedHere.map(({ index }) => index)),
          lines: listedHere.flatMap(({ index, inherited }) => (isMetadata ? metadataLines(context, index, inherited) : [memberLine(context, index, inherited)])),
        };
      })
      .filter((compartment) => compartment.lines.length > 0);
    // A package whose members are drawn inside it carries its name in the tab (8.2.3.5).
    if (node.notationRole === "namespace" && draft.children.length > 0) {
      draft.shape = "package-with-name-in-tab";
      draft.header = [node.metaclass === "Package" ? identificationLine(node) : [...draft.header[0], run(" ", "keyword"), ...draft.header[1]]];
    }
    const notation = registry.element(node, context);
    const content = hideInherited && node.objectiveIsInherited ? { ...node, objective: undefined } : node;
    // The notation of a use case puts the objective in its own shape; the other cases have it here.
    if (content.objective && !isUseCase(node)) draft.compartments = withObjective(content, draft.compartments);
    const decorated = notation ? notation.decorate(draft, content, item.index, nodeContext) : draft;
    // The text of an objective is a requirement's (8.3.22.4), so it stays with the texts.
    const isText = ({ title }: SceneCompartment) => title === "doc" || (title === "objective" && !node.objectiveIsName);
    return textOnly ? { ...decorated, compartments: decorated.compartments.filter(isText) } : decorated;
  };
  const sceneNodes = planned.map(emit);

  // Edges: decomposition first, then the product's relationships.
  const sceneEdges: SceneEdge[] = [];
  const seen = new Set<string>();
  for (const { owner, member, edge } of decompositionEdges) {
    const product = projection.edges[edge];
    sceneEdges.push({
      id: edgeId(edge),
      source: nodeId(owner),
      target: nodeId(member),
      style: membershipStyle(product),
      labels: [],
      ref: { edge, node: member },
    });
  }

  for (const [member, { edge, owner, keyword }] of references) {
    sceneEdges.push({
      id: edgeId(edge),
      source: nodeId(owner),
      target: nodeId(projection.edges[edge].target),
      style: "relationship",
      labels: [{ line: [run(`«${keyword}»`, "edgeKeyword")] }],
      ref: { edge, node: member },
    });
  }

  const around = boxesAround(sceneNodes);
  for (const [dot, ends] of segments) {
    const places = segmentPlaces(nodeId(dot), ends.map(({ end }) => end), (id) => around.get(id) ?? []);
    ends.forEach(({ edge, end }, index) => {
      const { position, count } = places[index];
      const draft: SceneEdge = { id: edgeId(edge), ...segmentEnds(dot, end, position, count), style: "relationship", labels: [], ref: { edge, node: dot } };
      const decorated = registry.edge(projection.edges[edge], context)!.decorate(draft, projection.edges[edge], edge, context);
      if (decorated) sceneEdges.push(decorated);
    });
  }

  projection.edges.forEach((edge, index) => {
    if (MEMBERSHIP_EDGE_KINDS.has(edge.kind) || edge.kind === SEGMENT_EDGE_KIND) return;
    let source: string | undefined;
    let target: string | undefined;
    if (edge.kind in TYPE_RELATIONSHIP_STYLES) {
      // A type relationship is a fact about these two elements; moved to an owner it would say
      // something false, so it is drawn only between drawn ends (the feature line says the rest).
      if (!drawn.has(edge.source) || !drawn.has(edge.target)) return;
      source = nodeId(edge.source);
      target = nodeId(edge.target);
    } else {
      source = attach(edge.source);
      target = attach(edge.target);
      const climbed = [[edge.source, source], [edge.target, target]].some(([end, box]) => {
        const own = tree?.boxOf(end as number);
        return own === undefined || nodeId(own) !== box;
      });
      if (tree && climbed && !isTraced(tree, edge.kind, indexOf(source), indexOf(target))) return;
    }
    if (!source || !target || source === target) return;
    const draft: SceneEdge = { id: edgeId(index), source, target, style: "relationship", labels: [], ref: { edge: index, node: edge.origin } };
    const notation = registry.edge(edge, context);
    const decorated = notation ? notation.decorate(draft, edge, index, context) : draft;
    // Two connections that say who they are stay two lines, even between the same elements, and
    // each flow is a line of its own. So is each dependency with a name, and one without a name is a
    // line apart from those with other keywords, which one line for both would leave unsaid.
    const origin = nodes[edge.origin];
    const named = edge.kind === "flow"
      || (edge.kind === "connector" && decorated !== null && decorated.labels.length > 0)
      || (edge.kind === "dependency" && Boolean(origin.name || origin.shortName));
    const keywords = edge.kind === "dependency" ? prefixKeywords(projection, edge.origin).map((keyword) => `#${keyword}`).join("") : "";
    const key = `${edge.kind}:${source}>${target}${named ? `:${edge.origin}` : keywords}`;
    if (seen.has(key)) return;
    seen.add(key);
    if (decorated) sceneEdges.push(decorated);
  });

  const kindOf = ({ ref }: SceneEdge) => {
    if (ref?.edge === undefined) return undefined;
    const { kind } = projection.edges[ref.edge];
    return (ref.node === undefined ? undefined : references.get(ref.node)?.keyword) ?? (MEMBERSHIP_EDGE_KINDS.has(kind) ? "membership" : kind);
  };
  const arranged = tree ? arrangeTree(tree, sceneNodes, sceneEdges, kindOf) : { nodes: sceneNodes, edges: sceneEdges };

  const nested = sceneNodes.some((node) => node.children.length > 0);
  return withoutBoxesDrawnAsEdges({
    ...arranged,
    layoutOptions: {
      "elk.direction": "DOWN",
      // Without nesting, boxes are packed as separate components (ELK packs components only
      // without INCLUDE_CHILDREN); with packages, edges cross package borders.
      "elk.hierarchyHandling": nested ? "INCLUDE_CHILDREN" : "SEPARATE_CHILDREN",
    },
    notices: [],
  }, edgeElements);
}

/** The 8.2.3.6 glyph of each type relationship. */
const typeRelationships: EdgeNotation = {
  id: "general.type-relationships",
  appliesTo: (edge) => edge.kind in TYPE_RELATIONSHIP_STYLES,
  decorate: (draft, edge) => ({ ...draft, style: TYPE_RELATIONSHIP_STYLES[edge.kind], labels: [] }),
};

// ---- Shapes ---------------------------------------------------------------------------------

/** 8.2.3.5 package-with-name-in-tab: the name in the tab, the general view in the body. */
const packageWithNameInTab: ShapePainter = {
  id: "package-with-name-in-tab",
  measure(node, context) {
    const s = context.tokens.space;
    const title = node.header[0] ?? [];
    const tabHeight = Math.max(s.packageTabH, context.measure.lineHeightOf(title) + 2 * s.compartmentPadY);
    const compartments = node.compartments.map((compartment) => compartmentExtent(compartment, context));
    const tabWidth = context.measure.lineWidth(title) + 2 * s.packageTabPadX;
    const width = Math.max(s.nodeMinW, tabWidth, ...compartments.map((c) => c.width + 2 * s.nodePadX));
    return {
      width,
      height: tabHeight + compartments.reduce((sum, c) => sum + c.height, 0),
      tab: { width: tabWidth, height: tabHeight },
      childInset: { top: s.childGap, right: s.childPad, bottom: s.childPad, left: s.childPad },
    };
  },
  paint(placed, context) {
    const { box, node } = placed;
    const s = context.tokens.space;
    const palette = context.theme.package as Palette;
    const title = node.header[0] ?? [];
    const tabHeight = Math.max(s.packageTabH, context.measure.lineHeightOf(title) + 2 * s.compartmentPadY);
    const tabWidth = Math.min(box.width, context.measure.lineWidth(title) + 2 * s.packageTabPadX);
    const stroke = context.tokens.stroke.definition;
    const radius = context.tokens.radius.package;
    const parts = [
      `<rect ${attrs({ x: box.x, y: box.y, width: tabWidth, height: tabHeight + 1, rx: radius, fill: palette.tabFill, stroke: palette.stroke, "stroke-width": stroke })}/>`,
      `<rect ${attrs({ x: box.x, y: box.y + tabHeight, width: box.width, height: box.height - tabHeight, rx: radius, fill: palette.fill, stroke: palette.stroke, "stroke-width": stroke })}/>`,
      textLine(title, box.x + s.packageTabPadX, baselineOf(title, box.y + (tabHeight - context.measure.lineHeightOf(title)) / 2, context), context, palette),
      paintCompartments(placed, box.y + tabHeight, context, box.x, box.x + box.width),
    ];
    return nodeGroup(placed, parts.join(""));
  },
};

// ---- Edge painters -------------------------------------------------------------------------

type Mark = "none" | "two-dots" | "four-dots" | "bar";

/** How far each mark reaches behind the triangle it stands next to. */
function markLength(mark: Mark, context: MeasureContext): number {
  const g = context.tokens.glyph.mark;
  if (mark === "two-dots") return g.gap + 2 * g.dot;
  if (mark === "four-dots") return 2 * g.gap + 4 * g.dot;
  return mark === "bar" ? g.gap : 0;
}

const along = (point: Point, direction: Point, distance: number): Point => ({ x: point.x + direction.x * distance, y: point.y + direction.y * distance });

function line(points: readonly Point[], context: PaintContext): string {
  return `<path ${attrs({ d: roundedPath(points, context.tokens.radius.edgeCorner), fill: "none", stroke: context.theme.edge.stroke, "stroke-width": context.tokens.stroke.edge, "stroke-linejoin": "round" })}/>`;
}

function labels(placed: Parameters<EdgePainter["paint"]>[0], context: PaintContext): string {
  const palette = { edgeLabel: context.theme.edge.label, edgeKeyword: context.theme.edge.keyword } as Palette;
  return paintLabels(placed.labels, context, palette, context.theme.edge.labelFill);
}

/** A hollow triangle at the general end, with the mark that tells the relationships apart. */
function generalization(id: string, mark: Mark): EdgePainter {
  return {
    id,
    glyphStretch: (context) => headStretch("hollow", context) + markLength(mark, context),
    paint(placed, context) {
      if (placed.points.length < 2) return "";
      const { theme, tokens } = context;
      const stroke = theme.edge.stroke;
      const head = arrowHead(placed.points, true, "hollow", context, stroke, theme.canvas);
      const route = shorten(placed.points, true, head.inset);
      const tip = route[route.length - 1];
      const back = { x: -endDirection(route, true).x, y: -endDirection(route, true).y };
      const normal = { x: -back.y, y: back.x };
      const g = tokens.glyph.mark;
      const parts: string[] = [];
      const dot = (centre: Point) => `<circle ${attrs({ cx: centre.x, cy: centre.y, r: g.dot, fill: stroke })}/>`;
      const column = (distance: number) => {
        const centre = along(tip, back, distance);
        return dot(along(centre, normal, g.spread)) + dot(along(centre, normal, -g.spread));
      };
      if (mark === "two-dots") parts.push(column(g.gap + g.dot));
      if (mark === "four-dots") parts.push(column(g.gap + g.dot), column(g.gap + 3 * g.dot + g.gap));
      if (mark === "bar") {
        const centre = along(tip, back, g.gap);
        const a = along(centre, normal, g.bar);
        const b = along(centre, normal, -g.bar);
        parts.push(`<path ${attrs({ d: `M${n(a.x)},${n(a.y)} L${n(b.x)},${n(b.y)}`, stroke, "stroke-width": tokens.stroke.edge, "stroke-linecap": "round" })}/>`);
      }
      return edgeGroup(placed, line(route, context) + head.svg + parts.join("") + labels(placed, context));
    },
  };
}

/** A diamond at the owner (source) end: filled for composite, hollow for reference membership. */
function membershipDiamond(id: string, filled: boolean): EdgePainter {
  return {
    id,
    glyphStretch: (context) => tipClearance(context) + context.tokens.glyph.diamond.length,
    paint(placed, context) {
      if (placed.points.length < 2) return "";
      const { theme, tokens } = context;
      const stroke = theme.edge.stroke;
      const size = tokens.glyph.diamond;
      const out = endDirection(placed.points, false);
      const inward = { x: -out.x, y: -out.y };
      const clearance = tipClearance(context);
      const tip = along(placed.points[0], inward, clearance);
      const normal = { x: -inward.y, y: inward.x };
      const middle = along(tip, inward, size.length / 2);
      const far = along(tip, inward, size.length);
      const left = along(middle, normal, size.width / 2);
      const right = along(middle, normal, -size.width / 2);
      const diamond = `<path ${attrs({ d: `M${n(tip.x)},${n(tip.y)} L${n(left.x)},${n(left.y)} L${n(far.x)},${n(far.y)} L${n(right.x)},${n(right.y)} Z`, fill: filled ? stroke : theme.canvas, stroke, "stroke-width": tokens.stroke.edge, "stroke-linejoin": "round" })}/>`;
      const route = shorten(placed.points, false, clearance + size.length);
      return edgeGroup(placed, line(route, context) + diamond + labels(placed, context));
    },
  };
}

/** A circle with a cross at the namespace (source) end: owned membership (8.2.3.5). */
const ownedMembership: EdgePainter = {
  id: "owned-membership",
  glyphStretch: (context) => tipClearance(context) + 2 * context.tokens.glyph.membership.radius,
  paint(placed, context) {
    if (placed.points.length < 2) return "";
    const { theme, tokens } = context;
    const stroke = theme.edge.stroke;
    const r = tokens.glyph.membership.radius;
    const out = endDirection(placed.points, false);
    const inward = { x: -out.x, y: -out.y };
    const clearance = tipClearance(context);
    const tip = along(placed.points[0], inward, clearance);
    const normal = { x: -inward.y, y: inward.x };
    const centre = along(tip, inward, r);
    const a = along(centre, normal, r);
    const b = along(centre, normal, -r);
    const far = along(tip, inward, 2 * r);
    const glyph =
      `<circle ${attrs({ cx: centre.x, cy: centre.y, r, fill: theme.canvas, stroke, "stroke-width": tokens.stroke.edge })}/>` +
      `<path ${attrs({ d: `M${n(a.x)},${n(a.y)} L${n(b.x)},${n(b.y)} M${n(tip.x)},${n(tip.y)} L${n(far.x)},${n(far.y)}`, stroke, "stroke-width": tokens.stroke.edge })}/>`;
    const route = shorten(placed.points, false, clearance + 2 * r);
    return edgeGroup(placed, line(route, context) + glyph + labels(placed, context));
  },
};

/** 8.2.3.16 `flow` and `succession-flow`, with their `flow-label`. */
const flows: EdgeNotation = {
  id: "general.flows",
  appliesTo: (edge, context) => edge.kind === "flow" && context.projection.kind === "general-view",
  decorate: (draft, edge, _index, context) => ({
    ...draft,
    style: drawnEdgeKind(edge, context.projection.nodes) === "successionFlow" ? "succession-flow" : "flow",
    labels: [{ line: flowLabel(context, edge.origin) }],
  }),
};

export const generalModule: RendererModule = {
  id: "general",
  kinds: [{ kind: "general-view", build: generalContent }],
  edges: [typeRelationships, flows],
  shapes: [packageWithNameInTab],
  edgeStyles: [
    generalization("subclassification", "none"),
    generalization("feature-typing", "two-dots"),
    generalization("subsetting", "none"),
    generalization("reference-subsetting", "four-dots"),
    generalization("redefinition", "bar"),
    membershipDiamond("composite-membership", true),
    membershipDiamond("noncomposite-membership", false),
    ownedMembership,
  ],
};
