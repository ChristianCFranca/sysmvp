// Messages between the Traceability Tree panel (extension host) and its webview. Kept free of the
// `vscode` module so the webview bundle can share it.
import type { SourceRef } from "../generated/traceability-map/SourceRef";
import type { TraceFocusDocument } from "../generated/traceability-map/TraceFocusDocument";
import type { TraceLevelDocument } from "../generated/traceability-map/TraceLevelDocument";
import type { TracePlace } from "../generated/traceability-map/TracePlace";
import type { TraceSideName } from "../generated/traceability-map/TraceSideName";

/** Why a trace arrives: the editor's cursor moved, the reader asked for it in the panel, or the
 * model changed under the one shown. */
export type TraceCause = "cursor" | "panel" | "model";

export type TraceMapHostMessage =
  | { type: "focus"; digest: string; focus: TraceFocusDocument; cause: TraceCause }
  /** The answer to a `levels` request; `null` when the server could not give one. */
  | { type: "levels"; id: number; digest: string; levels: TraceLevelDocument[] | null }
  /** The element shown is no longer declared. */
  | { type: "gone" }
  /** The element a `trace` asked for is no longer declared. */
  | { type: "missing"; token: string }
  /** An analysis is in progress: what the map shows is from before the last change. */
  | { type: "waiting"; waiting: boolean }
  | { type: "problem"; text: string };

export type TraceMapWebviewMessage =
  | { type: "ready" }
  | { type: "levels"; id: number; side: TraceSideName; elements: TracePlace[] }
  /** Centre the map on an element, and show its declaration. */
  | { type: "trace"; token: string }
  /** Show a declaration or statement in the editor. `name`: the range is a name, to select. */
  | { type: "open"; source: SourceRef; name: boolean }
  | { type: "pin"; pinned: boolean }
  /** Choose a General View of the trace of the element shown. */
  | { type: "createView"; token: string }
  /** The panel saw a model state newer than the one it shows. */
  | { type: "refresh" };
