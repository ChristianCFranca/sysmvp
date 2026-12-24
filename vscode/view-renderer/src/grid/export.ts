// Grid View exports: CSV for spreadsheets and a static SVG for documents, both of the table as
// the reader sees it (the rows, columns and relationship kinds the panel shows, in its order).
// The SVG draws the view's «view» frame around the table, with the renderer's fonts and tokens.
import type { PlacedScene } from "../geometry.ts";
import { paintFrame } from "../paint/frame.ts";
import { attrs, esc, n } from "../paint/svg.ts";
import type { PaintContext } from "../registry.ts";
import type { TextMeasurer } from "../text.ts";
import { themeTokens, TOKENS, type TextRole, type ThemeName, type Tokens } from "../tokens.ts";
import { cellKey, markKindOf, type GridMark, type GridModel, type RelationshipMatrix } from "./model.ts";

/** What the reader sees: indexes into the model's rows (and columns), and the shown kinds. */
export interface GridSelection {
  rows: readonly number[];
  columns?: readonly number[];
  kinds?: ReadonlySet<string>;
}

/** Every row, column and kind, in model order; traceability kinds only. */
export function defaultSelection(model: GridModel): Required<GridSelection> {
  const content = model.content;
  const rows = content.rows.map((_, index) => index);
  if (content.layout === "table") return { rows, columns: [], kinds: new Set() };
  return {
    rows,
    columns: content.columns.map((_, index) => index),
    kinds: new Set(content.kinds.filter((kind) => kind.traceability).map((kind) => kind.key)),
  };
}

/** The marks of one cell that the selection shows. */
export function visibleMarks(matrix: RelationshipMatrix, row: number, column: number, kinds: ReadonlySet<string>): GridMark[] {
  return (matrix.cells.get(cellKey(row, column)) ?? []).filter((mark) => kinds.has(mark.kind));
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

/** The sign a mark shows for its verdict, or nothing. */
export function verdictSign(mark: GridMark): string {
  return verdictLabel(mark)?.sign ?? "";
}

/** Whether a mark is a satisfy whose claim the model's values contradict. */
export function isContradicted(mark: GridMark): boolean {
  return mark.satisfaction?.claimHolds === false;
}

/** `→ satisfy (holds)`: a mark as words, the arrow pointing from the relationship's source. */
export function markText(mark: GridMark): string {
  const verdict = verdictLabel(mark);
  return `${mark.forward ? "→" : "←"} ${markKindOf(mark.kind).label}${verdict ? ` (${verdict.text})` : ""}`;
}

function csvField(value: string): string {
  return /[",\r\n]/.test(value) ? `"${value.replace(/"/g, '""')}"` : value;
}

/**
 * The table as CSV (RFC 4180, CRLF, UTF-8 with a byte order mark so spreadsheet programs read
 * the accents). A matrix gets a trace count per row and per column; a cell lists its marks.
 */
export function gridToCsv(model: GridModel, selection: GridSelection = defaultSelection(model)): string {
  const content = model.content;
  const lines: string[][] = [];
  if (content.layout === "table") {
    lines.push(content.columns.map((column) => column.title));
    for (const row of selection.rows) lines.push(content.rows[row].cells);
  } else {
    const columns = selection.columns ?? content.columns.map((_, index) => index);
    const kinds = selection.kinds ?? defaultSelection(model).kinds;
    lines.push(["ID", "Name", ...columns.map((column) => content.columns[column].text), "Traces"]);
    const totals = columns.map(() => 0);
    for (const row of selection.rows) {
      const entry = content.rows[row];
      let count = 0;
      const cells = columns.map((column, position) => {
        const marks = visibleMarks(content, row, column, kinds);
        count += marks.length;
        totals[position] += marks.length;
        return marks.map(markText).join("; ");
      });
      lines.push([entry.id ?? "", entry.name, ...cells, String(count)]);
    }
    lines.push(["", "Traces", ...totals.map(String), String(totals.reduce((sum, value) => sum + value, 0))]);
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
  const baseline = (y: number, height: number, role: TextRole) => y + (height - tokens.text[role].size) / 2 + tokens.text[role].size * 0.8;
  const parts: string[] = [];
  let tableWidth: number;
  let tableHeight: number;
  const content = model.content;
  if (content.layout === "table") {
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
    const columns = selection.columns ?? content.columns.map((_, index) => index);
    const kinds = selection.kinds ?? defaultSelection(model).kinds;
    const shownRows = selection.rows;
    const idW = Math.max(0, ...shownRows.map((row) => (content.rows[row].id ? measure.width(content.rows[row].id!, "gridId") : 0)));
    const nameW = Math.max(measure.width("Traces", "gridHeader"), ...shownRows.map((row) => measure.width(content.rows[row].name, "gridCell")));
    const labelW = Math.min(s.gridRowLabelMaxW, (idW > 0 ? idW + 8 : 0) + nameW) + 2 * s.gridPadX;
    const columnText = (column: number) => content.columns[column];
    const headH = Math.min(s.gridColumnLabelMaxH, Math.max(60, ...columns.map((column) => {
      const entry = columnText(column);
      return (entry.id ? measure.width(`${entry.id} `, "gridId") : 0) + measure.width(entry.name, "gridHeader") + 1;
    }))) + 2 * s.gridHeaderPadY;
    const cellW = s.gridCellW;
    const cellH = s.gridCellH;
    const countW = cellW;
    tableWidth = labelW + columns.length * cellW + countW;
    tableHeight = headH + (shownRows.length + 1) * cellH;
    const columnTotals = columns.map((column) => shownRows.reduce((sum, row) => sum + visibleMarks(content, row, column, kinds).length, 0));
    parts.push(`<rect ${attrs({ x: left, y: top, width: tableWidth, height: tableHeight, fill: grid.fill, stroke: grid.strongRule })}/>`);
    parts.push(`<rect ${attrs({ x: left, y: top, width: tableWidth, height: headH, fill: grid.headerFill })}/>`);
    columns.forEach((column, position) => {
      const x = left + labelW + position * cellW;
      if (content.complete && columnTotals[position] === 0) parts.push(`<rect ${attrs({ x, y: top, width: cellW, height: headH, fill: grid.gapFill })}/>`);
      const entry = columnText(column);
      const room = headH - 2 * s.gridHeaderPadY;
      const cx = x + cellW / 2 + tokens.text.gridHeader.size * 0.35;
      const by = top + headH - s.gridHeaderPadY;
      const idText = entry.id ? `${entry.id} ` : "";
      const idWidth = idText ? measure.width(idText, "gridId") : 0;
      const gap = content.complete && columnTotals[position] === 0;
      parts.push(`<g transform="rotate(-90 ${n(cx)} ${n(by)})">${textAt(idText, cx, by, "gridId", gap ? grid.gapText : grid.idText, tokens)}${textAt(fit(entry.name, room - idWidth, "gridHeader", measure), cx + idWidth, by, "gridHeader", gap ? grid.gapText : grid.headerText, tokens)}</g>`);
    });
    parts.push(textAt("Traces", left + labelW + columns.length * cellW + cellW / 2, top + headH - s.gridHeaderPadY, "gridHeader", grid.muted, tokens, { "text-anchor": "start", transform: `rotate(-90 ${n(left + labelW + columns.length * cellW + cellW / 2 + 4)} ${n(top + headH - s.gridHeaderPadY)})` }));
    shownRows.forEach((row, index) => {
      const y = top + headH + index * cellH;
      const entry = content.rows[row];
      let count = 0;
      const marks: string[] = [];
      columns.forEach((column, position) => {
        const shown = visibleMarks(content, row, column, kinds);
        count += shown.length;
        if (shown.length === 0) return;
        // A contradicted claim must not hide behind another mark of its cell.
        const first = shown.find(isContradicted) ?? shown[0];
        const kind = markKindOf(first.kind);
        const contradicted = isContradicted(first);
        const text = `${first.forward ? "→" : "←"}${kind.short}${verdictSign(first)}${shown.length > 1 ? `+${shown.length - 1}` : ""}`;
        const color = contradicted ? grid.unmetFill : grid[kind.token];
        const width = Math.min(cellW - 4, measure.width(text, "gridMark") + 2 * s.gridMarkPadX);
        const x = left + labelW + position * cellW + (cellW - width) / 2;
        marks.push(`<rect ${attrs({ x, y: y + (cellH - s.gridMarkH) / 2, width, height: s.gridMarkH, rx: 3, fill: color, "fill-opacity": contradicted ? 1 : 0.14, stroke: color, "stroke-width": 1 })}/>`);
        marks.push(textAt(text, x + width / 2, baseline(y, cellH, "gridMark"), "gridMark", contradicted ? grid.unmetText : color, tokens, { "text-anchor": "middle" }));
      });
      const gap = content.complete && count === 0;
      if (gap) parts.push(`<rect ${attrs({ x: left, y, width: labelW, height: cellH, fill: grid.gapFill })}/>`);
      else if (index % 2 === 1) parts.push(`<rect ${attrs({ x: left, y, width: tableWidth, height: cellH, fill: grid.stripe })}/>`);
      parts.push(`<line ${attrs({ x1: left, y1: y, x2: left + tableWidth, y2: y, stroke: grid.rule })}/>`);
      let x = left + s.gridPadX;
      if (entry.id) {
        parts.push(textAt(entry.id, x, baseline(y, cellH, "gridId"), "gridId", gap ? grid.gapText : grid.idText, tokens));
        x += idW + 8;
      }
      parts.push(textAt(fit(entry.name, left + labelW - s.gridPadX - x, "gridCell", measure), x, baseline(y, cellH, "gridCell"), "gridCell", gap ? grid.gapText : grid.headerText, tokens));
      parts.push(...marks);
      parts.push(textAt(String(count), left + labelW + columns.length * cellW + countW / 2, baseline(y, cellH, "gridCell"), "gridCell", gap ? grid.gapText : grid.muted, tokens, { "text-anchor": "middle" }));
    });
    const totalsY = top + headH + shownRows.length * cellH;
    parts.push(`<rect ${attrs({ x: left, y: totalsY, width: tableWidth, height: cellH, fill: grid.headerFill })}/>`);
    parts.push(`<line ${attrs({ x1: left, y1: totalsY, x2: left + tableWidth, y2: totalsY, stroke: grid.strongRule })}/>`);
    parts.push(textAt("Traces", left + s.gridPadX, baseline(totalsY, cellH, "gridHeader"), "gridHeader", grid.muted, tokens));
    columnTotals.forEach((total, position) => {
      const gap = content.complete && total === 0;
      parts.push(textAt(String(total), left + labelW + position * cellW + cellW / 2, baseline(totalsY, cellH, "gridCell"), "gridCell", gap ? grid.gapText : grid.muted, tokens, { "text-anchor": "middle" }));
    });
    for (let position = 0; position <= columns.length; position += 1) {
      const x = left + labelW + position * cellW;
      parts.push(`<line ${attrs({ x1: x, y1: top, x2: x, y2: top + tableHeight, stroke: position === 0 || position === columns.length ? grid.strongRule : grid.rule })}/>`);
    }
    parts.push(`<line ${attrs({ x1: left, y1: top + headH, x2: left + tableWidth, y2: top + headH, stroke: grid.strongRule })}/>`);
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
