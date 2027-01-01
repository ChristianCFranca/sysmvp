// The model tree: the packages of the project and what each one declares, in the SysMVP side bar.
//
// The server answers one level at a time (`spec42/modelTree`, `spec42/modelTreeRows`). The tree
// asks for the top when an analysis ends, and for the levels its reader opens. While an analysis
// runs it stays as it is.
import * as path from "node:path";
import * as vscode from "vscode";
import type { LspClientHandles } from "../activation/lspClient";
import type { ModelTreeParams } from "../generated/model-tree/ModelTreeParams";
import type { ModelTreeProject } from "../generated/model-tree/ModelTreeProject";
import type { ModelTreeResult } from "../generated/model-tree/ModelTreeResult";
import type { ModelTreeRow } from "../generated/model-tree/ModelTreeRow";
import type { ModelTreeRowsParams } from "../generated/model-tree/ModelTreeRowsParams";
import type { ModelTreeRowsResult } from "../generated/model-tree/ModelTreeRowsResult";
import { MODEL_TREE_METHOD, MODEL_TREE_ROWS_METHOD } from "../generated/model-tree/schemaVersion";
import { logError } from "../logger";
import { isClientNotRunningError, isPendingAnalysisError } from "../providers/lspModelProvider";
import { openDeclaration } from "../providers/openDeclaration";
import { iconSvg, type Form, type Glyph } from "./modelTreeIcons";
import { alphabetically, descriptionOf, iconOf, kindInWords, labelOf } from "./modelTreeRows";

/** The view's id in package.json. */
export const MODEL_TREE_VIEW_ID = "spec42ModelTree";
/** Quiet time after the model changes before the server is asked. */
export const REFRESH_DELAY_MS = 150;

/** How long an opened row waits for an analysis in progress. */
const ANALYSIS_WAIT_MS = 30_000;

/** The reader's choices. Each is a context key too, for the buttons of the view. */
const OPTIONS = ["alphabetical", "everything"] as const;
type Option = (typeof OPTIONS)[number];
const optionKey = (option: Option) => `spec42.modelTree.${option}`;

export type ModelTreeItem =
  | { kind: "project"; project: ModelTreeProject }
  | { kind: "libraries"; project: ModelTreeProject }
  | { kind: "element"; project: ModelTreeProject; row: ModelTreeRow; isRoot: boolean; isLibrary: boolean };

export class ModelTreeView implements vscode.TreeDataProvider<ModelTreeItem>, vscode.Disposable {
  private readonly disposables: vscode.Disposable[] = [];
  private readonly changed = new vscode.EventEmitter<void>();
  readonly onDidChangeTreeData = this.changed.event;
  private readonly options: Record<Option, boolean>;
  /** The last answer, or none before the first. */
  private projects: readonly ModelTreeProject[] | undefined;
  private readonly firstAnswer: Promise<void>;
  private answered!: () => void;
  private view: vscode.TreeView<ModelTreeItem> | undefined;
  private isStale = true;
  private timer: ReturnType<typeof setTimeout> | undefined;
  private ticket = 0;

  constructor(
    private readonly state: vscode.Memento,
    private readonly handles: Pick<LspClientHandles, "client" | "clientReadyPromise" | "onAnalysisStatusChanged">,
  ) {
    this.firstAnswer = new Promise((resolve) => (this.answered = resolve));
    this.options = {
      alphabetical: state.get(optionKey("alphabetical"), false),
      everything: state.get(optionKey("everything"), false),
    };
    this.disposables.push(this.changed, handles.onAnalysisStatusChanged(() => this.schedule()));
  }

  dispose(): void {
    if (this.timer) clearTimeout(this.timer);
    this.ticket += 1;
    this.answered();
    this.disposables.splice(0).forEach((disposable) => disposable.dispose());
  }

  /** Follows the visibility of the view the tree is shown in. */
  attach(view: vscode.TreeView<ModelTreeItem>): void {
    this.view = view;
    for (const option of OPTIONS) this.publish(option);
    this.disposables.push(
      view.onDidChangeVisibility(({ visible }) => {
        if (visible && this.isStale) this.schedule(0);
      }),
    );
    this.schedule(0);
  }

  async choose(option: Option, value: boolean): Promise<void> {
    this.options[option] = value;
    this.publish(option);
    if (option === "everything") this.schedule(0);
    else this.changed.fire();
    await this.state.update(optionKey(option), value);
  }

  private publish(option: Option): void {
    void vscode.commands.executeCommand("setContext", optionKey(option), this.options[option]);
  }

  // ---------------------------------------------------------------------------------------------
  // Following the model
  // ---------------------------------------------------------------------------------------------

  private schedule(delay = REFRESH_DELAY_MS): void {
    this.isStale = true;
    if (this.timer) clearTimeout(this.timer);
    this.timer = setTimeout(() => {
      this.timer = undefined;
      if (this.view?.visible) void this.refresh();
    }, delay);
  }

  private async refresh(): Promise<void> {
    const ticket = ++this.ticket;
    const { everything } = this.options;
    try {
      await this.handles.clientReadyPromise;
      const { projects } = await this.handles.client.sendRequest<ModelTreeResult>(MODEL_TREE_METHOD, { everything } satisfies ModelTreeParams);
      if (ticket !== this.ticket) return;
      this.isStale = false;
      this.say(undefined);
      this.show(projects);
    } catch (error) {
      // While an analysis runs the server has no answer, and its end wakes the tree again.
      if (ticket !== this.ticket || isPendingAnalysisError(error)) return;
      if (!isClientNotRunningError(error)) {
        logError("Model tree request failed", error);
        this.say(error instanceof Error ? error.message : String(error));
      }
      if (!this.projects) this.show([]);
    }
  }

  private show(projects: readonly ModelTreeProject[]): void {
    this.projects = projects;
    this.answered();
    this.changed.fire();
  }

  private say(message: string | undefined): void {
    if (this.view) this.view.message = message;
  }

  /** The level below an element or the libraries. */
  private async rows(project: ModelTreeProject, below: ModelTreeRowsParams["below"]): Promise<ModelTreeRow[]> {
    const params: ModelTreeRowsParams = { projectUri: project.projectUri, below, everything: this.options.everything };
    const deadline = Date.now() + ANALYSIS_WAIT_MS;
    for (;;) {
      try {
        return (await this.handles.client.sendRequest<ModelTreeRowsResult>(MODEL_TREE_ROWS_METHOD, params)).rows;
      } catch (error) {
        if (!isPendingAnalysisError(error) || Date.now() >= deadline) {
          // What stays unread is read when the analysis ends.
          if (!isPendingAnalysisError(error) && !isClientNotRunningError(error)) logError("Model tree request failed", error);
          return [];
        }
        await new Promise((resolve) => setTimeout(resolve, REFRESH_DELAY_MS));
      }
    }
  }

  // ---------------------------------------------------------------------------------------------
  // The tree
  // ---------------------------------------------------------------------------------------------

  async getChildren(item?: ModelTreeItem): Promise<ModelTreeItem[]> {
    if (!item) {
      await this.firstAnswer;
      const projects = this.projects ?? [];
      return projects.length === 1 ? this.top(projects[0]) : projects.map((project) => ({ kind: "project", project }));
    }
    const { project } = item;
    switch (item.kind) {
      case "project":
        return this.top(project);
      case "libraries":
        // The files of the libraries are in no order a reader knows.
        return this.elements(project, alphabetically(await this.rows(project, { node: "libraries" })), true, true);
      case "element":
        return this.elements(project, await this.rows(project, { node: "element", token: item.row.token }), false, item.isLibrary);
    }
  }

  private top(project: ModelTreeProject): ModelTreeItem[] {
    const elements = this.elements(project, project.rows, true, false);
    return project.hasLibraries ? [...elements, { kind: "libraries", project }] : elements;
  }

  private elements(project: ModelTreeProject, rows: readonly ModelTreeRow[], isRoot: boolean, isLibrary: boolean): ModelTreeItem[] {
    const ordered = this.options.alphabetical ? alphabetically(rows) : rows;
    return ordered.map((row) => ({ kind: "element", project, row, isRoot, isLibrary }));
  }

  getTreeItem(item: ModelTreeItem): vscode.TreeItem {
    const { Collapsed, Expanded, None } = vscode.TreeItemCollapsibleState;
    const { projectUri } = item.project;
    if (item.kind === "project") {
      const shown = new vscode.TreeItem(path.posix.basename(vscode.Uri.parse(projectUri).path), Expanded);
      shown.id = projectUri;
      shown.iconPath = new vscode.ThemeIcon("root-folder");
      return shown;
    }
    if (item.kind === "libraries") {
      const shown = new vscode.TreeItem("Libraries", Collapsed);
      shown.id = `${projectUri}#libraries`;
      shown.iconPath = new vscode.ThemeIcon("library");
      return shown;
    }
    const { row, isRoot, isLibrary } = item;
    const { glyph, form } = iconOf(row);
    const file = path.posix.basename(vscode.Uri.parse(row.source.uri).path);
    const label = labelOf(row);
    const shown = new vscode.TreeItem(label, row.hasMembers ? Collapsed : None);
    shown.id = `${projectUri}#${row.token}`;
    // No file is a level of the tree, so the top says which one declares it.
    shown.description = [descriptionOf(row), isRoot ? file : ""].filter(Boolean).join("  ");
    shown.tooltip = `${label}\n${kindInWords(row.kind)}, ${file}:${row.source.range[0] + 1}`;
    shown.accessibilityInformation = { label: `${label}, ${kindInWords(row.kind)}` };
    shown.iconPath = iconPath(glyph, form);
    shown.contextValue = row.view !== null && !isLibrary ? "view" : undefined;
    shown.command = { command: "spec42.modelTree.open", title: "Go to Declaration", arguments: [item] };
    return shown;
  }
}

const iconPaths = new Map<string, { light: vscode.Uri; dark: vscode.Uri }>();

function iconPath(glyph: Glyph, form: Form): { light: vscode.Uri; dark: vscode.Uri } {
  const key = `${glyph} ${form}`;
  const image = (theme: "light" | "dark") =>
    vscode.Uri.parse(`data:image/svg+xml;base64,${Buffer.from(iconSvg(glyph, form, theme)).toString("base64")}`);
  const found = iconPaths.get(key) ?? { light: image("light"), dark: image("dark") };
  iconPaths.set(key, found);
  return found;
}

async function open(item: ModelTreeItem | undefined): Promise<void> {
  if (item?.kind !== "element") return;
  const { source } = item.row;
  try {
    await openDeclaration(source, item.row.isNamed);
  } catch (error) {
    void vscode.window.showErrorMessage(`SysMVP could not open the declaration: ${error instanceof Error ? error.message : String(error)}`);
  }
}

export function registerModelTree(context: vscode.ExtensionContext, handles: LspClientHandles): void {
  const tree = new ModelTreeView(context.workspaceState, handles);
  const view = vscode.window.createTreeView(MODEL_TREE_VIEW_ID, { treeDataProvider: tree, showCollapseAll: true });
  tree.attach(view);
  const command = (name: string, run: (item?: ModelTreeItem) => Promise<void>) => vscode.commands.registerCommand(`spec42.modelTree.${name}`, run);
  context.subscriptions.push(
    tree,
    view,
    command("open", open),
    command("openView", async (item) => {
      if (item?.kind !== "element" || item.row.view === null) return;
      // The Views panel shows the project of the last file the reader was in.
      await open(item);
      await vscode.commands.executeCommand("spec42.diagram.showView", item.row.view);
    }),
    command("sortAlphabetically", () => tree.choose("alphabetical", true)),
    command("sortByPosition", () => tree.choose("alphabetical", false)),
    command("showEverything", () => tree.choose("everything", true)),
    command("showDeclarations", () => tree.choose("everything", false)),
  );
}
