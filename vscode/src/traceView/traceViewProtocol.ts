// Messages between the traceability view window (extension host) and its webview. Kept free of the
// `vscode` module so the webview bundle can share it.
import type { TraceScopeDocument } from "../generated/traceability-map/TraceScopeDocument";
import type { TraceViewParams } from "../generated/traceability-map/TraceViewParams";

export type TraceViewRequest = Pick<TraceViewParams, "name" | "why" | "how" | "related" | "compartments">;

export type TraceViewHostMessage =
  /** What the view can show. `fresh`: of an element the window was just opened for, so the choice
   * starts again. `null`: the element is no longer in the model. */
  | { type: "scope"; scope: TraceScopeDocument | null; fresh: boolean }
  /** An answer to `create`: the view was not declared. `kept`: a newer model does not change
   * what the text says. */
  | { type: "refused"; text: string; kept?: boolean }
  | { type: "problem"; text: string };

export type TraceViewWebviewMessage = { type: "ready" } | { type: "create"; request: TraceViewRequest } | { type: "cancel" };
