// Text measurement. Every size in the drawing comes from the same font files the SVG names, so
// the editor, the CLI and the tests lay out identically.
import opentype from "opentype.js";
import type { TextLine, TextRun } from "./scene.ts";
import type { TextRole, Tokens } from "./tokens.ts";

export type FontKey = "sans-400" | "sans-500" | "sans-600" | "mono-400";
export const FONT_KEYS: readonly FontKey[] = ["sans-400", "sans-500", "sans-600", "mono-400"];

/** The `@fontsource` files each font key is read from, as `[package, file stem]`. */
export const FONT_FILES: Record<FontKey, readonly [string, string]> = {
  "sans-400": ["ibm-plex-sans", "ibm-plex-sans-latin-400-normal"],
  "sans-500": ["ibm-plex-sans", "ibm-plex-sans-latin-500-normal"],
  "sans-600": ["ibm-plex-sans", "ibm-plex-sans-latin-600-normal"],
  "mono-400": ["ibm-plex-mono", "ibm-plex-mono-latin-400-normal"],
};

export interface TextMeasurer {
  /** Advance width of `text` in the given role's font. */
  width(text: string, role: TextRole): number;
  /** Width of a line of runs. */
  lineWidth(line: TextLine): number;
  /** Height a line of the given role occupies. */
  lineHeight(role: TextRole): number;
  /** Height of a line of runs: the tallest role's line height. */
  lineHeightOf(line: TextLine): number;
}

export function fontKey(tokens: Tokens, role: TextRole): FontKey {
  const style = tokens.text[role];
  const key = `${style.family}-${style.weight}` as FontKey;
  if (!FONT_KEYS.includes(key)) throw new Error(`No font file for text role ${role} (${key}).`);
  return key;
}

/** A measurer over parsed font files (WOFF, which opentype.js reads). */
export function createMeasurer(tokens: Tokens, fonts: Record<FontKey, ArrayBuffer>): TextMeasurer {
  const parsed = Object.fromEntries(
    FONT_KEYS.map((key) => [key, opentype.parse(fonts[key])]),
  ) as Record<FontKey, opentype.Font>;
  const cache = new Map<string, number>();
  const width = (text: string, role: TextRole): number => {
    const cacheKey = `${role}\u0000${text}`;
    const known = cache.get(cacheKey);
    if (known !== undefined) return known;
    const style = tokens.text[role];
    const measured = parsed[fontKey(tokens, role)].getAdvanceWidth(text, style.size);
    cache.set(cacheKey, measured);
    return measured;
  };
  const lineHeight = (role: TextRole) => tokens.text[role].size * tokens.text[role].lineHeight;
  return {
    width,
    lineWidth: (line) => line.reduce((sum, part) => sum + width(part.text, part.role), 0),
    lineHeight,
    lineHeightOf: (line) => line.reduce((max, part) => Math.max(max, lineHeight(part.role)), 0),
  };
}

/** Splits a line into words that keep their trailing space, each with its run's role. */
function words(line: TextLine): TextRun[] {
  return line.flatMap((part) => (part.text.match(/\S+\s*|\s+/g) ?? []).map((text) => ({ text, role: part.role })));
}

/** Joins consecutive words of one role into one run. */
function merge(pieces: readonly TextRun[]): TextLine {
  const line: TextLine = [];
  for (const piece of pieces) {
    const last = line[line.length - 1];
    if (last && last.role === piece.role) line[line.length - 1] = { text: last.text + piece.text, role: last.role };
    else line.push({ ...piece });
  }
  if (line.length > 0) {
    const last = line[line.length - 1];
    line[line.length - 1] = { ...last, text: last.text.trimEnd() };
  }
  return line;
}

/**
 * Wraps a line at word boundaries so no line is wider than `width`, measured with the drawing's
 * fonts. A single word wider than `width` keeps a line of its own. Every line keeps the
 * indentation of the first.
 */
export function wrapLine(line: TextLine, width: number, measure: TextMeasurer): TextLine[] {
  if (measure.lineWidth(line) <= width) return [line];
  const [first, ...rest] = line;
  const indent = /^\s*/.exec(first.text)![0];
  if (indent) {
    const text = [{ ...first, text: first.text.slice(indent.length) }, ...rest];
    return wrapLine(text, width - measure.width(indent, first.role), measure).map((wrapped) => [{ text: indent, role: first.role }, ...wrapped]);
  }
  const lines: TextLine[] = [];
  let current: TextRun[] = [];
  let used = 0;
  for (const piece of words(line)) {
    const trimmed = measure.width(piece.text.trimEnd(), piece.role);
    if (current.length > 0 && used + trimmed > width) {
      lines.push(merge(current));
      current = [];
      used = 0;
    }
    if (current.length === 0 && piece.text.trim() === "") continue;
    current.push(piece);
    used += measure.width(piece.text, piece.role);
  }
  if (current.length > 0) lines.push(merge(current));
  return lines;
}

/**
 * `@font-face` rules for the drawing's fonts. `source` gives each font's `src` URL: a data URL
 * for a self-contained SVG, a webview resource for the editor.
 */
export function fontFaceRules(tokens: Tokens, source: (key: FontKey) => string, format = "woff2"): string {
  return FONT_KEYS.map((key) => {
    const [family, weight] = key.split("-");
    const name = family === "mono" ? tokens.font.mono : tokens.font.sans;
    return `@font-face{font-family:'${name}';font-weight:${weight};src:url(${source(key)}) format('${format}');}`;
  }).join("");
}
