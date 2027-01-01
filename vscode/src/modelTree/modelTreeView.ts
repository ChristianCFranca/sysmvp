// The model tree: the packages of the project and what each one declares, in the SysMVP side bar.
//
// The server answers one level at a time (`sysmvp/modelTree`, `sysmvp/modelTreeRows`). The tree
// asks for the top when an analysis ends, and for the levels its reader opens. While an analysis
// runs it stays as it is.
//
// The tree also follows the cursor: it selects the row that declares what is at the cursor of the
// editor (`sysmvp/modelTreePath`). It does so only while it is visible, as the Explorer does.
import * as path from "node:path";
import * as vscode from "vscode";
import { isSysmlDoc } from "../activation/configBridge";
import type { LspClientHandles } from "../activation/lspClient";
import type { ModelTreeParams } from "../generated/model-tree/ModelTreeParams";
import type { ModelTreePathParams } from "../generated/model-tree/ModelTreePathParams";
import type { ModelTreePathResult } from "../generated/model-tree/ModelTreePathResult";
import type { ModelTreeProject } from "../generated/model-tree/ModelTreeProject";
import type { ModelTreeResult } from "../generated/model-tree/ModelTreeResult";
import type { ModelTreeRow } from "../generated/model-tree/ModelTreeRow";
import type { ModelTreeRowsParams } from "../generated/model-tree/ModelTreeRowsParams";
import type { ModelTreeRowsResult } from "../generated/model-tree/ModelTreeRowsResult";
import { MODEL_TREE_METHOD, MODEL_TREE_PATH_METHOD, MODEL_TREE_ROWS_METHOD } from "../generated/model-tree/schemaVersion";
import { logError } from "../logger";
import { isClientNotRunningError, isPendingAnalysisError } from "../providers/lspModelProvider";
import { openDeclaration } from "../providers/openDeclaration";
import { iconSvg, type Form, type Glyph } from "./modelTreeIcons";
import { alphabetically, descriptionOf, iconOf, kindInWords, labelOf } from "./modelTreeRows";

/** The view's id in package.json. */
export const MODEL_TREE_VIEW_ID = "sysmvpModelTree";
/** Quiet time after the model changes before the server is asked. */
export const REFRESH_DELAY_MS = 150;
/** Quiet time after the cursor moves before the server is asked. */
export const FOLLOW_DELAY_MS = 150;

/** How long an opened row waits for an analysis in progress. */
const ANALYSIS_WAIT_MS = 30_000;

/** The reader's choices. Each is a context key too, for the buttons of the view. */
const DEFAULTS = { alphabetical: false, everything: false, following: true };
type Option = keyof typeof DEFAULTS;
const OPTIONS = Object.keys(DEFAULTS) as Option[];
const optionKey = (option: Option) => `sysmvp.modelTree.${option}`;

export type ModelTreeItem =
  | { kind: "project"; project: ModelTreeProject }
  | { kind: "libraries"; project: ModelTreeProject; parent: ModelTreeItem | undefined }
  | { kind: "element"; project: ModelTreeProject; parent: ModelTreeItem | undefined; row: ModelTreeRow; isRoot: boolean; isLibrary: boolean };

/** Names an item for as long as its element is declared, across answers of the server. */
function idOf(item: ModelTreeItem): string {
  const { projectUri } = item.project;
  switch (item.kind) {
    case "project":
      return projectUri;
    case "libraries":
      return `${projectUri}#libraries`;
    case "element":
      return `${projectUri}#${item.row.token}`;
  }
}

const placeOf = (uri: vscode.Uri, { line, character }: vscode.Position) => `${uri.toString()}#${line}:${character}`;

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
  /** Names the last request for the top. A change of the model supersedes the one on its way. */
  private ticket = 0;
  private disposed = false;
  /** The row the tree went to last. It goes there again only when the cursor enters another. */
  private followed: string | undefined;
  /** Where the tree itself put the cursor, which stays followed by the row it was put from. */
  private placed: string | undefined;
  /** The last project the reader was in, which a library file is shown below. */
  private lastProject: string | undefined;
  private opening = 0;
  private followTimer: ReturnType<typeof setTimeout> | undefined;
  private followTicket = 0;

  constructor(
    private readonly state: vscode.Memento,
    private readonly handles: Pick<LspClientHandles, "client" | "clientReadyPromise" | "onAnalysisStatusChanged">,
  ) {
    this.firstAnswer = new Promise((resolve) => (this.answered = resolve));
    this.options = { ...DEFAULTS };
    for (const option of OPTIONS) this.options[option] = state.get(optionKey(option), DEFAULTS[option]);
    this.disposables.push(
      this.changed,
      handles.onAnalysisStatusChanged(() => this.schedule()),
      vscode.window.onDidChangeTextEditorSelection(({ textEditor }) => {
        if (textEditor === vscode.window.activeTextEditor) this.scheduleFollow();
      }),
      vscode.window.onDidChangeActiveTextEditor(() => this.scheduleFollow()),
    );
  }

  dispose(): void {
    this.disposed = true;
    if (this.timer) clearTimeout(this.timer);
    if (this.followTimer) clearTimeout(this.followTimer);
    this.ticket += 1;
    this.followTicket += 1;
    this.answered();
    this.disposables.splice(0).forEach((disposable) => disposable.dispose());
  }

  /** Follows the visibility of the view the tree is shown in. */
  attach(view: vscode.TreeView<ModelTreeItem>): void {
    this.view = view;
    for (const option of OPTIONS) this.publish(option);
    this.disposables.push(
      view.onDidChangeVisibility(({ visible }) => {
        if (!visible) return;
        if (this.isStale) this.schedule(0);
        else this.scheduleFollow(0);
      }),
    );
    this.schedule(0);
  }

  async choose(option: Option, value: boolean): Promise<void> {
    this.options[option] = value;
    this.publish(option);
    if (option === "everything") this.schedule(0);
    else if (option === "alphabetical") this.changed.fire();
    else {
      this.followed = undefined;
      this.placed = undefined;
      this.scheduleFollow(0);
    }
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
    this.ticket += 1;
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
      const { projects, problems } = await this.handles.client.sendRequest<ModelTreeResult>(MODEL_TREE_METHOD, { everything } satisfies ModelTreeParams);
      if (ticket !== this.ticket) return;
      this.isStale = false;
      this.say(problems.join("\n") || undefined);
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
    this.scheduleFollow(0);
  }

  private say(message: string | undefined): void {
    if (this.view) this.view.message = message;
  }

  // ---------------------------------------------------------------------------------------------
  // Following the cursor
  // ---------------------------------------------------------------------------------------------

  private scheduleFollow(delay = FOLLOW_DELAY_MS): void {
    if (this.followTimer) clearTimeout(this.followTimer);
    this.followTimer = setTimeout(() => {
      this.followTimer = undefined;
      void this.follow();
    }, delay);
  }

  /** Selects the row of what is at the cursor, and leaves the keyboard in the editor. */
  private async follow(): Promise<void> {
    const ticket = ++this.followTicket;
    const isCurrent = () => ticket === this.followTicket && this.opening === 0 && this.options.following && this.view?.visible === true;
    const editor = vscode.window.activeTextEditor;
    // A stale tree follows once it is read again.
    if (!isCurrent() || this.isStale || !editor || !isSysmlDoc(editor.document)) return;
    const { document, selection } = editor;
    if (placeOf(document.uri, selection.active) === this.placed) return;
    this.placed = undefined;
    // The blank space before a declaration is part of its line, not of what encloses it.
    const { firstNonWhitespaceCharacterIndex, isEmptyOrWhitespace } = document.lineAt(selection.active.line);
    const { line, character } = selection.active;
    const params: ModelTreePathParams = {
      modelUri: document.uri.toString(),
      ...(this.lastProject ? { projectUri: this.lastProject } : {}),
      line,
      character: isEmptyOrWhitespace ? character : Math.max(character, firstNonWhitespaceCharacterIndex),
      everything: this.options.everything,
    };
    try {
      const { path: found } = await this.handles.client.sendRequest<ModelTreePathResult>(MODEL_TREE_PATH_METHOD, params);
      const project = found && this.projects?.find(({ projectUri }) => projectUri === found.projectUri);
      if (!isCurrent() || !project) return;
      let item = this.parentOfTop(project);
      if (found.isLibrary) item = { kind: "libraries", project, parent: item };
      else this.lastProject = project.projectUri;
      found.rows.forEach((row, index) => {
        item = { kind: "element", project, parent: item, row, isRoot: index === 0, isLibrary: found.isLibrary };
      });
      if (!item || idOf(item) === this.followed) return;
      const id = idOf(item);
      this.followed = id;
      try {
        await this.view?.reveal(item, { select: true, focus: false, expand: false });
      } catch (error) {
        if (this.followed === id) this.followed = undefined;
        throw error;
      }
    } catch (error) {
      // The end of an analysis reads the tree again, and then it follows.
      if (!isPendingAnalysisError(error) && !isClientNotRunningError(error)) logError("Model tree could not follow the cursor", error);
    }
  }

  /** Goes to the declaration of a row.
   *
   * @param isSelected whether the reader selected the row, which keeps the keyboard. The button of
   * a row does not select it: its editor becomes the active one, and the tree follows. */
  async open(item: ModelTreeItem | undefined, isSelected = true): Promise<void> {
    if (item?.kind !== "element") return;
    // What the cursor was on before is no longer where the reader is.
    if (this.followTimer) clearTimeout(this.followTimer);
    this.followTicket += 1;
    if (isSelected) this.followed = idOf(item);
    this.lastProject = item.project.projectUri;
    this.opening += 1;
    try {
      const { uri, range } = await openDeclaration(item.row.source, item.row.isNamed, isSelected);
      if (isSelected) this.placed = placeOf(uri, range.start);
    } catch (error) {
      void vscode.window.showErrorMessage(`SysMVP could not open the declaration: ${error instanceof Error ? error.message : String(error)}`);
    } finally {
      this.opening -= 1;
      if (!isSelected) this.scheduleFollow();
    }
  }

  /** The level below an element or the libraries. */
  private async rows(project: ModelTreeProject, below: ModelTreeRowsParams["below"]): Promise<ModelTreeRow[]> {
    const params: ModelTreeRowsParams = { projectUri: project.projectUri, below, everything: this.options.everything };
    const deadline = Date.now() + ANALYSIS_WAIT_MS;
    for (;;) {
      try {
        return (await this.handles.client.sendRequest<ModelTreeRowsResult>(MODEL_TREE_ROWS_METHOD, params)).rows;
      } catch (error) {
        if (this.disposed || !isPendingAnalysisError(error) || Date.now() >= deadline) {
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
        return this.elements(item, project, alphabetically(await this.rows(project, { node: "libraries" })), true, true);
      case "element":
        return this.elements(item, project, await this.rows(project, { node: "element", token: item.row.token }), false, item.isLibrary);
    }
  }

  getParent(item: ModelTreeItem): ModelTreeItem | undefined {
    return item.kind === "project" ? undefined : item.parent;
  }

  /** A project alone has no row of its own. */
  private parentOfTop(project: ModelTreeProject): ModelTreeItem | undefined {
    return this.projects?.length === 1 ? undefined : { kind: "project", project };
  }

  private top(project: ModelTreeProject): ModelTreeItem[] {
    const parent = this.parentOfTop(project);
    const elements = this.elements(parent, project, project.rows, true, false);
    return project.hasLibraries ? [...elements, { kind: "libraries", project, parent }] : elements;
  }

  private elements(
    parent: ModelTreeItem | undefined,
    project: ModelTreeProject,
    rows: readonly ModelTreeRow[],
    isRoot: boolean,
    isLibrary: boolean,
  ): ModelTreeItem[] {
    const ordered = this.options.alphabetical ? alphabetically(rows) : rows;
    return ordered.map((row) => ({ kind: "element", project, parent, row, isRoot, isLibrary }));
  }

  getTreeItem(item: ModelTreeItem): vscode.TreeItem {
    const { Collapsed, Expanded, None } = vscode.TreeItemCollapsibleState;
    const { projectUri } = item.project;
    if (item.kind === "project") {
      const shown = new vscode.TreeItem(path.posix.basename(vscode.Uri.parse(projectUri).path), Expanded);
      shown.id = idOf(item);
      shown.iconPath = new vscode.ThemeIcon("root-folder");
      return shown;
    }
    if (item.kind === "libraries") {
      const shown = new vscode.TreeItem("Libraries", Collapsed);
      shown.id = idOf(item);
      shown.iconPath = new vscode.ThemeIcon("library");
      return shown;
    }
    const { row, isRoot, isLibrary } = item;
    const { glyph, form } = iconOf(row);
    const file = path.posix.basename(vscode.Uri.parse(row.source.uri).path);
    const label = labelOf(row);
    const shown = new vscode.TreeItem(label, row.hasMembers ? Collapsed : None);
    shown.id = idOf(item);
    // No file is a level of the tree, so the top says which one declares it.
    shown.description = [descriptionOf(row), isRoot ? file : ""].filter(Boolean).join("  ");
    shown.tooltip = `${label}\n${kindInWords(row.kind)}, ${file}:${row.source.range[0] + 1}`;
    shown.accessibilityInformation = { label: `${label}, ${kindInWords(row.kind)}` };
    shown.iconPath = iconPath(glyph, form);
    shown.contextValue = row.view !== null && !isLibrary ? "view" : undefined;
    shown.command = { command: "sysmvp.modelTree.open", title: "Go to Declaration", arguments: [item] };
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

export function registerModelTree(context: vscode.ExtensionContext, handles: LspClientHandles): void {
  const tree = new ModelTreeView(context.workspaceState, handles);
  const view = vscode.window.createTreeView(MODEL_TREE_VIEW_ID, { treeDataProvider: tree, showCollapseAll: true });
  tree.attach(view);
  const command = (name: string, run: (item?: ModelTreeItem) => Promise<void>) => vscode.commands.registerCommand(`sysmvp.modelTree.${name}`, run);
  context.subscriptions.push(
    tree,
    view,
    command("open", (item) => tree.open(item)),
    command("openView", async (item) => {
      if (item?.kind !== "element" || item.row.view === null) return;
      // The Views panel shows the project of the active editor.
      await tree.open(item, false);
      await vscode.commands.executeCommand("sysmvp.diagram.showView", item.row.view);
    }),
    command("sortAlphabetically", () => tree.choose("alphabetical", true)),
    command("sortByPosition", () => tree.choose("alphabetical", false)),
    command("showEverything", () => tree.choose("everything", true)),
    command("showDeclarations", () => tree.choose("everything", false)),
    command("follow", () => tree.choose("following", true)),
    command("stopFollowing", () => tree.choose("following", false)),
  );
}
