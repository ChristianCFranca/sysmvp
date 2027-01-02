// The fork's view webview: lays out and paints the view input the panel sends, with the
// renderer's own fonts and design tokens. Bundled by scripts/build-fork-view-webview.js and
// typechecked with the renderer (vscode/view-renderer/tsconfig.json).
import {
  buildGrid,
  isTable,
  createDefaultRegistry,
  createMeasurer,
  fontFaceRules,
  gridToCsv,
  gridToSvg,
  FONT_FILES,
  FONT_KEYS,
  paintScene,
  parseViewInput,
  renderView,
  TOKENS,
  type FontKey,
  type GridModel,
  type Orientation,
  type SequenceOptions,
  type TextMeasurer,
  type ThemeName,
  type ViewInput,
} from "../../view-renderer/src/index.ts";
import { ColumnsWindow } from "./columnsWindow.ts";
import { GridTable } from "./gridTable.ts";
import { SequencePane, type SequencePlace } from "./sequencePane.ts";
import type { ForkViewCatalog, ForkViewFocus, ForkViewHostMessage, ForkViewInput, ForkViewThemePreference, ForkViewWebviewMessage } from "./forkViewProtocol";
import { focusNodes, TREE_DRAG_TYPE } from "./viewFocus";
import { createViewPicker, type PickerState } from "./viewPickerUi";

declare function acquireVsCodeApi(): {
  postMessage(message: ForkViewWebviewMessage): void;
  getState(): unknown;
  setState(state: unknown): void;
};

const vscode = acquireVsCodeApi();
const registry = createDefaultRegistry();
const fontBase = document.body.dataset.fonts ?? "";
const fontUrl = (key: FontKey, extension: "woff" | "woff2") => `${fontBase}/${FONT_FILES[key][1]}.${extension}`;

const status = document.getElementById("fv-status") as HTMLDivElement;
const canvas = document.getElementById("fv-canvas") as HTMLElement;
const stage = document.getElementById("fv-stage") as HTMLDivElement;
const backgroundGridButton = document.getElementById("fv-background-grid") as HTMLButtonElement;
const themeButton = document.getElementById("fv-theme") as HTMLButtonElement;
const orientationButton = document.getElementById("fv-orientation") as HTMLButtonElement;
const gridRoot = document.getElementById("fv-grid") as HTMLElement;
const csvButton = document.getElementById("fv-csv") as HTMLButtonElement;
/** Buttons that act on a drawing's canvas, hidden while a Grid View shows its table. */
const canvasButtons = ["fv-fit", "fv-actual", "fv-background-grid"].map((id) => document.getElementById(id)).filter((button): button is HTMLElement => !!button);
/** Buttons that act on the view on screen, disabled while there is none. */
const viewButtons = ["fv-fit", "fv-actual", "fv-export", "fv-png"].map((id) => document.getElementById(id) as HTMLButtonElement);
const gridTable: GridTable = new GridTable(gridRoot, (node) => vscode.postMessage({ type: "navigate", node }), (key) => columnsWindow.goToColumn(key));
/** The Grid View on screen, if the selected view is one: a table instead of a drawing. */
let grid: GridModel | undefined;
/** The columns a person chooses for the table show in it before they are in the model. */
const columnsWindow = new ColumnsWindow(document.getElementById("fv-columns-window") as HTMLElement, document.getElementById("fv-columns") as HTMLButtonElement, {
  post: (message) => vscode.postMessage(message),
  preview: (table) => {
    if (!lastTable) return;
    grid = table ? { ...lastTable.model, content: table } : lastTable.model;
    gridTable.show(grid, lastTable.handle);
  },
  order: () => gridTable.order(),
  setOrder: (order) => gridTable.setOrder(order),
  scrolls: () => gridTable.scrolls(),
  tell: (text) => gridTable.tell(text),
});
/** The table on screen as the model has it. */
let lastTable: { handle: string; model: GridModel } | undefined;

/** Pan and zoom. The drawing keeps at least this much of itself on screen, in pixels. */
const KEEP_VISIBLE = 64;
const FIT_MARGIN = 16;
const MIN_SCALE = 0.05;
/** Text under this scale is too small to read. */
const READABLE_SCALE = 0.6;
const MAX_SCALE = 6;
/** A press that moves less than this is a click (navigation), more is a drag (pan). */
const DRAG_THRESHOLD = 4;
/** Spacing of the canvas dot grid at scale 1. */
const GRID = 20;

let measurer: Promise<TextMeasurer> | undefined;
/** The drawn view. `paint` draws it again, in another theme or for a file, as it is laid out. */
let rendered: Drawing | undefined;
interface Drawing {
  width: number;
  height: number;
  orientation?: Orientation;
  /** Time runs down it, so it is as long as it needs to be and only its width has to fit. */
  runsDown: boolean;
  paint(options: PaintOptions): string;
}
interface PaintOptions {
  theme: ThemeName;
  fontFaceCss?: string;
  transparent?: boolean;
  /** For a file, and not for the canvas. */
  page?: boolean;
}
const sequence = new SequencePane({
  stage,
  names: document.getElementById("fv-event-names") as HTMLButtonElement,
  phases: document.getElementById("fv-phases") as HTMLButtonElement,
  isolate: document.getElementById("fv-isolate") as HTMLButtonElement,
  about: document.getElementById("fv-about") as HTMLElement,
}, {
  load: () => (vscode.getState() as { sequence?: SequenceOptions } | undefined)?.sequence,
  save: (options) => vscode.setState({ ...(vscode.getState() as object | undefined), sequence: options }),
  redraw: (place) => void redraw(place),
});
let viewName = "view";
let drawnHandle: string | undefined;
/** The last input drawn, its handle and the direction the reader chose for it (`undefined`:
 * the view kind's own); a direction switch lays it out again. */
let lastRender: { handle: string; input: ForkViewInput; orientation: Orientation | undefined } | undefined;
let generation = 0;
let themePreference: ForkViewThemePreference = parsePreference(document.body.dataset.themePreference);
const view = { scale: 1, x: 0, y: 0 };
/** Whether the view still sits as Fit placed it: a resize then fits again. */
let fitted = true;

function parsePreference(value: string | undefined): ForkViewThemePreference {
  return value === "light" || value === "dark" ? value : "auto";
}

/** The editor's theme: the body classes VS Code sets on the webview. */
function editorTheme(): ThemeName {
  const classes = document.body.classList;
  return classes.contains("vscode-dark") || classes.contains("vscode-high-contrast") && !classes.contains("vscode-high-contrast-light")
    ? "dark"
    : "light";
}

/** The drawing's theme: the reader's choice, else the editor's. */
function drawingTheme(): ThemeName {
  return themePreference === "auto" ? editorTheme() : themePreference;
}

const SUN = '<svg viewBox="0 0 16 16" width="16" height="16" aria-hidden="true"><circle cx="8" cy="8" r="3" fill="none" stroke="currentColor" stroke-width="1.4"/><path d="M8 1v2M8 13v2M1 8h2M13 8h2M3 3l1.4 1.4M11.6 11.6 13 13M3 13l1.4-1.4M11.6 4.4 13 3" stroke="currentColor" stroke-width="1.4" stroke-linecap="round"/></svg>';
const MOON = '<svg viewBox="0 0 16 16" width="16" height="16" aria-hidden="true"><path d="M13.5 10.2A6 6 0 0 1 5.8 2.5a6 6 0 1 0 7.7 7.7Z" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linejoin="round"/></svg>';

const HORIZONTAL = '<svg viewBox="0 0 16 16" width="16" height="16" aria-hidden="true"><path d="M1.5 8h13M4.5 5 1.5 8l3 3M11.5 5l3 3-3 3" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round"/></svg>';
const VERTICAL = '<svg viewBox="0 0 16 16" width="16" height="16" aria-hidden="true"><path d="M8 1.5v13M5 4.5l3-3 3 3M5 11.5l3 3 3-3" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round"/></svg>';

const DOTS = '<path d="M3 3h.01M8 3h.01M13 3h.01M3 8h.01M8 8h.01M13 8h.01M3 13h.01M8 13h.01M13 13h.01" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"/>';
const GRID_ON = `<svg viewBox="0 0 16 16" width="16" height="16" aria-hidden="true">${DOTS}</svg>`;
const GRID_OFF = `<svg viewBox="0 0 16 16" width="16" height="16" aria-hidden="true"><g opacity="0.55">${DOTS}</g><path d="M2 14 14 2" stroke="currentColor" stroke-width="1.4" stroke-linecap="round"/></svg>`;

const backgroundGridShown = () => document.body.dataset.backgroundGrid !== "off";

/** Shows or hides the dots behind a drawing. Only the panel has them: an export never does. */
function showBackgroundGrid(shown: boolean): void {
  document.body.dataset.backgroundGrid = shown ? "on" : "off";
  backgroundGridButton.innerHTML = shown ? GRID_ON : GRID_OFF;
  backgroundGridButton.title = shown ? "Hide the background grid" : "Show the background grid";
  backgroundGridButton.setAttribute("aria-label", backgroundGridButton.title);
}

/** The direction button shows the direction the view reads in now. */
function showOrientation(): void {
  const current = rendered?.orientation;
  orientationButton.disabled = !current;
  orientationButton.innerHTML = current === "vertical" ? VERTICAL : HORIZONTAL;
  const next = current === "vertical" ? "left to right" : "top to bottom";
  orientationButton.title = current ? `Lay out ${next}` : "Switch layout direction";
  orientationButton.setAttribute("aria-label", orientationButton.title);
}

/** A Grid View is a table (SysML v2 9.2.20.2.5) and every other view kind a drawing. In a Sequence
 * View time runs down the page (9.2.20.2.7), so it has no direction to switch. */
function showControls(shown: "table" | "sequence" | "scene"): void {
  const table = shown === "table";
  canvas.hidden = table;
  gridRoot.hidden = !table;
  csvButton.hidden = !table;
  for (const button of canvasButtons) button.hidden = table;
  orientationButton.hidden = shown !== "scene";
  if (!table) {
    lastTable = undefined;
    columnsWindow.show(undefined);
  }
  if (shown !== "sequence") sequence.hide();
}

/** Whether a view is on screen for the buttons to act on. */
function enableViewButtons(enabled: boolean): void {
  for (const button of viewButtons) button.disabled = !enabled;
}

/** Canvas colours and the theme button follow the drawing's theme. */
function applyChromeTheme(): void {
  const theme = drawingTheme();
  gridTable.setTheme(theme);
  document.body.dataset.drawingTheme = theme;
  canvas.style.backgroundColor = TOKENS.themes[theme].canvas;
  canvas.style.setProperty("--fv-canvas", TOKENS.themes[theme].canvas);
  const next = theme === "dark" ? "light" : "dark";
  themeButton.innerHTML = theme === "dark" ? MOON : SUN;
  themeButton.title = `Switch to the ${next} theme`;
  themeButton.setAttribute("aria-label", themeButton.title);
}

async function fontBuffer(key: FontKey, extension: "woff" | "woff2"): Promise<ArrayBuffer> {
  const response = await fetch(fontUrl(key, extension));
  if (!response.ok) throw new Error(`Font ${FONT_FILES[key][1]} did not load (${response.status}).`);
  return response.arrayBuffer();
}

function loadMeasurer(): Promise<TextMeasurer> {
  measurer ??= Promise.all(FONT_KEYS.map(async (key) => [key, await fontBuffer(key, "woff")] as const))
    .then((entries) => createMeasurer(TOKENS, Object.fromEntries(entries) as Record<FontKey, ArrayBuffer>));
  return measurer;
}

function installFontFaces(): void {
  const style = document.createElement("style");
  style.textContent = fontFaceRules(TOKENS, (key) => fontUrl(key, "woff2"));
  document.head.appendChild(style);
}

function showStatus(text: string, busy: boolean): void {
  status.textContent = text;
  status.hidden = text.length === 0;
  status.classList.toggle("fv-busy", busy);
}

/** Keeps part of the drawing on screen: it cannot be dragged or zoomed out of reach. */
function clampView(): void {
  if (!rendered) return;
  const bounds = canvas.getBoundingClientRect();
  const width = rendered.width * view.scale;
  const height = rendered.height * view.scale;
  const keepX = Math.min(KEEP_VISIBLE, width, bounds.width / 2);
  const keepY = Math.min(KEEP_VISIBLE, height, bounds.height / 2);
  view.x = Math.min(bounds.width - keepX, Math.max(keepX - width, view.x));
  view.y = Math.min(bounds.height - keepY, Math.max(keepY - height, view.y));
}

function applyTransform(): void {
  clampView();
  stage.style.transform = `translate(${view.x}px, ${view.y}px) scale(${view.scale})`;
  // The dot grid moves and scales with the drawing, so a drag reads as moving over the canvas.
  const step = GRID * view.scale;
  canvas.style.backgroundSize = `${step}px ${step}px`;
  canvas.style.backgroundPosition = `${view.x}px ${view.y}px`;
  canvas.classList.toggle("fv-grid-off", step < 6);
  sequence.follow(view, canvas.getBoundingClientRect());
}

/** `opening` a view that only fits too small to read shows it from its top at its own size. */
function fit(opening = false): void {
  if (!rendered) return;
  const { width, height } = rendered;
  const bounds = canvas.getBoundingClientRect();
  if (bounds.width <= 0 || bounds.height <= 0) return;
  const across = Math.min(1, (bounds.width - 2 * FIT_MARGIN) / width);
  const scale = rendered.runsDown ? across : Math.min(across, (bounds.height - 2 * FIT_MARGIN) / height);
  fitted = !(opening && rendered.runsDown && scale < READABLE_SCALE);
  view.scale = fitted ? Math.min(MAX_SCALE, Math.max(MIN_SCALE, scale)) : 1;
  view.x = fitted ? (bounds.width - width * view.scale) / 2 : FIT_MARGIN;
  view.y = Math.max(FIT_MARGIN, (bounds.height - height * view.scale) / 2);
  applyTransform();
}

function zoomAt(px: number, py: number, scale: number): void {
  const next = Math.min(MAX_SCALE, Math.max(MIN_SCALE, scale));
  view.x = px - ((px - view.x) * next) / view.scale;
  view.y = py - ((py - view.y) * next) / view.scale;
  view.scale = next;
  fitted = false;
  applyTransform();
}

/** Wide invisible strokes under every edge line, so a thin line is easy to point at. */
function addEdgeHitAreas(): void {
  stage.querySelectorAll<SVGPathElement>(".vr-edge path[fill='none']").forEach((path) => {
    const hit = path.cloneNode(false) as SVGPathElement;
    hit.removeAttribute("stroke-dasharray");
    hit.setAttribute("class", "fv-hit");
    path.parentNode?.insertBefore(hit, path);
  });
}

function paint(): void {
  applyChromeTheme();
  if (!rendered) return;
  stage.innerHTML = rendered.paint({ theme: drawingTheme() });
  addEdgeHitAreas();
  hovered = undefined;
  showFocus();
  sequence.painted();
  sequence.follow(view, canvas.getBoundingClientRect());
}

/** The same view after the reader chose what to see of it. */
async function redraw(place: SequencePlace): Promise<void> {
  if (!lastRender) return;
  const where = () => {
    const box = typeof place === "object" ? stage.querySelector(place.keep)?.getBoundingClientRect() : undefined;
    return box && { x: box.left + box.width / 2, y: typeof place === "object" && place.by === "top" ? box.top : box.top + box.height / 2 };
  };
  const before = where();
  await draw(lastRender);
  if (place === "start") return fit(true);
  const after = where();
  if (fitted || !before || !after) return;
  if (typeof place === "object" && place.by === "centre") view.x += before.x - after.x;
  view.y += before.y - after.y;
  applyTransform();
}

/** The last view asked for, until it is on screen. */
let drawing: Promise<void> = Promise.resolve();

async function render(message: Extract<ForkViewHostMessage, { type: "render" }>): Promise<void> {
  picker.setCatalog(message.catalog, message.selectedHandle);
  viewName = nameOf(message.catalog, message.selectedHandle);
  await draw({ handle: message.selectedHandle, input: message.input, orientation: message.orientation ?? undefined });
}

function nameOf(catalog: ForkViewCatalog, handle: string): string {
  return catalog.views.find((option) => option.handle === handle)?.name ?? "view";
}

/** Takes the last view off the panel: the model has none to draw. */
function showEmpty(text: string): void {
  picker.setCatalog({ views: [], pinned: [], recent: [] });
  viewName = "view";
  clearDrawing(text);
}

/** The selected view could not be drawn: the picker names it, and no other drawing passes for it. */
function showFailed(message: Extract<ForkViewHostMessage, { type: "failed" }>): void {
  picker.setCatalog(message.catalog, message.selectedHandle);
  viewName = nameOf(message.catalog, message.selectedHandle);
  clearDrawing(message.text);
}

function clearDrawing(text: string): void {
  generation += 1; // A layout still running must not bring the view back.
  drawnHandle = undefined;
  lastRender = undefined;
  rendered = undefined;
  grid = undefined;
  clearHover();
  clearFocus();
  stage.replaceChildren();
  showControls("scene");
  enableViewButtons(false);
  showOrientation();
  showStatus(text, false);
}

async function lay(input: ViewInput, orientation: Orientation | undefined, measure: TextMeasurer): Promise<Drawing> {
  if (input.product.projection.kind === "sequence-view") {
    const { width, height } = sequence.show(input, { measure, theme: drawingTheme() });
    return { width, height, runsDown: true, paint: ({ page, ...options }) => sequence.draw({ measure, repeatNames: page, ...options }).svg };
  }
  const { scene, layout } = await renderView(input, { registry, measure, theme: drawingTheme(), orientation });
  return { width: layout.width, height: layout.height, orientation: scene.orientation, runsDown: false, paint: ({ page: _, ...options }) => paintScene(scene, layout, { registry, measure, ...options }) };
}

/** Lays out and paints one view input. A different view, or another direction, starts fitted;
 * an edit of the same view keeps where the reader is. */
async function draw(next: NonNullable<typeof lastRender>, refit = false): Promise<void> {
  const ticket = ++generation;
  try {
    const input = parseViewInput(next.input);
    if (isTable(input)) {
      const model = buildGrid(input);
      if (ticket !== generation) return;
      drawnHandle = next.handle;
      lastRender = next;
      rendered = undefined;
      grid = model;
      stage.replaceChildren();
      showControls("table");
      lastTable = { handle: next.handle, model };
      gridTable.show(model, next.handle);
      if (focus?.handle !== next.handle) clearFocus();
      showFocus();
      // Only a table that a rendering describes has columns to declare.
      const { content } = model;
      columnsWindow.show(input.product.elementTable && content.layout === "table" ? { handle: next.handle, name: viewName, table: content } : undefined);
      enableViewButtons(true);
      showStatus("", false);
      showOrientation();
      return;
    }
    const measure = await loadMeasurer();
    if (ticket !== generation) return;
    const drawing = await lay(input, next.orientation, measure);
    if (ticket !== generation) return;
    grid = undefined;
    showControls(input.product.projection.kind === "sequence-view" ? "sequence" : "scene");
    const newView = drawnHandle !== next.handle;
    if (focus?.handle !== next.handle) clearFocus();
    drawnHandle = next.handle;
    lastRender = next;
    rendered = drawing;
    paint();
    enableViewButtons(true);
    showStatus("", false);
    showOrientation();
    if (newView || refit || fitted) fit(newView);
    else applyTransform();
  } catch (error) {
    if (ticket !== generation) return;
    const text = `SysMVP could not draw this view: ${error instanceof Error ? error.message : String(error)}`;
    clearDrawing(text);
    vscode.postMessage({ type: "error", text });
  }
}

/** `@font-face` rules with the fonts inlined, for a self-contained SVG. */
async function embeddedFontCss(): Promise<string> {
  const embedded = await Promise.all(FONT_KEYS.map(async (key) => {
    const bytes = new Uint8Array(await fontBuffer(key, "woff2"));
    let binary = "";
    for (let index = 0; index < bytes.length; index += 0x8000) binary += String.fromCharCode(...bytes.subarray(index, index + 0x8000));
    return [key, `data:font/woff2;base64,${btoa(binary)}`] as const;
  }));
  const urls = Object.fromEntries(embedded) as Record<FontKey, string>;
  return fontFaceRules(TOKENS, (key) => urls[key]);
}

const exportName = () => viewName.replace(/[^\w.-]+/g, "_");

/** The view as a self-contained SVG, fonts inlined: the Grid View's table as the reader sees it
 * (its rows, columns and relationship kinds, in its order), any other view as drawn. */
async function viewSvg(transparent: boolean): Promise<string | undefined> {
  if (grid) {
    return gridToSvg(grid, { measure: await loadMeasurer(), theme: drawingTheme(), fontFaceCss: await embeddedFontCss(), transparent }, gridTable.selection());
  }
  const drawing = rendered;
  return drawing?.paint({ theme: drawingTheme(), fontFaceCss: await embeddedFontCss(), transparent, page: true });
}

async function exportSvg(): Promise<void> {
  const svg = await viewSvg(false);
  if (svg) vscode.postMessage({ type: "exportFile", content: svg, name: exportName(), format: "svg" });
}

function reportError(text: string): void {
  vscode.postMessage({ type: "error", text });
}

/** The largest side a canvas reliably holds; a bigger view is exported at a smaller scale. */
const MAX_CANVAS_SIDE = 16384;
/** Twice the drawn size, sharp on high-density screens and in printed documents. */
const PNG_SCALE = 2;

function base64(bytes: Uint8Array): string {
  let binary = "";
  for (let index = 0; index < bytes.length; index += 0x8000) binary += String.fromCharCode(...bytes.subarray(index, index + 0x8000));
  return btoa(binary);
}

/** The view rasterized at twice its size, as base64 PNG. */
async function exportPng(transparent: boolean): Promise<void> {
  const svg = await viewSvg(transparent);
  if (!svg) return;
  const size = /<svg[^>]*\swidth="([\d.]+)"[^>]*\sheight="([\d.]+)"/.exec(svg);
  if (!size) return reportError("The view has no size to export.");
  const [width, height] = [Number(size[1]), Number(size[2])];
  const scale = Math.min(PNG_SCALE, MAX_CANVAS_SIDE / Math.max(width, height));
  const image = new Image();
  image.src = `data:image/svg+xml;base64,${base64(new TextEncoder().encode(svg))}`;
  try {
    await image.decode();
  } catch {
    return reportError("The view could not be turned into an image.");
  }
  const raster = document.createElement("canvas");
  raster.width = Math.ceil(width * scale);
  raster.height = Math.ceil(height * scale);
  const context = raster.getContext("2d");
  if (!context) return reportError("The view could not be turned into an image.");
  context.scale(scale, scale);
  context.drawImage(image, 0, 0, width, height);
  const png = raster.toDataURL("image/png").slice("data:image/png;base64,".length);
  vscode.postMessage({ type: "exportFile", content: png, name: exportName(), format: "png" });
}

// Hover: the element under the pointer gets an outline (boxes, ports) or a coloured line (edges).
const HOVERABLE = ".vr-node, .vr-port, .vr-edge, .vr-flow-node";
let hovered: Element | undefined;

function clearHover(): void {
  stage.querySelectorAll(".fv-hot").forEach((element) => element.classList.remove("fv-hot"));
  stage.querySelectorAll(".fv-outline").forEach((outline) => outline.remove());
  hovered = undefined;
}

function outline(target: Element, svg: SVGSVGElement, kind?: "end" | "focus"): void {
  const box = (target as SVGGraphicsElement).getBBox();
  const end = kind === "end";
  const pad = end ? 2 : kind === "focus" ? 5 : 3;
  const rect = document.createElementNS("http://www.w3.org/2000/svg", "rect");
  rect.setAttribute("class", kind === "focus" ? "fv-focus" : end ? "fv-outline fv-end" : "fv-outline");
  rect.setAttribute("x", String(box.x - pad));
  rect.setAttribute("y", String(box.y - pad));
  rect.setAttribute("width", String(box.width + 2 * pad));
  rect.setAttribute("height", String(box.height + 2 * pad));
  rect.setAttribute("rx", end ? "4" : "7");
  // The box is in the element's own coordinates, and a Sequence View draws in moved groups, of
  // which that of the heads moves again as the reader scrolls.
  const over = target.closest<SVGGraphicsElement>(".vr-heads") ?? svg;
  const from = (target as SVGGraphicsElement).getScreenCTM();
  const to = over.getScreenCTM();
  if (from && to) {
    const { a, b, c, d, e, f } = to.inverse().multiply(from);
    rect.setAttribute("transform", `matrix(${a} ${b} ${c} ${d} ${e} ${f})`);
  }
  over.appendChild(rect);
}

/** The port or box an edge end names (`data-source` / `data-target`). */
function edgeEnd(id: string | null): Element | undefined {
  if (!id) return undefined;
  return Array.from(stage.querySelectorAll(".vr-port, .vr-node")).find((element) => element.getAttribute("data-id") === id);
}

function setHover(target: Element | undefined): void {
  if (target === hovered) return;
  clearHover();
  if (!target) return;
  hovered = target;
  target.classList.add("fv-hot");
  // A message of a Sequence View is drawn in two groups: its line and, over the lifelines, its label.
  if (target.classList.contains("vr-message")) {
    stage.querySelectorAll(`.vr-message[data-node="${target.getAttribute("data-node")}"]`).forEach((part) => part.classList.add("fv-hot"));
  }
  const svg = stage.querySelector("svg");
  if (!svg) return;
  if (target.classList.contains("vr-edge")) {
    // An edge lights its line, its labels (the `=` of a binding, flow pills, the interface's
    // name) and the ports or boxes at its two ends, so a small label is not lost in a large view.
    // A box end is outlined only when it is a port's: outlining a whole part is too much.
    for (const end of [edgeEnd(target.getAttribute("data-source")), edgeEnd(target.getAttribute("data-target"))]) {
      // The ends are lit lighter than the line, so the connection stays what stands out: only the
      // port's own square (its first shape) is outlined, not its name beside it.
      if (end?.classList.contains("vr-port")) outline(end.querySelector(":scope > rect") ?? end, svg, "end");
    }
    return;
  }
  outline(target, svg);
}

// Focus: what the reader looked for in the Model tree stays pointed out until a click, Escape or
// another view.
let focus: ForkViewFocus | undefined;

function clearFocus(): void {
  focus = undefined;
  showFocus();
}

/** Points the focused element out in the view on screen, and returns what stands for it there. */
function showFocus(): Element[] {
  stage.querySelectorAll(".fv-focus").forEach((mark) => mark.remove());
  stage.querySelectorAll(".fv-focused").forEach((element) => element.classList.remove("fv-focused"));
  const nodes = focus && focus.handle === drawnHandle ? lastRender?.input.product.projection.nodes : undefined;
  const keys = focus?.keys ?? [];
  if (grid) return gridTable.focus(nodes ? focusNodes(nodes, keys, (node) => gridTable.has(node)) : []);
  const svg = stage.querySelector("svg");
  if (!nodes || !svg) return [];
  // A box names itself on the lines that only say something of it, as its type.
  const drawn = (node: number) => {
    const all = [...stage.querySelectorAll(`[data-node="${node}"]`)];
    const shapes = all.filter((element) => !element.classList.contains("vr-edge"));
    return shapes.length > 0 ? shapes : all;
  };
  const targets = focusNodes(nodes, keys, (node) => drawn(node).length > 0).flatMap(drawn);
  for (const target of targets) {
    if (target.classList.contains("vr-edge")) target.classList.add("fv-focused");
    else outline(target, svg, "focus");
  }
  return targets;
}

/** Points an element out and brings it on screen, at a size that can be read. */
function focusOn(next: ForkViewFocus): void {
  focus = next;
  const targets = showFocus();
  if (targets.length === 0) {
    focus = undefined;
    vscode.postMessage({ type: "focusMissing", name: next.name });
    return;
  }
  if (grid) return targets[0].scrollIntoView({ block: "center", inline: "nearest" });
  const bounds = canvas.getBoundingClientRect();
  const boxes = targets.map((target) => target.getBoundingClientRect());
  const left = Math.min(...boxes.map((box) => box.left)) - bounds.left;
  const top = Math.min(...boxes.map((box) => box.top)) - bounds.top;
  const width = Math.max(...boxes.map((box) => box.right)) - bounds.left - left;
  const height = Math.max(...boxes.map((box) => box.bottom)) - bounds.top - top;
  // Never larger than what shows the whole element with some room around it.
  const room = Math.min((bounds.width * 0.8) / Math.max(1, width), (bounds.height * 0.8) / Math.max(1, height));
  const scale = Math.max(view.scale, Math.min(READABLE_SCALE, view.scale * room));
  const isInside = left >= 0 && top >= 0 && left + width <= bounds.width && top + height <= bounds.height;
  if (isInside && scale === view.scale) return;
  const [x, y] = [left + width / 2, top + height / 2];
  zoomAt(x, y, scale);
  view.x += bounds.width / 2 - x;
  view.y += bounds.height / 2 - y;
  applyTransform();
}

// Dropping an element of the Model tree on the view adds it. VS Code hands a drag over to a panel
// only while Shift is held, so the panel says so as soon as the drag starts.
const DROP_HINT_MS = 8000;
const dropHint = document.getElementById("fv-drop") as HTMLElement;
let dropTimer: ReturnType<typeof setTimeout> | undefined;
/** Whether what the reader took from the tree last can be dropped here. */
let canDrop = false;

function hideDropHint(): void {
  if (dropTimer) clearTimeout(dropTimer);
  dropTimer = undefined;
  dropHint.hidden = true;
  dropHint.classList.remove("fv-over");
}

function showDropHint(name: string | null): void {
  hideDropHint();
  canDrop = name !== null;
  if (name === null) return;
  const part = (tag: string, ...content: Array<string | Node>) => {
    const made = document.createElement(tag);
    made.append(...content);
    return made;
  };
  const before = part("span", "Hold ", part("kbd", "Shift"), " and drop here");
  before.className = "fv-before";
  const over = part("span", "Drop");
  over.className = "fv-dropping";
  dropHint.replaceChildren(before, over, " to add ", part("b", name), " to ", part("b", viewName));
  dropHint.hidden = false;
  // Nothing says when the drag ended elsewhere.
  dropTimer = setTimeout(hideDropHint, DROP_HINT_MS);
}

const isDroppable = (event: DragEvent) => canDrop && drawnHandle !== undefined && event.dataTransfer?.types.includes(TREE_DRAG_TYPE) === true;
for (const type of ["dragenter", "dragover"] as const) {
  document.addEventListener(type, (event) => {
    if (!isDroppable(event)) return;
    event.preventDefault();
    event.dataTransfer!.dropEffect = "copy";
    if (dropTimer) clearTimeout(dropTimer);
    dropHint.hidden = false;
    dropHint.classList.add("fv-over");
  });
}
document.addEventListener("dragleave", (event) => {
  if (!event.relatedTarget) hideDropHint();
});
document.addEventListener("drop", (event) => {
  hideDropHint();
  if (!isDroppable(event)) return;
  canDrop = false;
  event.preventDefault();
  vscode.postMessage({ type: "drop" });
});
// The pointer moves over the panel again once the drag is over.
document.addEventListener("pointermove", () => dropHint.hidden || hideDropHint());
gridRoot.addEventListener("click", (event) => {
  if ((event.target as Element).closest("[data-node]")) clearFocus();
});
window.addEventListener("focus", () => vscode.postMessage({ type: "used" }));

stage.addEventListener("pointerover", (event) => {
  if (press?.dragging) return;
  setHover((event.target as Element).closest(HOVERABLE) ?? undefined);
});
canvas.addEventListener("pointerleave", () => clearHover());

// Wheel zooms around the pointer.
canvas.addEventListener("wheel", (event) => {
  event.preventDefault();
  const bounds = canvas.getBoundingClientRect();
  zoomAt(event.clientX - bounds.left, event.clientY - bounds.top, view.scale * Math.exp(-event.deltaY * 0.0015));
}, { passive: false });

// Dragging anywhere pans the canvas; a press that does not move is a click, which opens the
// declaration of the element under it.
let press: { id: number; x: number; y: number; originX: number; originY: number; dragging: boolean } | undefined;
canvas.addEventListener("pointerdown", (event) => {
  if (event.button !== 0) return;
  press = { id: event.pointerId, x: event.clientX, y: event.clientY, originX: view.x, originY: view.y, dragging: false };
});
canvas.addEventListener("pointermove", (event) => {
  if (!press || event.pointerId !== press.id) return;
  const dx = event.clientX - press.x;
  const dy = event.clientY - press.y;
  if (!press.dragging) {
    if (Math.hypot(dx, dy) < DRAG_THRESHOLD) return;
    press.dragging = true;
    canvas.setPointerCapture(event.pointerId);
    canvas.classList.add("fv-dragging");
    clearHover();
  }
  view.x = press.originX + dx;
  view.y = press.originY + dy;
  fitted = false;
  applyTransform();
});
function endPress(event: PointerEvent, click: boolean): void {
  if (!press || event.pointerId !== press.id) return;
  const wasDrag = press.dragging;
  press = undefined;
  canvas.classList.remove("fv-dragging");
  if (canvas.hasPointerCapture(event.pointerId)) canvas.releasePointerCapture(event.pointerId);
  if (wasDrag || !click) return;
  clearFocus();
  const target = (event.target as Element).closest<SVGElement>("[data-node], [data-declared], [data-link]");
  if (sequence.click(event.target as Element)) return;
  const { node, declared, link } = target?.dataset ?? {};
  if (node !== undefined) vscode.postMessage({ type: "navigate", node: Number(node) });
  else if (declared !== undefined) vscode.postMessage({ type: "navigateSource", source: Number(declared) });
  else if (link !== undefined) vscode.postMessage({ type: "navigateLink", link: Number(link) });
}
canvas.addEventListener("pointerup", (event) => endPress(event, true));
canvas.addEventListener("pointercancel", (event) => endPress(event, false));

// Keyboard: + and - zoom, 0 fits, arrows pan.
canvas.addEventListener("keydown", (event) => {
  const bounds = canvas.getBoundingClientRect();
  const step = 48;
  switch (event.key) {
    case "+":
    case "=":
      zoomAt(bounds.width / 2, bounds.height / 2, view.scale * 1.2);
      break;
    case "-":
      zoomAt(bounds.width / 2, bounds.height / 2, view.scale / 1.2);
      break;
    case "0":
      fit();
      break;
    case "ArrowLeft":
    case "ArrowRight":
    case "ArrowUp":
    case "ArrowDown":
      view.x += event.key === "ArrowLeft" ? step : event.key === "ArrowRight" ? -step : 0;
      view.y += event.key === "ArrowUp" ? step : event.key === "ArrowDown" ? -step : 0;
      fitted = false;
      applyTransform();
      break;
    default:
      return;
  }
  event.preventDefault();
});

// The canvas fills the panel; a resize fits again while the reader has not moved the view.
new ResizeObserver(() => (fitted ? fit() : applyTransform())).observe(canvas);

const picker = createViewPicker({
  select: (handle) => vscode.postMessage({ type: "select", handle }),
  goToDeclaration: (handle) => vscode.postMessage({ type: "goToDeclaration", handle }),
  pin: (key, pinned) => vscode.postMessage({ type: "pin", key, pinned }),
  setFollow: (enabled) => vscode.postMessage({ type: "setFollow", enabled }),
  loadState: () => (vscode.getState() as { picker?: PickerState } | undefined)?.picker,
  saveState: (state) => vscode.setState({ ...(vscode.getState() as object | undefined), picker: state }),
});
document.getElementById("fv-fit")?.addEventListener("click", () => fit());
document.getElementById("fv-actual")?.addEventListener("click", () => {
  const bounds = canvas.getBoundingClientRect();
  zoomAt(bounds.width / 2, bounds.height / 2, 1);
});
themeButton.addEventListener("click", () => {
  themePreference = drawingTheme() === "dark" ? "light" : "dark";
  paint();
  vscode.postMessage({ type: "setTheme", theme: themePreference });
});
backgroundGridButton.addEventListener("click", () => {
  showBackgroundGrid(!backgroundGridShown());
  vscode.postMessage({ type: "setBackgroundGrid", shown: backgroundGridShown() });
});
document.getElementById("fv-export")?.addEventListener("click", () => void exportSvg());
// The panel asks whether the background stays, then answers with `exportPng`.
document.getElementById("fv-png")?.addEventListener("click", () => vscode.postMessage({ type: "choosePng" }));
csvButton.addEventListener("click", () => {
  if (grid) vscode.postMessage({ type: "exportFile", content: gridToCsv(grid, gridTable.selection()), name: exportName(), format: "csv" });
});
orientationButton.addEventListener("click", () => {
  const current = rendered?.orientation;
  if (!lastRender || !current) return;
  const orientation: Orientation = current === "vertical" ? "horizontal" : "vertical";
  void draw({ ...lastRender, orientation }, true);
  vscode.postMessage({ type: "setOrientation", handle: lastRender.handle, orientation });
});

// The editor theme changes the body classes; repaint without a new layout when it decides.
new MutationObserver(() => {
  if (themePreference === "auto") paint();
}).observe(document.body, { attributes: true, attributeFilter: ["class"] });

document.addEventListener("keydown", (event) => {
  const picking = document.getElementById("fv-popover")?.hidden === false;
  if (event.key !== "Escape" || picking || event.defaultPrevented) return;
  if (columnsWindow.escape()) event.preventDefault();
  else clearFocus();
});

window.addEventListener("message", (event: MessageEvent<ForkViewHostMessage>) => {
  const message = event.data;
  if (message.type === "render") drawing = render(message);
  else if (message.type === "empty") showEmpty(message.text);
  else if (message.type === "failed") showFailed(message);
  else if (message.type === "catalog") picker.setCatalog(message.catalog);
  else if (message.type === "follow") picker.setFollow(message.follow);
  else if (message.type === "drag") showDropHint(message.name);
  else if (message.type === "focus") void drawing.then(() => focusOn(message.focus));
  else if (message.type === "columns" || message.type === "columnsEdit") columnsWindow.receive(message);
  else if (message.type === "exportPng") void exportPng(message.transparent);
  else if (message.type === "backgroundGrid") showBackgroundGrid(message.shown);
  else if (message.type === "theme") {
    if (message.theme === themePreference) return;
    themePreference = message.theme;
    paint();
  } else showStatus(message.text, message.busy);
});

installFontFaces();
showControls("scene");
enableViewButtons(false);
applyChromeTheme();
showBackgroundGrid(backgroundGridShown());
showOrientation();
showStatus("Loading view…", true);
vscode.postMessage({ type: "ready" });
