// The renderer's entry point: input -> scene -> layout -> SVG.
import { buildFrame } from "./frame.ts";
import type { PlacedNode, PlacedScene } from "./geometry.ts";
import type { ViewInput } from "./input.ts";
import { layoutScene } from "./layout/elk.ts";
import type { BuildContext, PaintContext, Registry } from "./registry.ts";
import type { Scene } from "./scene.ts";
import { genericContent } from "./generic.ts";
import { paintFrame } from "./paint/frame.ts";
import { attrs } from "./paint/svg.ts";
import type { TextMeasurer } from "./text.ts";
import { orientContent, type Orientation } from "./orientation.ts";
import { themeTokens, TOKENS, type ThemeName, type Tokens } from "./tokens.ts";

export interface RenderOptions {
  registry: Registry;
  measure: TextMeasurer;
  theme: ThemeName;
  tokens?: Tokens;
  /** `@font-face` rules to embed, for an SVG read outside the editor. */
  fontFaceCss?: string;
  /** Prefix for SVG ids, unique per document on one page. */
  idPrefix?: string;
  /** Read left to right or top to bottom; the view kind's own direction when absent. */
  orientation?: Orientation;
  /** Leave the canvas unpainted, for an image placed on a slide or page of another colour. */
  transparent?: boolean;
}

export interface RenderResult {
  scene: Scene;
  layout: PlacedScene;
  svg: string;
}

/** The scene of `input`: the view kind's module builds the content, the core frames it and
 * turns it to `orientation` when the reader asked for the other direction. */
export function buildScene(input: ViewInput, registry: Registry, orientation?: Orientation): Scene {
  const context: BuildContext = { input, product: input.product, projection: input.product.projection, registry };
  const kind = input.product.projection.kind;
  const module = registry.kind(kind);
  const content = module
    ? module.build(context)
    : { ...genericContent(context, { depth: 0 }), notices: [`No module draws ${kind}; it is drawn generically.`] };
  return { ...orientContent(content, orientation), kind, frame: buildFrame(input, content.notices) };
}

/** Paints a laid-out scene. Theme changes repaint without a new layout. */
export function paintScene(scene: Scene, layout: PlacedScene, options: RenderOptions): string {
  const tokens = options.tokens ?? TOKENS;
  const context: PaintContext = {
    tokens,
    measure: options.measure,
    theme: themeTokens(tokens, options.theme),
    idPrefix: options.idPrefix ?? "vr-",
  };
  const { registry } = options;
  const nodes: string[] = [];
  const ports: string[] = [];
  const paintNode = (placed: PlacedNode) => {
    nodes.push(registry.shape(placed.node.shape).paint(placed, context));
    for (const port of placed.ports) ports.push(registry.port(port.port.shape).paint(port, placed, context));
    placed.children.forEach(paintNode);
  };
  layout.nodes.forEach(paintNode);
  const edges = layout.edges.map((edge) => registry.edgeStyle(edge.edge.style).paint(edge, context));
  const style = options.fontFaceCss ? `<style>${options.fontFaceCss}</style>` : "";
  const defs = `<defs>${style}<filter id="${context.idPrefix}shadow" x="-10%" y="-20%" width="120%" height="150%"><feDropShadow dx="0" dy="1.5" stdDeviation="2.2" flood-color="${context.theme.usage.shadow}"/></filter></defs>`;
  return [
    `<svg xmlns="http://www.w3.org/2000/svg" ${attrs({ width: layout.width, height: layout.height, viewBox: `0 0 ${layout.width} ${layout.height}`, "data-theme": options.theme, "data-view-kind": scene.kind })}>`,
    defs,
    options.transparent ? "" : `<rect class="vr-canvas" ${attrs({ width: layout.width, height: layout.height, fill: context.theme.canvas })}/>`,
    paintFrame(scene.frame, layout, context),
    ...nodes,
    ...edges,
    ...ports,
    "</svg>",
    "",
  ].join("\n");
}

export async function renderView(input: ViewInput, options: RenderOptions): Promise<RenderResult> {
  const tokens = options.tokens ?? TOKENS;
  const scene = buildScene(input, options.registry, options.orientation);
  const layout = await layoutScene(scene, options.registry, { tokens, measure: options.measure });
  return { scene, layout, svg: paintScene(scene, layout, options) };
}
