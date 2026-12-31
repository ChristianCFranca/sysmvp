// The extension points of the view renderer. Each diagram is a `RendererModule` that registers
// what it owns; the core never switches on a view kind or metaclass itself.
//
// Ownership (one module file per parallel work stream, see README):
//   kinds/general.ts           General View: definitions, usages, packages, their relationships
//   kinds/interconnection.ts   Interconnection View (IBD): nested parts, ports, connections, flows
//   kinds/action-flow.ts       Action Flow View: actions, pins, control nodes, successions, flows
//   kinds/state-transition.ts  State Transition View: states, pseudostates, transitions
//   notations/use-case.ts      use case, actor, subject and include notation (in any view)
//   notations/connection.ts    connections in a General View: a labelled line, or a dot (n-ary)
//   notations/requirement.ts   requirement, concern, satisfy/verify/derive notation (in any view)
import type { DiagramProduct, ProductEdge, ProductNode, Projection, ViewInput, ViewKind } from "./input.ts";
import type { PlacedEdge, PlacedNode, PlacedPort } from "./geometry.ts";
import type { SceneContent, SceneEdge, SceneEdgeLabel, SceneNode, ScenePort } from "./scene.ts";
import type { TextMeasurer } from "./text.ts";
import type { ThemeTokens, Tokens } from "./tokens.ts";

/** What a module reads while it builds a scene. */
export interface BuildContext {
  input: ViewInput;
  product: DiagramProduct;
  projection: Projection;
  registry: Registry;
  /** The elements that the scene shows as a box or a line of their own, by product node index. No
   * compartment lists them again. */
  shown?: ReadonlySet<number>;
}

/** Builds the content of one view kind from the canonical product. */
export interface ViewKindModule {
  kind: ViewKind;
  build(context: BuildContext): SceneContent;
}

/**
 * Decorates the scene node drafted for one product node: picks its shape, rewrites its header
 * or compartments. The first notation whose `appliesTo` accepts a node wins; later registrations
 * are asked first, so a specific module overrides the core defaults.
 */
export interface ElementNotation {
  id: string;
  appliesTo(node: ProductNode, context: BuildContext): boolean;
  decorate(draft: SceneNode, node: ProductNode, index: number, context: BuildContext): SceneNode;
  /**
   * Where a member is drawn relative to its owner's box. `beside` draws it as a box of its own
   * next to its owner, at the owner's level (the shorthand notations that link a parameter to
   * its node, such as the actors and subject of a use case, 8.2.3.25), instead of nesting it or
   * listing it in a compartment. Absent or `undefined`: the view kind's depth policy decides.
   */
  placement?(node: ProductNode, index: number, context: BuildContext): ElementPlacement | undefined;
}

export type ElementPlacement = "beside";

/**
 * Decides how one product edge is drawn: its painter style and labels, or `null` to leave it
 * out of the drawing (for example a relationship a node already shows in a compartment).
 */
export interface EdgeNotation {
  id: string;
  appliesTo(edge: ProductEdge, context: BuildContext): boolean;
  decorate(draft: SceneEdge, edge: ProductEdge, index: number, context: BuildContext): SceneEdge | null;
}

export interface Insets {
  top: number;
  right: number;
  bottom: number;
  left: number;
}

/** A node's own extent, before its children are placed. */
export interface ShapeMetrics {
  /** Minimum width of the header and compartments. */
  width: number;
  /** Height of the header and compartments; also the whole height of a node without children. */
  height: number;
  /** The text block of a header that `paintHeader` centres: its top below the node's own. */
  header?: { top: number; width: number; height: number };
  /** The tab at the top left corner that holds the name. */
  tab?: { width: number; height: number };
  /** Space around the children area; `top` is added below `height`. */
  childInset: Insets;
}

export interface MeasureContext {
  tokens: Tokens;
  measure: TextMeasurer;
}

export interface PaintContext extends MeasureContext {
  theme: ThemeTokens;
  /** Prefix for SVG ids (clip paths, filters), unique per rendered document. */
  idPrefix: string;
}

export interface ShapePainter {
  id: string;
  measure(node: SceneNode, context: MeasureContext): ShapeMetrics;
  paint(node: PlacedNode, context: PaintContext): string;
}

export interface PortPainter {
  id: string;
  size(port: ScenePort, context: MeasureContext): { width: number; height: number };
  paint(port: PlacedPort, owner: PlacedNode, context: PaintContext): string;
}

export interface EdgePainter {
  id: string;
  /** The room a label of this edge needs, when it is not just its lines of text. */
  labelSize?(label: SceneEdgeLabel, edge: SceneEdge, context: MeasureContext): { width: number; height: number };
  /** How much of the route next to a box the glyph there takes up. The layout keeps the first bend
   * past it, by `space.arrowBendGap`, so a glyph never sits on a curve. None without a glyph. */
  glyphStretch?(context: MeasureContext): number;
  paint(edge: PlacedEdge, context: PaintContext): string;
}

/** Everything one work stream contributes. */
export interface RendererModule {
  id: string;
  kinds?: ViewKindModule[];
  elements?: ElementNotation[];
  edges?: EdgeNotation[];
  shapes?: ShapePainter[];
  ports?: PortPainter[];
  edgeStyles?: EdgePainter[];
}

export class Registry {
  private readonly kindModules = new Map<ViewKind, ViewKindModule>();
  private readonly elementNotations: ElementNotation[] = [];
  private readonly edgeNotations: EdgeNotation[] = [];
  private readonly shapePainters = new Map<string, ShapePainter>();
  private readonly portPainters = new Map<string, PortPainter>();
  private readonly edgePainters = new Map<string, EdgePainter>();
  readonly modules: string[] = [];

  /** Registers a module. A later module's kind or painter with the same key replaces an earlier one. */
  use(module: RendererModule): this {
    this.modules.push(module.id);
    for (const kind of module.kinds ?? []) this.kindModules.set(kind.kind, kind);
    this.elementNotations.unshift(...(module.elements ?? []));
    this.edgeNotations.unshift(...(module.edges ?? []));
    for (const shape of module.shapes ?? []) this.shapePainters.set(shape.id, shape);
    for (const port of module.ports ?? []) this.portPainters.set(port.id, port);
    for (const style of module.edgeStyles ?? []) this.edgePainters.set(style.id, style);
    return this;
  }

  kind(kind: ViewKind): ViewKindModule | undefined {
    return this.kindModules.get(kind);
  }

  element(node: ProductNode, context: BuildContext): ElementNotation | undefined {
    return this.elementNotations.find((notation) => notation.appliesTo(node, context));
  }

  edge(edge: ProductEdge, context: BuildContext): EdgeNotation | undefined {
    return this.edgeNotations.find((notation) => notation.appliesTo(edge, context));
  }

  shape(id: string): ShapePainter {
    const painter = this.shapePainters.get(id);
    if (!painter) throw new Error(`No shape painter is registered as "${id}".`);
    return painter;
  }

  port(id: string): PortPainter {
    const painter = this.portPainters.get(id);
    if (!painter) throw new Error(`No port painter is registered as "${id}".`);
    return painter;
  }

  edgeStyle(id: string): EdgePainter {
    const painter = this.edgePainters.get(id);
    if (!painter) throw new Error(`No edge painter is registered as "${id}".`);
    return painter;
  }
}
