// Grid View exports: CSV for spreadsheets and a static SVG for documents, both of the table as
// the reader sees it (the rows, columns and relationship kinds the panel shows, in its order).
// The SVG draws the view's «view» frame around the table, with the renderer's fonts and tokens.
import type { PlacedScene } from "../geometry.ts";
import { paintFrame } from "../paint/frame.ts";
import { attrs, esc, n } from "../paint/svg.ts";
import type { PaintContext } from "../registry.ts";
import type { TextMeasurer } from "../text.ts";
import { themeTokens, TOKENS, type TextRole, type ThemeName, type Tokens } from "../tokens.ts";
import { groupByType } from "./layout.ts";
import { cellKey, countRelationships, markKindOf, type GridMark, type GridModel, type MarkToken, type RelationshipMatrix } from "./model.ts";

/** What the reader sees: indexes into the model's rows (and columns), and the shown kinds. */
export interface GridSelection {
  rows: readonly number[];
  columns?: readonly number[];
  kinds?: ReadonlySet<string>;
  /** What the reader sees instead of a table, when a filter leaves nothing to list. */
  message?: string;
}

type WholeSelection = Required<Omit<GridSelection, "message">>;

/** Every row and column, grouped by element type in model order; traceability kinds only. */
export function defaultSelection(model: GridModel): WholeSelection {
  const content = model.content;
  if (content.layout === "table") return { rows: content.rows.map((_, index) => index), columns: [], kinds: new Set() };
  const grouped = (entries: RelationshipMatrix["rows"]) => groupByType(entries, entries.map((_, index) => index)).flatMap((group) => group.members);
  return {
    rows: grouped(content.rows),
    columns: grouped(content.columns),
    kinds: new Set(content.kinds.filter((kind) => kind.traceability).map((kind) => kind.key)),
  };
}

/** The marks of one cell that the selection shows. */
export function visibleMarks(matrix: RelationshipMatrix, row: number, column: number, kinds: ReadonlySet<string>): GridMark[] {
  return (matrix.cells.get(cellKey(row, column)) ?? []).filter((mark) => kinds.has(mark.kind));
}

/**
 * The relationships shown in `rows` and `columns`, each one once: between two elements that are
 * on both axes a relationship has a mark in the row of each end, and a connection has one for
 * every pair of its ends.
 */
export function shownRelationships(matrix: RelationshipMatrix, rows: readonly number[], columns: readonly number[], kinds: ReadonlySet<string>): GridMark[] {
  const shown = new Map<number, GridMark>();
  for (const row of rows) for (const column of columns) for (const mark of visibleMarks(matrix, row, column, kinds)) if (!shown.has(mark.relationship)) shown.set(mark.relationship, mark);
  return [...shown.values()];
}

interface VerdictLabel {
  sign: string;
  text: string;
}

/**
 * What a mark says about its satisfy's claim. A requirement written only in words has nothing to
 * evaluate, so its mark stays plain, like one of another relationship.
 */
function verdictLabel(mark: GridMark): VerdictLabel | undefined {
  const satisfaction = mark.satisfaction;
  if (!satisfaction || satisfaction.verdict === "not-run" || satisfaction.verdict === "no-constraint") return undefined;
  if (satisfaction.claimHolds === true) return { sign: "✓", text: "holds" };
  if (satisfaction.claimHolds === false) return { sign: "✗", text: "does not hold" };
  return { sign: "?", text: "not decided" };
}

/** Whether a mark is a satisfy whose claim the model's values contradict. */
export function isContradicted(mark: GridMark): boolean {
  return mark.satisfaction?.claimHolds === false;
}

/** How a mark looks in its cell. */
export interface MarkFace {
  /** The relationship's abbreviation: `sat`, `not sat`, `der`. */
  text: string;
  /** Whether the model's values back the claim (`✓`, `✗`, `?`), or nothing. */
  sign: string;
  /** Towards the end the relationship points at: the row's name or the column's. A connection
   * points at neither. */
  arrow: "row" | "column" | null;
  token: MarkToken | "unmetFill";
  /** Solid only for a claim the values contradict; a negated claim is an outline. */
  fill: "tint" | "solid" | "outline";
}

export function markFace(mark: GridMark): MarkFace {
  const kind = markKindOf(mark.kind);
  const contradicted = isContradicted(mark);
  return {
    text: kind.short,
    sign: verdictLabel(mark)?.sign ?? "",
    arrow: !mark.directed ? null : mark.forward ? "column" : "row",
    token: contradicted ? "unmetFill" : kind.token,
    fill: contradicted ? "solid" : mark.kind === "not-satisfy" ? "outline" : "tint",
  };
}

/** `→ satisfy (holds)`: a mark as words, the arrow pointing from the relationship's source, if it has one. */
export function markText(mark: GridMark): string {
  const verdict = verdictLabel(mark);
  return `${mark.directed ? (mark.forward ? "→ " : "← ") : ""}${markKindOf(mark.kind).label}${verdict ? ` (${verdict.text})` : ""}`;
}

function csvField(value: string): string {
  return /[",\r\n]/.test(value) ? `"${value.replace(/"/g, '""')}"` : value;
}

/**
 * The table as CSV (RFC 4180, CRLF, UTF-8 with a byte order mark so spreadsheet programs read
 * the accents). A matrix gets a trace count per row and per column, and in the corner its number of
 * relationships; a cell lists its marks. A selection without a table is its message.
 */
export function gridToCsv(model: GridModel, selection: GridSelection = defaultSelection(model)): string {
  const content = model.content;
  const lines: string[][] = [];
  if (selection.message) lines.push([selection.message]);
  else if (content.layout === "table") {
    lines.push(content.columns.map((column) => column.title));
    for (const row of selection.rows) lines.push(content.rows[row].cells);
  } else {
    const columns = selection.columns ?? content.columns.map((_, index) => index);
    const kinds = selection.kinds ?? defaultSelection(model).kinds;
    lines.push(["ID", "Name", ...columns.map((column) => content.columns[column].text), "Traces"]);
    const inColumn = columns.map((): GridMark[] => []);
    for (const row of selection.rows) {
      const entry = content.rows[row];
      const inRow: GridMark[] = [];
      const cells = columns.map((column, position) => {
        const marks = visibleMarks(content, row, column, kinds);
        inRow.push(...marks);
        inColumn[position].push(...marks);
        return marks.map(markText).join("; ");
      });
      lines.push([entry.id ?? "", entry.name, ...cells, String(countRelationships(inRow))]);
    }
    lines.push(["", "Traces", ...inColumn.map((marks) => String(countRelationships(marks))), String(shownRelationships(content, selection.rows, columns, kinds).length)]);
  }
  return `\uFEFF${lines.map((line) => line.map(csvField).join(",")).join("\r\n")}\r\n`;
}

export interface GridSvgOptions {
  measure: TextMeasurer;
  theme: ThemeName;
  tokens?: Tokens;
  /** `@font-face` rules to embed, for a self-contained file. */
  fontFaceCss?: string;
  /** Leave the canvas unpainted, for an image placed on a slide or page of another colour. */
  transparent?: boolean;
}

/** `text` cut to `width` with an ellipsis. */
function fit(text: string, width: number, role: TextRole, measure: TextMeasurer): string {
  if (measure.width(text, role) <= width) return text;
  let cut = text;
  while (cut.length > 1 && measure.width(`${cut}…`, role) > width) cut = cut.slice(0, -1);
  return `${cut}…`;
}

/** Words of `text` wrapped to `width`, keeping the authored line breaks. */
function wrap(text: string, width: number, role: TextRole, measure: TextMeasurer): string[] {
  const lines: string[] = [];
  for (const paragraph of text.split(/\r?\n/)) {
    let line = "";
    for (const word of paragraph.split(/\s+/).filter(Boolean)) {
      const next = line ? `${line} ${word}` : word;
      if (line && measure.width(next, role) > width) {
        lines.push(line);
        line = word;
      } else line = next;
    }
    lines.push(line);
  }
  return lines;
}

function textAt(text: string, x: number, baseline: number, role: TextRole, fill: string, tokens: Tokens, extra: Record<string, string | number> = {}): string {
  if (!text) return "";
  const style = tokens.text[role];
  const family = style.family === "mono" ? `${tokens.font.mono}, monospace` : `${tokens.font.sans}, sans-serif`;
  return `<text ${attrs({ x, y: baseline, "font-family": family, "font-size": style.size, "font-weight": style.weight, fill, ...extra })} xml:space="preserve">${esc(text)}</text>`;
}

/** The baseline that centres a line of `role` in a box. */
function baselineIn(y: number, height: number, role: TextRole, tokens: Tokens): number {
  const { size } = tokens.text[role];
  return y + (height - size) / 2 + size * 0.8;
}

interface MatrixPen {
  left: number;
  top: number;
  tokens: Tokens;
  grid: Tokens["themes"][ThemeName]["grid"];
  measure: TextMeasurer;
}

const ARROW = { row: { width: 5, height: 8 }, column: { width: 8, height: 5 } };
const MARK_GAP = 4;
const TINT = 0.17;

/** The matrix as the panel shows it: grouped axes, filled cells, one band per relationship. */
function drawMatrix(content: RelationshipMatrix, selection: WholeSelection, pen: MatrixPen): { parts: string[]; width: number; height: number } {
  const { left, top, tokens, grid, measure } = pen;
  const s = tokens.space;
  const { kinds } = selection;
  const baseline = (y: number, height: number, role: TextRole) => baselineIn(y, height, role, tokens);
  const rect = (x: number, y: number, width: number, height: number, fill: string, extra: Record<string, string | number> = {}) => `<rect ${attrs({ x, y, width, height, fill, ...extra })}/>`;
  const line = (x1: number, y1: number, x2: number, y2: number, stroke: string, width = 1) => `<line ${attrs({ x1, y1, x2, y2, stroke, "stroke-width": width })}/>`;
  const contentW = (face: MarkFace) => (face.arrow ? ARROW[face.arrow].width + MARK_GAP : 0) + measure.width(face.text, "gridMark") + (face.sign ? MARK_GAP + measure.width(face.sign, "gridMark") : 0);

  // Measure: a column is as wide as its widest mark, a row as tall as its fullest cell.
  const columnGroups = groupByType(content.columns, selection.columns);
  const rowGroups = groupByType(content.rows, selection.rows);
  const columns = columnGroups.flatMap((group) => group.members);
  const rows = rowGroups.flatMap((group) => group.members);
  const marksAt = new Map(rows.map((row) => [row, columns.map((column) => visibleMarks(content, row, column, kinds))]));
  const faces = new Map(rows.map((row) => [row, marksAt.get(row)!.map((marks) => marks.map(markFace))]));
  const idW = Math.max(0, ...rows.map((row) => (content.rows[row].id ? measure.width(content.rows[row].id!, "gridId") : 0)));
  const nameW = Math.max(measure.width("Traces", "gridHeader"), ...rows.map((row) => measure.width(content.rows[row].name, "gridCell")));
  const labelW = Math.min(s.gridRowLabelMaxW, (idW > 0 ? idW + 8 : 0) + nameW) + 2 * s.gridPadX;
  const widths = columns.map((_, position) => Math.ceil(Math.max(s.gridCellW, ...rows.flatMap((row) => faces.get(row)![position].map((face) => contentW(face) + 2 * (s.gridMarkPadX + s.gridMarkGap))))));
  // A group's title needs its room too: the group's last column takes what is missing.
  let at = 0;
  for (const group of columnGroups) {
    const last = at + group.members.length - 1;
    const room = widths.slice(at, last + 1).reduce((sum, width) => sum + width, 0);
    widths[last] += Math.max(0, Math.ceil(measure.width(group.type, "gridHeader") + 2 * s.gridMarkPadX) - room);
    at = last + 1;
  }
  const xs = widths.reduce<number[]>((edges, width) => [...edges, edges[edges.length - 1] + width], [left + labelW]);
  const countX = xs[xs.length - 1];
  const width = countX + s.gridCellW - left;
  const nameH = Math.min(s.gridColumnLabelMaxH, Math.max(60, ...columns.map((column) => {
    const entry = content.columns[column];
    return (entry.id ? measure.width(`${entry.id} `, "gridId") : 0) + measure.width(entry.name, "gridHeader") + 1;
  }))) + 2 * s.gridHeaderPadY;
  const headH = s.gridGroupH + nameH;
  const bands = rowGroups.length > 1;
  const heightOf = (row: number) => {
    const most = Math.max(0, ...faces.get(row)!.map((marks) => marks.length));
    return Math.max(s.gridCellH, most * s.gridMarkH + (most + 1) * s.gridMarkGap);
  };
  const bodyH = rows.reduce((sum, row) => sum + heightOf(row), 0) + (bands ? rowGroups.length * s.gridGroupH : 0);
  const height = headH + bodyH + s.gridCellH;
  const right = left + width;
  const totals = columns.map((_, position) => countRelationships(rows.flatMap((row) => marksAt.get(row)![position])));

  // Fills go under the rules, marks and text over them.
  const fills = [
    rect(left, top, width, height, grid.fill, { stroke: grid.strongRule }),
    rect(left, top, width, headH, grid.headerFill),
    rect(left, top + headH + bodyH, width, s.gridCellH, grid.headerFill),
  ];
  const rules: string[] = [];
  const over: string[] = [];

  columns.forEach((column, position) => {
    const entry = content.columns[column];
    const gap = content.complete && totals[position] === 0;
    const y = top + s.gridGroupH;
    if (gap) fills.push(rect(xs[position], y, widths[position], nameH, grid.gapFill));
    const x = xs[position] + widths[position] / 2 + tokens.text.gridHeader.size * 0.35;
    const by = top + headH - s.gridHeaderPadY;
    const idText = entry.id ? `${entry.id} ` : "";
    const idWidth = idText ? measure.width(idText, "gridId") : 0;
    over.push(`<g transform="rotate(-90 ${n(x)} ${n(by)})">${textAt(idText, x, by, "gridId", gap ? grid.gapText : grid.idText, tokens)}${textAt(fit(entry.name, nameH - 2 * s.gridHeaderPadY - idWidth, "gridHeader", measure), x + idWidth, by, "gridHeader", gap ? grid.gapText : grid.headerText, tokens)}</g>`);
    rules.push(line(xs[position], y, xs[position], top + height, grid.rule));
  });
  rules.push(line(left + labelW, top + s.gridGroupH, right, top + s.gridGroupH, grid.rule));
  at = 0;
  for (const group of columnGroups) {
    const end = at + group.members.length;
    over.push(textAt(group.type, (xs[at] + xs[end]) / 2, baseline(top, s.gridGroupH, "gridHeader"), "gridHeader", grid.muted, tokens, { "text-anchor": "middle" }));
    rules.push(line(xs[at], top, xs[at], top + height, grid.strongRule, 2));
    at = end;
  }
  rules.push(line(countX, top, countX, top + height, grid.strongRule));
  const tracesX = countX + s.gridCellW / 2 + 4;
  const tracesY = top + headH - s.gridHeaderPadY;
  over.push(textAt("Traces", tracesX, tracesY, "gridHeader", grid.muted, tokens, { transform: `rotate(-90 ${n(tracesX)} ${n(tracesY)})` }));

  let y = top + headH;
  for (const group of rowGroups) {
    if (bands) {
      // The band covers the column rules: it belongs to no column.
      over.push(rect(left, y, width, s.gridGroupH, grid.headerFill), line(left, y, right, y, grid.rule), textAt(group.type, left + s.gridPadX, baseline(y, s.gridGroupH, "gridHeader"), "gridHeader", grid.muted, tokens));
      y += s.gridGroupH;
    }
    for (const row of group.members) {
      const entry = content.rows[row];
      const rowH = heightOf(row);
      const marks = faces.get(row)!;
      const count = countRelationships(marksAt.get(row)!.flat());
      const gap = content.complete && count === 0;
      if (gap) fills.push(rect(left, y, labelW, rowH, grid.gapFill));
      rules.push(line(left, y, right, y, grid.rule));
      let x = left + s.gridPadX;
      if (entry.id) {
        over.push(textAt(entry.id, x, baseline(y, rowH, "gridId"), "gridId", gap ? grid.gapText : grid.idText, tokens));
        x += idW + 8;
      }
      over.push(textAt(fit(entry.name, left + labelW - s.gridPadX - x, "gridCell", measure), x, baseline(y, rowH, "gridCell"), "gridCell", gap ? grid.gapText : grid.headerText, tokens));
      marks.forEach((cell, position) => {
        const markH = (rowH - (cell.length + 1) * s.gridMarkGap) / cell.length;
        cell.forEach((face, index) => {
          const box = { x: xs[position] + s.gridMarkGap, y: y + s.gridMarkGap + index * (markH + s.gridMarkGap), width: widths[position] - 2 * s.gridMarkGap, height: markH };
          over.push(...drawMark(face, box, contentW(face), pen));
        });
      });
      over.push(textAt(String(count), countX + s.gridCellW / 2, baseline(y, rowH, "gridCell"), "gridCell", gap ? grid.gapText : grid.muted, tokens, { "text-anchor": "middle" }));
      y += rowH;
    }
  }
  over.push(textAt("Traces", left + s.gridPadX, baseline(y, s.gridCellH, "gridHeader"), "gridHeader", grid.muted, tokens));
  totals.forEach((total, position) => {
    over.push(textAt(String(total), xs[position] + widths[position] / 2, baseline(y, s.gridCellH, "gridCell"), "gridCell", content.complete && total === 0 ? grid.gapText : grid.muted, tokens, { "text-anchor": "middle" }));
  });
  rules.push(line(left, y, right, y, grid.strongRule), line(left, top + headH, right, top + headH, grid.strongRule));
  return { parts: [...fills, ...rules, ...over], width, height };
}

function drawMark(face: MarkFace, box: { x: number; y: number; width: number; height: number }, contentWidth: number, pen: MatrixPen): string[] {
  const { grid, tokens, measure } = pen;
  const color = grid[face.token];
  const ink = face.fill === "solid" ? grid.unmetText : color;
  const parts: string[] = [];
  if (face.fill === "outline") parts.push(`<rect ${attrs({ x: box.x + 0.75, y: box.y + 0.75, width: box.width - 1.5, height: box.height - 1.5, fill: grid.fill, stroke: color, "stroke-width": 1.5 })}/>`);
  else parts.push(`<rect ${attrs({ ...box, fill: color, "fill-opacity": face.fill === "solid" ? 1 : TINT })}/>`);
  let x = box.x + (box.width - contentWidth) / 2;
  if (face.arrow) {
    const { width, height } = ARROW[face.arrow];
    const middle = box.y + box.height / 2;
    const points = face.arrow === "row" ? [[x, middle], [x + width, middle - height / 2], [x + width, middle + height / 2]] : [[x + width / 2, middle - height / 2], [x + width, middle + height / 2], [x, middle + height / 2]];
    parts.push(`<polygon ${attrs({ points: points.map(([px, py]) => `${n(px)},${n(py)}`).join(" "), fill: ink })}/>`);
    x += width + MARK_GAP;
  }
  const y = baselineIn(box.y, box.height, "gridMark", tokens);
  parts.push(textAt(face.text, x, y, "gridMark", ink, tokens));
  if (face.sign) parts.push(textAt(face.sign, x + measure.width(face.text, "gridMark") + MARK_GAP, y, "gridMark", ink, tokens));
  return parts;
}

/** The table as a static SVG inside the view's frame. */
export function gridToSvg(model: GridModel, options: GridSvgOptions, selection: GridSelection = defaultSelection(model)): string {
  const tokens = options.tokens ?? TOKENS;
  const { measure } = options;
  const theme = themeTokens(tokens, options.theme);
  const grid = theme.grid;
  const s = tokens.space;
  const context: PaintContext = { tokens, measure, theme, idPrefix: "vr-" };
  const frame = model.frame;
  const rows = [...frame.specification, ...frame.warnings];
  const body = rows.reduce((sum, line) => sum + measure.lineHeightOf(line), 0);
  const header = s.frameTabH + (rows.length > 0 ? body + 2 * s.frameSpecPadY : 0) + s.frameSpecGap;
  const left = s.frameInset + s.framePad;
  const top = s.frameInset + header + s.framePad;
  const baseline = (y: number, height: number, role: TextRole) => baselineIn(y, height, role, tokens);
  const parts: string[] = [];
  let tableWidth: number;
  let tableHeight: number;
  const content = model.content;
  if (selection.message) {
    tableWidth = measure.width(selection.message, "gridCell");
    tableHeight = s.gridCellH;
    parts.push(textAt(selection.message, left, baseline(top, tableHeight, "gridCell"), "gridCell", grid.muted, tokens));
  } else if (content.layout === "table") {
    const shown = selection.rows.map((row) => content.rows[row]);
    const widths = content.columns.map((column, position) => {
      const role: TextRole = column.role === "id" ? "gridId" : "gridCell";
      const widest = Math.max(measure.width(column.title, "gridHeader"), ...shown.map((row) => Math.max(0, ...row.cells[position].split(/\r?\n/).map((line) => measure.width(line, role)))));
      return Math.min(widest, column.role === "text" ? s.gridTextMaxW : s.gridRowLabelMaxW) + 2 * s.gridPadX;
    });
    const lineH = measure.lineHeight("gridCell");
    const headH = measure.lineHeight("gridHeader") + 2 * s.gridHeaderPadY;
    const rowLines = shown.map((row) => row.cells.map((cell, position) => (content.columns[position].role === "text" ? wrap(cell, widths[position] - 2 * s.gridPadX, "gridCell", measure) : [fit(cell, widths[position] - 2 * s.gridPadX, content.columns[position].role === "id" ? "gridId" : "gridCell", measure)])));
    const heights = rowLines.map((cells) => Math.max(s.gridCellH, ...cells.map((lines) => lines.length * lineH + 2 * 6)));
    tableWidth = widths.reduce((sum, width) => sum + width, 0);
    tableHeight = headH + heights.reduce((sum, height) => sum + height, 0);
    parts.push(`<rect ${attrs({ x: left, y: top, width: tableWidth, height: tableHeight, fill: grid.fill, stroke: grid.strongRule })}/>`);
    parts.push(`<rect ${attrs({ x: left, y: top, width: tableWidth, height: headH, fill: grid.headerFill })}/>`);
    let x = left;
    content.columns.forEach((column, position) => {
      parts.push(textAt(column.title, x + s.gridPadX, baseline(top, headH, "gridHeader"), "gridHeader", grid.headerText, tokens));
      x += widths[position];
    });
    let y = top + headH;
    rowLines.forEach((cells, index) => {
      if (index % 2 === 1) parts.push(`<rect ${attrs({ x: left, y, width: tableWidth, height: heights[index], fill: grid.stripe })}/>`);
      parts.push(`<line ${attrs({ x1: left, y1: y, x2: left + tableWidth, y2: y, stroke: grid.rule })}/>`);
      let cellX = left;
      cells.forEach((lines, position) => {
        const role = content.columns[position].role;
        const textRole: TextRole = role === "id" ? "gridId" : "gridCell";
        const fill = role === "id" ? grid.idText : role === "name" ? grid.headerText : grid.text;
        lines.forEach((line, lineIndex) => parts.push(textAt(line, cellX + s.gridPadX, baseline(y + 6 + lineIndex * lineH, lineH, textRole), textRole, fill, tokens)));
        cellX += widths[position];
      });
      y += heights[index];
    });
    let lineX = left;
    for (const width of widths.slice(0, -1)) {
      lineX += width;
      parts.push(`<line ${attrs({ x1: lineX, y1: top, x2: lineX, y2: top + tableHeight, stroke: grid.rule })}/>`);
    }
  } else {
    const drawn = drawMatrix(content, { ...defaultSelection(model), ...selection }, { left, top, tokens, grid, measure });
    tableWidth = drawn.width;
    tableHeight = drawn.height;
    parts.push(...drawn.parts);
  }
  const frameWidth = Math.max(tableWidth + 2 * s.framePad, measure.lineWidth(frame.title) + 2 * s.frameTabPadX + 8, ...rows.map((line) => measure.lineWidth(line) + 2 * s.frameTabPadX));
  const width = Math.ceil(frameWidth + 2 * s.frameInset);
  const height = Math.ceil(top + tableHeight + s.framePad + s.frameInset);
  const placed = { width, height, frame: { x: s.frameInset, y: s.frameInset, width: width - 2 * s.frameInset, height: height - 2 * s.frameInset }, frameHeaderHeight: header, nodes: [], edges: [] } satisfies PlacedScene;
  const style = options.fontFaceCss ? `<defs><style>${options.fontFaceCss}</style></defs>` : "";
  return [
    `<svg xmlns="http://www.w3.org/2000/svg" ${attrs({ width, height, viewBox: `0 0 ${width} ${height}`, "data-theme": options.theme, "data-view-kind": "grid-view" })}>`,
    style,
    options.transparent ? "" : `<rect class="vr-canvas" ${attrs({ width, height, fill: theme.canvas })}/>`,
    paintFrame(frame, placed, context),
    ...parts.filter(Boolean),
    "</svg>",
    "",
  ].join("\n");
}
