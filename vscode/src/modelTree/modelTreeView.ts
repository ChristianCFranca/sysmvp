// The model tree: the packages of the project and what each one declares, in the SysMVP side bar.
//
// The server answers one level at a time (`sysmvp/modelTree`, `sysmvp/modelTreeRows`). The tree
// asks for the top when an analysis ends, and for the levels its reader opens. While an analysis
// runs it stays as it is.
//
// The tree also follows the cursor: it selects the row that declares what is at the cursor of the
// editor (`sysmvp/modelTreePath`). It does so only while it is visible, as the Explorer does.
//
// Its search (`sysmvp/modelTreeSearch`) is in `modelTreeSearch.ts`.
import * as path from "node:path";
import * as vscode from "vscode";
import { isSysmlDoc } from "../activation/configBridge";
import type { LspClientHandles } from "../activation/lspClient";
import type { ModelTreeContent } from "../generated/model-tree/ModelTreeContent";
import type { ModelTreeElementParams } from "../generated/model-tree/ModelTreeElementParams";
import type { ModelTreeElementResult } from "../generated/model-tree/ModelTreeElementResult";
import type { ModelTreeParams } from "../generated/model-tree/ModelTreeParams";
import type { ModelTreePath } from "../generated/model-tree/ModelTreePath";
import type { ModelTreePathParams } from "../generated/model-tree/ModelTreePathParams";
import type { ModelTreePathResult } from "../generated/model-tree/ModelTreePathResult";
import type { ModelTreeProject } from "../generated/model-tree/ModelTreeProject";
import type { ModelTreeResult } from "../generated/model-tree/ModelTreeResult";
import type { ModelTreeRow } from "../generated/model-tree/ModelTreeRow";
import type { ModelTreeRowsParams } from "../generated/model-tree/ModelTreeRowsParams";
import type { ModelTreeRowsResult } from "../generated/model-tree/ModelTreeRowsResult";
import type { ModelTreeSearchParams } from "../generated/model-tree/ModelTreeSearchParams";
import type { ModelTreeSearchResult } from "../generated/model-tree/ModelTreeSearchResult";
import {
  MODEL_TREE_ELEMENT_METHOD,
  MODEL_TREE_METHOD,
  MODEL_TREE_PATH_METHOD,
  MODEL_TREE_ROWS_METHOD,
  MODEL_TREE_SEARCH_METHOD,
} from "../generated/model-tree/schemaVersion";
import { logError } from "../logger";
import { isClientNotRunningError, isPendingAnalysisError } from "../providers/lspModelProvider";
import { createViewAt } from "../forkView/createView";
import type { ElementInViews, ViewedElement } from "../forkView/elementInViews";
import { openDeclaration } from "../providers/openDeclaration";
import { SHOW_TRACE_COMMAND, type Anchor } from "../traceMap/traceMapView";
import { chooseContent, hiddenInWords, kindsInWords } from "./modelTreeFilter";
import { iconSvg, type Form, type Glyph } from "./modelTreeIcons";
import { ModelTreeProblems, placeOfProject, placeOfRow } from "./modelTreeProblems";
import { alphabetically, descriptionOf, iconOf, isSupport, kindInWords, labelOf, unwrapped } from "./modelTreeRows";
import { searchModelTree, type ElementItem, type SearchedTree } from "./modelTreeSearch";

/** The view's id in package.json. */
export const MODEL_TREE_VIEW_ID = "sysmvpModelTree";
/** Quiet time after the model changes before the server is asked. */
export const REFRESH_DELAY_MS = 150;
/** Quiet time after the cursor moves before the server is asked. */
export const FOLLOW_DELAY_MS = 150;

/** How long an opened row or a search waits for an analysis in progress. */
const ANALYSIS_WAIT_MS = 30_000;

/** How many elements of one level a filter opens. Each is a request, and past this the level itself is long to read. */
export const MAX_OPENED = 50;

/** Where the filter is kept. */
const CONTENT_KEY = "sysmvp.modelTree.content";

/** The reader's other choices. Each is a context key too, for the buttons of the view. */
const DEFAULTS = { alphabetical: false, following: true };
type Option = keyof typeof DEFAULTS;
const OPTIONS = Object.keys(DEFAULTS) as Option[];
const optionKey = (option: Option) => `sysmvp.modelTree.${option}`;

export type ModelTreeItem =
  | { kind: "project"; project: ModelTreeProject }
  | { kind: "libraries"; project: ModelTreeProject; parent: ModelTreeItem | undefined }
  | { kind: "element"; project: ModelTreeProject; parent: ModelTreeItem | undefined; row: ModelTreeRow; isRoot: boolean; isLibrary: boolean; isOpened?: boolean };

/** Names an item for as long as its element is declared, across answers of the server. */
function idOf(item: ModelTreeItem): string {
  const { projectUri } = item.project;
  switch (item.kind) {
    case "project":
      return projectUri;
    case "libraries":
      return `${projectUri}#libraries`;
    case "element":
      // VS Code keeps what the reader opened by its name, and a filter opens the way to what it
      // leaves: that is another item.
      return `${projectUri}#${item.row.token}${item.row.isContext ? "#context" : ""}`;
  }
}

const placeOf = (uri: vscode.Uri, { line, character }: vscode.Position) => `${uri.toString()}#${line}:${character}`;

export class ModelTreeView implements vscode.TreeDataProvider<ModelTreeItem>, SearchedTree, vscode.Disposable {
  private readonly disposables: vscode.Disposable[] = [];
  private readonly changed = new vscode.EventEmitter<void>();
  readonly onDidChangeTreeData = this.changed.event;
  private readonly options: Record<Option, boolean>;
  private content: ModelTreeContent;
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
  /** How many declarations are opening and searches are open, which the tree goes by meanwhile. */
  private led = 0;
  private followTimer: ReturnType<typeof setTimeout> | undefined;
  private followTicket = 0;

  constructor(
    private readonly state: vscode.Memento,
    private readonly handles: Pick<LspClientHandles, "client" | "clientReadyPromise" | "onAnalysisStatusChanged">,
  ) {
    this.firstAnswer = new Promise((resolve) => (this.answered = resolve));
    this.options = { ...DEFAULTS };
    for (const option of OPTIONS) this.options[option] = state.get(optionKey(option), DEFAULTS[option]);
    this.content = { everything: false, kinds: [], ...state.get<Partial<ModelTreeContent>>(CONTENT_KEY, {}) };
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
    this.publishContent();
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
    if (option === "alphabetical") this.changed.fire();
    else {
      this.followed = undefined;
      this.placed = undefined;
      this.scheduleFollow(0);
    }
    await this.state.update(optionKey(option), value);
  }

  /** Asks what the tree shows. */
  async filter(): Promise<void> {
    const content = await chooseContent(this.content, (glyph) => iconPath(glyph, "definition"));
    if (content) await this.show(content);
  }

  async show(content: ModelTreeContent): Promise<void> {
    this.content = content;
    this.publishContent();
    // The tree may hide the row of the cursor, or have it again.
    this.placed = undefined;
    this.schedule(0);
    await this.state.update(CONTENT_KEY, content);
  }

  private publishContent(): void {
    const { everything, kinds } = this.content;
    void vscode.commands.executeCommand("setContext", "sysmvp.modelTree.filtered", everything || kinds.length > 0);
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
    const { content } = this;
    try {
      await this.handles.clientReadyPromise;
      const { projects, problems } = await this.handles.client.sendRequest<ModelTreeResult>(MODEL_TREE_METHOD, { content } satisfies ModelTreeParams);
      if (ticket !== this.ticket) return;
      this.isStale = false;
      const kinds = kindsInWords(content.kinds);
      const isEmptied = projects.every(({ rows }) => rows.length === 0);
      this.say([...problems, ...(kinds ? [`Only ${kinds}${isEmptied ? ": the model has none" : ""}.`] : [])].join("\n") || undefined);
      this.receive(projects);
    } catch (error) {
      // While an analysis runs the server has no answer, and its end wakes the tree again.
      if (ticket !== this.ticket || isPendingAnalysisError(error)) return;
      if (!isClientNotRunningError(error)) {
        logError("Model tree request failed", error);
        this.say(error instanceof Error ? error.message : String(error));
      }
      if (!this.projects) this.receive([]);
    }
  }

  private receive(projects: readonly ModelTreeProject[]): void {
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
    const isCurrent = () => ticket === this.followTicket && this.led === 0 && this.options.following && this.view?.visible === true;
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
      content: this.content,
    };
    try {
      const { path: found } = await this.handles.client.sendRequest<ModelTreePathResult>(MODEL_TREE_PATH_METHOD, params);
      const item = found && this.itemAt(found);
      if (!isCurrent()) return;
      if (!item) {
        this.followed = undefined;
        return;
      }
      if (!item.isLibrary) this.lastProject = item.project.projectUri;
      if (idOf(item) !== this.followed) await this.reveal(item);
    } catch (error) {
      // The end of an analysis reads the tree again, and then it follows.
      if (!isPendingAnalysisError(error) && !isClientNotRunningError(error)) logError("Model tree could not follow the cursor", error);
    }
  }

  private async reveal(item: ElementItem): Promise<void> {
    const id = idOf(item);
    this.followed = id;
    try {
      await this.view?.reveal(item, { select: true, focus: false, expand: false });
    } catch (error) {
      if (this.followed === id) this.followed = undefined;
      throw error;
    }
  }

  /** The last row of a path, below the others. */
  private itemAt({ projectUri, isLibrary, rows }: ModelTreePath): ElementItem | undefined {
    const project = this.projects?.find((open) => open.projectUri === projectUri);
    if (!project) return undefined;
    let item: ElementItem | undefined;
    let parent = this.parentOfTop(project);
    if (isLibrary) parent = { kind: "libraries", project, parent };
    rows.forEach((row, index) => {
      item = { kind: "element", project, parent, row, isRoot: index === 0, isLibrary };
      parent = item;
    });
    return item;
  }

  // ---------------------------------------------------------------------------------------------
  // Searching
  // ---------------------------------------------------------------------------------------------

  get hidden(): string | undefined {
    return hiddenInWords(this.content);
  }

  /** Opens the search. When it ends without a choice, the tree goes back to where it was. */
  async openSearch(): Promise<void> {
    if (!this.view?.visible) await vscode.commands.executeCommand(`${MODEL_TREE_VIEW_ID}.focus`);
    const { followed } = this;
    const before = this.view?.selection[0];
    this.led += 1;
    try {
      const isChosen = await searchModelTree(this);
      if (!isChosen && before?.kind === "element") {
        const now = this.view?.selection[0];
        if (!now || idOf(now) !== idOf(before)) await this.select(before);
        // The reader may have left the row of the cursor, and only the cursor leads back to it.
        this.followed = followed;
      }
    } finally {
      this.led -= 1;
      this.scheduleFollow(0);
    }
  }

  async search(query: string, isWanted: () => boolean): Promise<{ items: ElementItem[]; total: number } | undefined> {
    await this.firstAnswer;
    const params: ModelTreeSearchParams = { query, content: this.content };
    const found = await this.ask<ModelTreeSearchResult>(MODEL_TREE_SEARCH_METHOD, params, isWanted);
    // The server knows of a new project before the tree does.
    const isNew = ({ projectUri }: ModelTreePath) => !this.projects?.some((open) => open.projectUri === projectUri);
    const deadline = Date.now() + ANALYSIS_WAIT_MS;
    while (this.isStale && found?.matches.some(isNew) && isWanted() && !this.disposed && Date.now() < deadline) await soon();
    return found && { items: found.matches.flatMap((match) => this.itemAt(match) ?? []), total: found.total };
  }

  async select(item: ElementItem): Promise<void> {
    try {
      await this.reveal(item);
    } catch (error) {
      logError("Model tree could not show a result", error);
    }
  }

  async goTo(item: ElementItem): Promise<void> {
    await this.select(item);
    await this.open(item, false);
  }

  iconOf({ row }: ElementItem): { light: vscode.Uri; dark: vscode.Uri } {
    const { glyph, form } = iconOf(row);
    return iconPath(glyph, form);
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
    this.led += 1;
    try {
      const { uri, range } = await openDeclaration(item.row.source, item.row.isNamed, isSelected);
      if (isSelected) this.placed = placeOf(uri, range.start);
    } catch (error) {
      void vscode.window.showErrorMessage(`SysMVP could not open the declaration: ${error instanceof Error ? error.message : String(error)}`);
    } finally {
      this.led -= 1;
      if (!isSelected) this.scheduleFollow();
    }
  }

  /** The level below an element or the libraries. */
  private async rows(project: ModelTreeProject, below: ModelTreeRowsParams["below"]): Promise<ModelTreeRow[]> {
    const params: ModelTreeRowsParams = { projectUri: project.projectUri, below, content: this.content };
    try {
      return (await this.ask<ModelTreeRowsResult>(MODEL_TREE_ROWS_METHOD, params))?.rows ?? [];
    } catch (error) {
      // What stays unread is read when the analysis ends.
      if (!isPendingAnalysisError(error) && !isClientNotRunningError(error)) logError("Model tree request failed", error);
      return [];
    }
  }

  /** The answer of the server once no analysis runs, or none when nobody wants it any more. */
  private async ask<Answer>(method: string, params: object, isWanted = () => true): Promise<Answer | undefined> {
    const deadline = Date.now() + ANALYSIS_WAIT_MS;
    while (!this.disposed && isWanted()) {
      try {
        return await this.handles.client.sendRequest<Answer>(method, params);
      } catch (error) {
        if (!isPendingAnalysisError(error) || Date.now() >= deadline) throw error;
        await soon();
      }
    }
    return undefined;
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
    const isShort = rows.filter(({ isContext }) => isContext).length <= MAX_OPENED;
    return ordered.map((row) => ({ kind: "element", project, parent, row, isRoot, isLibrary, isOpened: row.isContext && !isLibrary && isShort }));
  }

  getTreeItem(item: ModelTreeItem): vscode.TreeItem {
    const { Collapsed, Expanded, None } = vscode.TreeItemCollapsibleState;
    const { projectUri } = item.project;
    if (item.kind === "project") {
      const shown = new vscode.TreeItem(path.posix.basename(vscode.Uri.parse(projectUri).path), Expanded);
      shown.id = idOf(item);
      shown.iconPath = new vscode.ThemeIcon("root-folder");
      shown.resourceUri = placeOfProject(item.project);
      return shown;
    }
    if (item.kind === "libraries") {
      const shown = new vscode.TreeItem("Libraries", Collapsed);
      shown.id = idOf(item);
      shown.iconPath = new vscode.ThemeIcon("library");
      return shown;
    }
    const { row, isRoot, isLibrary } = item;
    const file = fileOf(row);
    const label = labelOf(row);
    const shown = new vscode.TreeItem(label, row.hasMembers ? (item.isOpened ? Expanded : Collapsed) : None);
    shown.id = idOf(item);
    // No file is a level of the tree, so the top says which one declares it.
    shown.description = [descriptionOf(row), isRoot ? file : ""].filter(Boolean).join("  ");
    shown.accessibilityInformation = { label: `${label}, ${kindInWords(row.kind)}` };
    shown.iconPath = this.iconOf(item);
    if (!isLibrary) shown.resourceUri = placeOfRow(row, item.project, isRoot);
    // What its menu offers: see `view/item/context` in package.json.
    shown.contextValue = [
      "element",
      row.isNamed ? "named" : "",
      isSupport(row) ? "" : "traced",
      isViewable(item) ? "viewable" : "",
      row.view !== null && !isLibrary ? "view" : "",
    ].filter(Boolean).join(" ");
    shown.command = { command: "sysmvp.modelTree.open", title: "Go to Declaration", arguments: [item] };
    return shown;
  }

  /** Writes the tooltip of a row when the pointer rests on it: what it is and its `doc`. */
  async resolveTreeItem(shown: vscode.TreeItem, item: ModelTreeItem, token: vscode.CancellationToken): Promise<vscode.TreeItem> {
    if (item.kind !== "element") return shown;
    const { row, project } = item;
    const about = `${labelOf(row)}\n${kindInWords(row.kind)}, ${fileOf(row)}:${row.source.range[0] + 1}`;
    shown.tooltip = about;
    try {
      const text = (await this.ofElement(row, project, () => !token.isCancellationRequested))?.documentation;
      if (text) shown.tooltip = `${about}\n\n${unwrapped(text)}`;
    } catch (error) {
      if (!isPendingAnalysisError(error) && !isClientNotRunningError(error)) logError("Model tree request failed", error);
    }
    return shown;
  }

  private ofElement({ token }: ModelTreeRow, { projectUri }: ModelTreeProject, isWanted?: () => boolean): Promise<ModelTreeElementResult | undefined> {
    return this.ask<ModelTreeElementResult>(MODEL_TREE_ELEMENT_METHOD, { projectUri, token } satisfies ModelTreeElementParams, isWanted);
  }

  // ---------------------------------------------------------------------------------------------
  // The menu of a row
  // ---------------------------------------------------------------------------------------------

  async copyQualifiedName(item: ModelTreeItem | undefined): Promise<void> {
    if (item?.kind !== "element") return;
    try {
      const name = (await this.ofElement(item.row, item.project))?.qualifiedName;
      if (!name) return void vscode.window.showInformationMessage(`No name refers only to ${labelOf(item.row)}: it, or what it is in, shares its name or has none.`);
      await vscode.env.clipboard.writeText(name);
      vscode.window.setStatusBarMessage(`Copied ${name}`, 3000);
    } catch (error) {
      void vscode.window.showErrorMessage(`SysMVP could not read the name: ${error instanceof Error ? error.message : String(error)}`);
    }
  }

  async showTrace(item: ModelTreeItem | undefined): Promise<void> {
    if (item?.kind !== "element") return;
    const anchor: Anchor = { modelUri: item.row.source.uri, projectUri: item.project.projectUri };
    await vscode.commands.executeCommand(SHOW_TRACE_COMMAND, anchor, item.row.token);
  }

  async createView(item: ModelTreeItem | undefined): Promise<void> {
    if (item?.kind !== "element") return;
    const [line, character] = item.row.source.range;
    await createViewAt(vscode.Uri.parse(item.row.source.uri), new vscode.Position(line, character));
  }

  async showInView(item: ModelTreeItem | undefined, views: ElementInViews): Promise<void> {
    if (item?.kind !== "element") return;
    // The Views panel shows the project of the active editor.
    if ((this.projects?.length ?? 0) > 1) await this.open(item, false);
    await this.withViews(() => views.show(viewed(item), () => this.createView(item)));
  }

  async addToView(item: ModelTreeItem | undefined, views: ElementInViews): Promise<void> {
    if (item?.kind === "element") await this.withViews(() => views.add(viewed(item)));
  }

  private async withViews(act: () => Promise<void>): Promise<void> {
    try {
      await act();
    } catch (error) {
      void vscode.window.showErrorMessage(`SysMVP could not read the views: ${error instanceof Error ? error.message : String(error)}`);
    }
  }
}

const URI_LIST = "text/uri-list";

/** Lets a row be taken to the Views panel. Nothing is dropped on the tree itself. */
export class ModelTreeDrag implements vscode.TreeDragAndDropController<ModelTreeItem> {
  readonly dropMimeTypes: readonly string[] = [];
  readonly dragMimeTypes: readonly string[] = [URI_LIST];

  /** @param drag receives the element that a view can take, or none, at the start of every drag. */
  constructor(private readonly drag: (element: ViewedElement | undefined) => void) {}

  handleDrag([item]: readonly ModelTreeItem[], data: vscode.DataTransfer): void {
    const isElement = item?.kind === "element";
    // VS Code does not say when a drag ended without a drop, so each one replaces the last.
    this.drag(isElement && isViewable(item) ? viewed(item) : undefined);
    if (!isElement) return;
    // An editor the row is dropped on opens the file. Without this it would look for the address
    // that the row has for its marks.
    data.set(URI_LIST, new vscode.DataTransferItem(item.row.source.uri));
  }
}

const viewed = ({ row, project }: ElementItem): ViewedElement => ({ projectUri: project.projectUri, token: row.token, label: labelOf(row) });

/** Whether a view can show the element: those of the libraries and the views themselves are left out. */
const isViewable = ({ row, isLibrary }: ElementItem) =>
  !isSupport(row) && !isLibrary && !/^(View|Viewpoint|Rendering)(Definition|Usage)$/.test(row.kind);

const soon = () => new Promise((resolve) => setTimeout(resolve, REFRESH_DELAY_MS));

const fileOf = (row: ModelTreeRow) => path.posix.basename(vscode.Uri.parse(row.source.uri).path);

const iconPaths = new Map<string, { light: vscode.Uri; dark: vscode.Uri }>();

function iconPath(glyph: Glyph, form: Form): { light: vscode.Uri; dark: vscode.Uri } {
  const key = `${glyph} ${form}`;
  const image = (theme: "light" | "dark") =>
    vscode.Uri.parse(`data:image/svg+xml;base64,${Buffer.from(iconSvg(glyph, form, theme)).toString("base64")}`);
  const found = iconPaths.get(key) ?? { light: image("light"), dark: image("dark") };
  iconPaths.set(key, found);
  return found;
}

export function registerModelTree(context: vscode.ExtensionContext, handles: LspClientHandles, views: ElementInViews): void {
  const tree = new ModelTreeView(context.workspaceState, handles);
  const view = vscode.window.createTreeView(MODEL_TREE_VIEW_ID, {
    treeDataProvider: tree,
    showCollapseAll: true,
    dragAndDropController: new ModelTreeDrag((element) => views.drag(element)),
  });
  tree.attach(view);
  const problems = new ModelTreeProblems((file) => handles.client.diagnostics?.get(file) ?? []);
  const command = (name: string, run: (item?: ModelTreeItem) => Promise<void>) => vscode.commands.registerCommand(`sysmvp.modelTree.${name}`, run);
  context.subscriptions.push(
    tree,
    view,
    problems,
    vscode.window.registerFileDecorationProvider(problems),
    command("open", (item) => tree.open(item)),
    command("openView", async (item) => {
      if (item?.kind !== "element" || item.row.view === null) return;
      // The Views panel shows the project of the active editor.
      await tree.open(item, false);
      await vscode.commands.executeCommand("sysmvp.diagram.showView", item.row.view);
    }),
    command("sortAlphabetically", () => tree.choose("alphabetical", true)),
    command("sortByPosition", () => tree.choose("alphabetical", false)),
    command("filter", () => tree.filter()),
    command("changeFilter", () => tree.filter()),
    command("showTrace", (item) => tree.showTrace(item)),
    command("createView", (item) => tree.createView(item)),
    command("showInView", (item) => tree.showInView(item, views)),
    command("addToView", (item) => tree.addToView(item, views)),
    command("copyQualifiedName", (item) => tree.copyQualifiedName(item)),
    command("search", () => tree.openSearch()),
    command("follow", () => tree.choose("following", true)),
    command("stopFollowing", () => tree.choose("following", false)),
  );
}
