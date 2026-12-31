// Public surface of the view renderer.
export { parseViewInput, nodeSource, ViewInputError, type ViewInput, type ViewKind } from "./input.ts";
export { createDefaultRegistry } from "./modules.ts";
export { Registry } from "./registry.ts";
export type * from "./registry.ts";
export type * from "./scene.ts";
export type * from "./geometry.ts";
export { orientationOf, type Orientation } from "./orientation.ts";
export { buildScene, paintScene, renderView, type RenderOptions, type RenderResult } from "./render.ts";
export { createMeasurer, fontFaceRules, FONT_FILES, FONT_KEYS, type FontKey, type TextMeasurer } from "./text.ts";
export { TOKENS, THEMES, type ThemeName, type Tokens } from "./tokens.ts";
export { buildGrid, cellKey, countRelationships, DOC_COLUMN, isTable, markKindOf, type GridEntry, type GridMark, type GridModel, type MarkKind, type RelationshipMatrix, type ElementTable } from "./grid/model.ts";
export { filteredKinds, gridFilters, groupByType, nothingUntraced, participants, untracedAxes, type GridAxes, type GridFilter, type GridGroup } from "./grid/layout.ts";
export { defaultSelection, gridToCsv, gridToSvg, isContradicted, markText, markFace, shownRelationships, visibleMarks, type GridSelection, type MarkFace } from "./grid/export.ts";
export { buildSequence, type SequenceModel } from "./sequence/model.ts";
export { focusSequence, orderAround, orderAroundMessage, unorderedWithMessage, type SequenceFocus } from "./sequence/focus.ts";
export { layoutSequence, DEFAULT_SEQUENCE_OPTIONS, type SequenceOptions, type SequenceLayout } from "./sequence/layout.ts";
export { orderOf, type EventOrder } from "./sequence/order.ts";
export { drawSequence, type SequenceDrawing, type SequenceSvgOptions } from "./sequence/paint.ts";
