// What the Model tree and the Views panel do together: show where an element is drawn, and add it
// to the view on screen. The server says which views draw it (`sysmvp/elementViews`) and writes
// the `expose` (`sysmvp/modelEdit`).
import * as vscode from "vscode";
import type { LspClientHandles } from "../activation/lspClient";
import {
  ELEMENT_VIEWS_METHOD,
  type DiagramViewChoice,
  type ElementViewsParams,
  type ElementViewsResult,
} from "../generated/diagram-presentation";
import { isPendingAnalysisError } from "../providers/lspModelProvider";
import type { ForkViewHost } from "./forkViewPanel";
import { kindLabel, packagePath } from "./viewPicker";

/** An element of the Model tree. */
export interface ViewedElement {
  projectUri: string;
  token: string;
  /** What the reader knows it by. */
  label: string;
}

/** The request that writes an `expose`, among what `sysmvp/modelEdit` does. */
export const MODEL_EDIT_METHOD = "sysmvp/modelEdit";

/** How long a request waits for an analysis in progress, and how often it asks again. */
const ANALYSIS_WAIT_MS = 30_000;
const RETRY_MS = 150;

/** The views that draw `element`, once no analysis runs; only `viewHandle` when it is given. */
export async function viewsOf(
  client: Pick<LspClientHandles["client"], "sendRequest">,
  { projectUri, token }: ViewedElement,
  viewHandle?: string,
): Promise<ElementViewsResult> {
  const params: ElementViewsParams = { projectUri, token, ...(viewHandle ? { viewHandle } : {}) };
  const deadline = Date.now() + ANALYSIS_WAIT_MS;
  for (;;) {
    try {
      return await client.sendRequest<ElementViewsResult>(ELEMENT_VIEWS_METHOD, params);
    } catch (error) {
      if (!isPendingAnalysisError(error) || Date.now() >= deadline) throw error;
      await new Promise((resolve) => setTimeout(resolve, RETRY_MS));
    }
  }
}

/** The view panels, as the actions on an element need them. */
export interface ViewPanels {
  /** The panel on screen that the reader used last. */
  current(): ForkViewHost | undefined;
  /** Opens `view` in the side bar with `element` highlighted. */
  show(view: DiagramViewChoice, element: ViewedElement): Promise<void>;
  /** Every open panel. */
  all(): ForkViewHost[];
}

export class ElementInViews {
  private dragged: ViewedElement | undefined;

  constructor(private readonly panels: ViewPanels, private readonly handles: Pick<LspClientHandles, "client" | "clientReadyPromise">) {}

  /** Opens the view that draws `element`, asking which when there are several. */
  async show(element: ViewedElement, createView: () => Promise<void>): Promise<void> {
    await this.handles.clientReadyPromise;
    const { views } = await viewsOf(this.handles.client, element);
    if (views.length === 0) {
      const [create, add] = ["Create View...", "Add to Current View"];
      const choice = await vscode.window.showInformationMessage(`No view shows ${element.label}.`, create, ...(this.panels.current() ? [add] : []));
      if (choice === create) await createView();
      else if (choice === add) await this.add(element);
      return;
    }
    const drawn = this.panels.current()?.drawn;
    const isDrawn = ({ view }: { view: DiagramViewChoice }) => view.handle === drawn?.handle;
    const ordered = [...views].sort((a, b) => Number(isDrawn(b)) - Number(isDrawn(a)) || a.view.name.localeCompare(b.view.name, undefined, { numeric: true }));
    const chosen = ordered.length === 1 ? ordered[0].view : (await vscode.window.showQuickPick(
      ordered.map((found) => ({
        label: found.view.name,
        description: [`${kindLabel(found.view.kind)} View`, packagePath(found.view)].filter(Boolean).join(" · "),
        detail: isDrawn(found) ? "On screen now" : undefined,
        view: found.view,
      })),
      { title: `Views that show ${element.label}`, placeHolder: "Choose a view to open", matchOnDescription: true },
    ))?.view;
    if (chosen) await this.panels.show(chosen, element);
  }

  /** Writes an `expose` of `element` in the view on screen. */
  async add(element: ViewedElement, panel = this.panels.current()): Promise<void> {
    await this.handles.clientReadyPromise;
    if (panel?.drawn) return panel.addElement(element);
    const open = "Open Views";
    const choice = await vscode.window.showInformationMessage(`No view is on screen to add ${element.label} to.`, open);
    if (choice === open) await vscode.commands.executeCommand("sysmvp.forkView.open");
  }

  /** The reader took `element` from the tree, or a row that no view can show: the panels say how to
   * drop it there, or take nothing. */
  drag(element: ViewedElement | undefined): void {
    this.dragged = element;
    for (const panel of this.panels.all()) panel.expectDrop(element);
  }

  /** What the reader took from the tree was dropped on `panel`. */
  async drop(panel: ForkViewHost): Promise<void> {
    const element = this.dragged;
    this.dragged = undefined;
    if (element) await this.add(element, panel);
  }
}
