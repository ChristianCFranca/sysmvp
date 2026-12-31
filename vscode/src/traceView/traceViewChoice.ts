// What a traceability view shows: the reader's choice, and what follows from it. Free of `vscode`
// and of the DOM. What each side holds comes from the server, once for the whole trace.
import type { TraceDepthChoice } from "../generated/traceability-map/TraceDepthChoice";
import type { TraceElementLabel } from "../generated/traceability-map/TraceElementLabel";
import type { TraceReachDocument } from "../generated/traceability-map/TraceReachDocument";
import type { TraceSideName } from "../generated/traceability-map/TraceSideName";
import { nameOf } from "../traceMap/traceTree";

export interface SideChoice {
  shown: boolean;
  everything: boolean;
  /** The levels shown unless `everything`. Kept while the other choice is on, for the way back. */
  levels: number;
}

export interface TraceViewChoice {
  why: SideChoice;
  how: SideChoice;
  related: boolean;
  /** Whether boxes show only names and texts. */
  brief: boolean;
}

/** An element as the window names it: its short name, when it has one, and its name. */
export function titleOf(element: TraceElementLabel): string {
  return [element.shortName, nameOf(element)].filter(Boolean).join(" ");
}

type Reach = readonly TraceReachDocument[];

/** The room an element takes in a drawn view, with only names and texts in the boxes and with every
 * compartment, and the room of the frame. Fitted to 186 drawn views. */
const ROOM = { brief: { width: 220, height: 160 }, full: { width: 240, height: 300 }, frame: { width: 120, height: 80 } };
/** What fits a view shown at full screen on a 1920 × 1080 screen at half size, where names are
 * still legible. */
const LEGIBLE = { width: 3680, height: 1800 };

export const DEFAULT_CHOICE: TraceViewChoice = {
  why: { shown: true, everything: true, levels: 2 },
  how: { shown: true, everything: false, levels: 2 },
  related: false,
  brief: true,
};

/** The choice a trace starts with. Related is all there is to show where the element has nothing
 * else. */
export function startingChoice(reach: Reach): TraceViewChoice {
  return { ...DEFAULT_CHOICE, related: !depthOf(reach, "why") && !depthOf(reach, "how") && reach.some(({ related, named }) => related && named) };
}

/** How many levels a side has. */
export function depthOf(reach: Reach, side: TraceSideName): number {
  return reach.reduce((deepest, element) => (element.named ? Math.max(deepest, element[side] ?? 0) : deepest), 0);
}

/** The levels of a side that the choice shows in this trace. */
export function levelsShown(reach: Reach, choice: TraceViewChoice, side: TraceSideName): number {
  const { shown, everything, levels } = choice[side];
  if (!shown) return 0;
  const depth = depthOf(reach, side);
  return everything ? depth : Math.min(levels, depth);
}

/** The elements a side takes in when it is chosen, at its depth. */
export function sideCount(reach: Reach, choice: TraceViewChoice, side: TraceSideName | "related"): number {
  if (side === "related") return reach.filter(({ related, named }) => related && named).length;
  const { everything, levels } = choice[side];
  return reach.filter((element) => element.named && element[side] !== null && (everything || element[side] <= levels)).length;
}

/** The boxes of the view: the element it is of, and what the choice takes in, each once. */
export function elementCount(reach: Reach, choice: TraceViewChoice): number {
  const why = levelsShown(reach, choice, "why");
  const how = levelsShown(reach, choice, "how");
  const taken = reach.filter((element) =>
    element.named &&
    ((element.why !== null && element.why <= why) || (element.how !== null && element.how <= how) || (choice.related && element.related)));
  return 1 + taken.length;
}

/** Whether the view is legible at full screen, as far as its shape says: a level is a row, and
 * the Related elements are a column beside the element. */
export function isReadable(reach: Reach, choice: TraceViewChoice): boolean {
  const rows: number[] = [];
  for (const side of ["why", "how"] as const) {
    for (let level = levelsShown(reach, choice, side); level > 0; level -= 1) {
      rows.push(reach.filter((element) => element.named && element[side] === level).length);
    }
  }
  const beside = choice.related ? sideCount(reach, choice, "related") : 0;
  const { width, height } = choice.brief ? ROOM.brief : ROOM.full;
  return (
    Math.max(beside ? 2 : 1, ...rows) * width + ROOM.frame.width <= LEGIBLE.width &&
    (rows.length + Math.max(1, beside)) * height + ROOM.frame.height <= LEGIBLE.height
  );
}

/** The most levels of How with which the view is readable, when fewer than now would make it so. */
export function fittingHow(reach: Reach, choice: TraceViewChoice): number | undefined {
  if (isReadable(reach, choice)) return undefined;
  for (let levels = levelsShown(reach, choice, "how") - 1; levels > 0; levels -= 1) {
    if (isReadable(reach, withLevels(choice, "how", levels))) return levels;
  }
  return undefined;
}

export function withLevels(choice: TraceViewChoice, side: TraceSideName, levels: number): TraceViewChoice {
  return { ...choice, [side]: { ...choice[side], everything: false, levels } };
}

/** The choice as the server takes it. A side with nothing in it is not chosen. */
export function depthChoice(reach: Reach, choice: TraceViewChoice, side: TraceSideName): TraceDepthChoice {
  const count = levelsShown(reach, choice, side);
  if (count === 0) return { show: "nothing" };
  return choice[side].everything ? { show: "everything" } : { show: "levels", count };
}
