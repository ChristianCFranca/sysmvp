// The view picker of the fork's view webview: a search box over the model's views, the views
// grouped by the packages that own them, the reader's pinned and recent views, and the views
// showing the element at the editor's cursor. Search and grouping live in viewPicker.ts.
import type { ViewKind } from "../generated/diagram-product/ViewKind";
import type { ForkViewCatalog, ForkViewFollow, ForkViewOption } from "./forkViewProtocol";
import { ancestorPaths, buildTree, kindLabel, searchViews, type PickerTreeNode } from "./viewPicker";

/** Up to this many views, every group starts open; past it only those leading to the open view. */
const OPEN_ALL_GROUPS = 24;
/** Recent views listed, not counting the open one. */
const RECENT_LISTED = 5;

const ICON = (body: string) => `<svg viewBox="0 0 16 16" width="16" height="16" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.2" stroke-linecap="round" stroke-linejoin="round">${body}</svg>`;

const KIND_ICONS: Record<ViewKind, string> = {
  "general-view": ICON('<rect x="5" y="1.5" width="6" height="4" rx=".5"/><rect x="1.5" y="10.5" width="5" height="4" rx=".5"/><rect x="9.5" y="10.5" width="5" height="4" rx=".5"/><path d="M8 5.5V8M4 10.5V8h8v2.5"/>'),
  "interconnection-view": ICON('<rect x="1.5" y="2.5" width="13" height="11" rx="1"/><rect x="3.5" y="6" width="3.5" height="4"/><rect x="9" y="6" width="3.5" height="4"/><path d="M7 8h2"/>'),
  "action-flow-view": ICON('<circle cx="2.5" cy="8" r="1.2" fill="currentColor"/><rect x="5" y="5.5" width="6" height="5" rx="2"/><path d="M3.7 8H5M11 8h3.5M12.5 6.5 14.5 8l-2 1.5"/>'),
  "state-transition-view": ICON('<rect x="1.5" y="5" width="5" height="6" rx="2.2"/><rect x="9.5" y="5" width="5" height="6" rx="2.2"/><path d="M6.5 7h3M8.3 5.8 9.5 7 8.3 8.2"/>'),
  "sequence-view": ICON('<path d="M4 2v12M12 2v12" stroke-dasharray="1.5 1.5"/><path d="M4 6h8M10.5 4.8 12 6l-1.5 1.2M12 10H4M5.5 8.8 4 10l1.5 1.2"/>'),
  "browser-view": ICON('<path d="M3 2v11M3 5h3M3 9h3M3 13h3"/><rect x="7" y="3.5" width="7" height="3" rx=".5"/><rect x="7" y="7.5" width="7" height="3" rx=".5"/><rect x="7" y="11.5" width="7" height="3" rx=".5"/>'),
  "grid-view": ICON('<rect x="1.5" y="2.5" width="13" height="11" rx="1"/><path d="M1.5 6.2h13M1.5 9.8h13M5.8 2.5v11M10.2 2.5v11"/>'),
  "geometry-view": ICON('<path d="M8 1.8 14 5v6l-6 3.2L2 11V5Z"/><path d="M2 5l6 3.2L14 5M8 8.2v6"/>'),
};
const CHEVRON = ICON('<path d="M6 4l4 4-4 4"/>');
const CHEVRON_DOWN = ICON('<path d="M4 6l4 4 4-4"/>');
const STAR = ICON('<path d="M8 1.8l1.9 3.9 4.3.6-3.1 3 .7 4.3L8 11.6l-3.8 2 .7-4.3-3.1-3 4.3-.6Z"/>');
const STAR_FILLED = STAR.replace('fill="none"', 'fill="currentColor"');
export const FOLLOW_ICON = ICON('<circle cx="8" cy="8" r="5.5"/><circle cx="8" cy="8" r="1.6" fill="currentColor"/><path d="M8 .8v2.4M8 12.8v2.4M.8 8h2.4M12.8 8h2.4"/>');

const DECLARATION_ICON = ICON('<path d="M4 5V1.5h5.5L13 5v9.5H4V12"/><path d="M9.5 1.5V5H13"/><path d="M1 8.5h7M5.8 6.3 8 8.5l-2.2 2.2"/>');

/** What the picker keeps across reloads of the webview: the groups the reader opened or closed. */
export type PickerState = { groups: Record<string, boolean> };

export interface ViewPickerHost {
  select(handle: string): void;
  goToDeclaration(handle: string): void;
  pin(key: string, pinned: boolean): void;
  setFollow(enabled: boolean): void;
  loadState(): PickerState | undefined;
  saveState(state: PickerState): void;
}

type Row =
  | { type: "heading"; text: string }
  | { type: "group"; node: Extract<PickerTreeNode, { type: "package" }>; depth: number; open: boolean }
  | { type: "view"; view: ForkViewOption; depth: number; context?: string; marks?: Array<[number, number]> }
  | { type: "empty"; text: string };

export function createViewPicker(host: ViewPickerHost) {
  const button = document.getElementById("fv-picker") as HTMLButtonElement;
  const followButton = document.getElementById("fv-follow") as HTMLButtonElement;
  const declarationButton = document.getElementById("fv-declaration") as HTMLButtonElement;
  const popover = document.getElementById("fv-popover") as HTMLDivElement;
  const search = document.getElementById("fv-search") as HTMLInputElement;
  const note = document.getElementById("fv-follow-note") as HTMLDivElement;
  const list = document.getElementById("fv-list") as HTMLDivElement;

  let catalog: ForkViewCatalog = { views: [], pinned: [], recent: [] };
  let selected: string | undefined;
  let follow: ForkViewFollow = { enabled: false, element: null, handles: [], indexing: null };
  let groups: Record<string, boolean> = host.loadState()?.groups ?? {};
  /** Rows that take the keyboard: groups and views, in the order shown. */
  let interactive: HTMLElement[] = [];
  let active = -1;

  const byHandle = () => new Map(catalog.views.map((view) => [view.handle, view]));
  const selectedView = () => catalog.views.find((view) => view.handle === selected);

  function groupOpen(path: string): boolean {
    if (path in groups) return groups[path];
    const current = selectedView();
    return catalog.views.length <= OPEN_ALL_GROUPS || (!!current && ancestorPaths(current).includes(path));
  }

  function showButton(): void {
    const current = selectedView();
    button.replaceChildren();
    const icon = document.createElement("span");
    icon.className = "fv-kind";
    icon.innerHTML = current ? KIND_ICONS[current.kind] : "";
    const name = document.createElement("span");
    name.className = "fv-picker-name";
    name.textContent = current?.name ?? (catalog.views.length ? "Choose a view" : "No views");
    const chevron = document.createElement("span");
    chevron.className = "fv-picker-chevron";
    chevron.innerHTML = CHEVRON_DOWN;
    button.append(icon, name);
    if (follow.enabled && follow.element) {
      const badge = document.createElement("span");
      badge.className = "fv-badge";
      badge.textContent = String(follow.handles.length);
      badge.title = `${follow.handles.length} view${follow.handles.length === 1 ? "" : "s"} show ${follow.element}`;
      button.append(badge);
    }
    button.append(chevron);
    button.title = current ? `${current.name} · ${kindLabel(current.kind)}${current.namespaces.length ? ` · ${current.namespaces[current.namespaces.length - 1].name}` : ""} (/ to search)` : "Go to view (/)";
    followButton.innerHTML = FOLLOW_ICON;
    followButton.classList.toggle("fv-on", follow.enabled);
    followButton.setAttribute("aria-pressed", String(follow.enabled));
    followButton.title = follow.enabled ? "Stop following the cursor" : "Follow the cursor: list only the views that show the element at the cursor";
    followButton.setAttribute("aria-label", followButton.title);
    declarationButton.disabled = !current;
    declarationButton.title = current ? `Go to the declaration of ${current.name} (F12)` : "Go to declaration";
    declarationButton.setAttribute("aria-label", declarationButton.title);
  }

  /** The rows to show: search results for a query; else the views following the cursor; else
   * pinned, recent and every view by package. */
  function rows(): Row[] {
    const query = search.value.trim();
    const views = byHandle();
    let pool = catalog.views;
    const out: Row[] = [];
    if (follow.enabled) {
      const showing = new Set(follow.handles);
      pool = catalog.views.filter((view) => showing.has(view.handle));
    }
    if (query) {
      const found = searchViews(pool, query);
      if (found.length === 0) out.push({ type: "empty", text: follow.enabled ? "No view showing this element matches." : "No view matches." });
      for (const match of found) out.push({ type: "view", view: match.view, depth: 0, context: packagePath(match.view), marks: match.marks });
      return out;
    }
    if (follow.enabled) {
      if (pool.length === 0 && !follow.indexing) out.push({ type: "empty", text: follow.element ? `No view shows ${follow.element}.` : "Put the cursor on an element in a SysML file." });
      for (const view of [...pool].sort((a, b) => a.name.localeCompare(b.name))) out.push({ type: "view", view, depth: 0, context: packagePath(view) });
      return out;
    }
    const byKey = new Map(catalog.views.map((view) => [view.key, view]));
    const pinned = catalog.pinned.map((key) => byKey.get(key)).filter((view): view is ForkViewOption => !!view);
    const recent = catalog.recent
      .map((key) => byKey.get(key))
      .filter((view): view is ForkViewOption => !!view && view.handle !== selected)
      .slice(0, RECENT_LISTED);
    const sections = pinned.length > 0 || recent.length > 0;
    if (pinned.length > 0) {
      out.push({ type: "heading", text: "Pinned" });
      for (const view of pinned) out.push({ type: "view", view, depth: 0, context: packagePath(view) });
    }
    if (recent.length > 0) {
      out.push({ type: "heading", text: "Recent" });
      for (const view of recent) out.push({ type: "view", view, depth: 0, context: packagePath(view) });
    }
    if (sections) out.push({ type: "heading", text: `All views (${views.size})` });
    const walk = (nodes: PickerTreeNode[], depth: number) => {
      for (const node of nodes) {
        if (node.type === "view") out.push({ type: "view", view: node.view, depth, context: node.context });
        else {
          const open = groupOpen(node.path);
          out.push({ type: "group", node, depth, open });
          if (open) walk(node.children, depth + 1);
        }
      }
    };
    walk(buildTree(catalog.views), 0);
    if (catalog.views.length === 0) out.push({ type: "empty", text: "The model declares no views." });
    return out;
  }

  function packagePath(view: ForkViewOption): string {
    return view.namespaces.map((namespace) => namespace.name).join("::");
  }

  function markedName(name: string, marks: Array<[number, number]> = []): DocumentFragment {
    const fragment = document.createDocumentFragment();
    let at = 0;
    for (const [start, end] of marks) {
      if (start > at) fragment.append(name.slice(at, start));
      const mark = document.createElement("mark");
      mark.textContent = name.slice(start, end);
      fragment.append(mark);
      at = end;
    }
    fragment.append(name.slice(at));
    return fragment;
  }

  function renderList(keepActive = false): void {
    const previous = keepActive ? interactive[active]?.dataset.id : undefined;
    list.replaceChildren();
    interactive = [];
    const pinned = new Set(catalog.pinned);
    for (const row of rows()) {
      const element = document.createElement("div");
      if (row.type === "heading" || row.type === "empty") {
        element.className = row.type === "heading" ? "fv-heading" : "fv-empty";
        element.textContent = row.text;
        list.append(element);
        continue;
      }
      element.style.paddingLeft = `${6 + row.depth * 14}px`;
      if (row.type === "group") {
        element.className = "fv-row fv-group";
        element.dataset.id = `g:${row.node.path}`;
        element.setAttribute("role", "option");
        element.setAttribute("aria-expanded", String(row.open));
        const chevron = document.createElement("span");
        chevron.className = "fv-chevron";
        chevron.innerHTML = row.open ? CHEVRON_DOWN : CHEVRON;
        const label = document.createElement("span");
        label.className = "fv-label";
        label.textContent = row.node.label;
        const count = document.createElement("span");
        count.className = "fv-count";
        count.textContent = String(row.node.count);
        element.append(chevron, label, count);
        element.addEventListener("click", () => toggleGroup(row.node.path, !row.open));
      } else {
        const view = row.view;
        const isPinned = pinned.has(view.key);
        element.className = "fv-row fv-view";
        element.classList.toggle("fv-current", view.handle === selected);
        element.dataset.id = `v:${view.handle}`;
        element.dataset.handle = view.handle;
        element.setAttribute("role", "option");
        element.setAttribute("aria-selected", String(view.handle === selected));
        element.title = `${view.name} · ${kindLabel(view.kind)}${row.context ? ` · ${row.context}` : ""}`;
        const icon = document.createElement("span");
        icon.className = "fv-kind";
        icon.innerHTML = KIND_ICONS[view.kind];
        const label = document.createElement("span");
        label.className = "fv-label";
        label.append(markedName(view.name, row.marks));
        element.append(icon, label);
        if (row.context) {
          const context = document.createElement("span");
          context.className = "fv-context";
          context.textContent = row.context;
          element.append(context);
        }
        const star = document.createElement("button");
        star.className = "fv-star";
        star.classList.toggle("fv-pinned", isPinned);
        star.tabIndex = -1;
        star.innerHTML = isPinned ? STAR_FILLED : STAR;
        star.title = isPinned ? "Unpin" : "Pin to the top";
        star.setAttribute("aria-label", star.title);
        star.addEventListener("click", (event) => {
          event.stopPropagation();
          host.pin(view.key, !isPinned);
        });
        const declaration = document.createElement("button");
        declaration.className = "fv-declaration";
        declaration.tabIndex = -1;
        declaration.innerHTML = DECLARATION_ICON;
        declaration.title = "Go to declaration (F12)";
        declaration.setAttribute("aria-label", `Go to the declaration of ${view.name}`);
        declaration.addEventListener("click", (event) => {
          event.stopPropagation();
          goToDeclaration(view.handle);
        });
        element.append(declaration, star);
        element.addEventListener("click", () => choose(view.handle));
      }
      element.addEventListener("mousemove", () => setActive(interactive.indexOf(element)));
      interactive.push(element);
      list.append(element);
    }
    const kept = previous ? interactive.findIndex((element) => element.dataset.id === previous) : -1;
    const current = interactive.findIndex((element) => element.dataset.handle === selected);
    setActive(kept >= 0 ? kept : search.value.trim() ? 0 : current >= 0 ? current : 0, true);
  }

  function setActive(index: number, scroll = false): void {
    if (index < 0 || index >= interactive.length) index = interactive.length ? Math.max(0, Math.min(index, interactive.length - 1)) : -1;
    interactive[active]?.classList.remove("fv-active");
    interactive[active]?.removeAttribute("id");
    active = index;
    const element = interactive[active];
    if (!element) return search.removeAttribute("aria-activedescendant");
    element.classList.add("fv-active");
    element.id = "fv-active-row";
    search.setAttribute("aria-activedescendant", element.id);
    if (scroll) element.scrollIntoView({ block: "nearest" });
  }

  function toggleGroup(path: string, open: boolean): void {
    groups = { ...groups, [path]: open };
    host.saveState({ groups });
    renderList(true);
  }

  function showNote(): void {
    if (!follow.enabled) {
      note.hidden = true;
      return;
    }
    note.hidden = false;
    const indexing = follow.indexing ? ` Reading views… ${follow.indexing.done}/${follow.indexing.total}` : "";
    note.replaceChildren();
    const icon = document.createElement("span");
    icon.className = "fv-kind";
    icon.innerHTML = FOLLOW_ICON;
    const text = document.createElement("span");
    if (follow.element) {
      text.append("Views showing ");
      const strong = document.createElement("strong");
      strong.textContent = follow.element;
      text.append(strong, `.${indexing}`);
    } else text.append(`Following the cursor.${indexing}`);
    note.append(icon, text);
  }

  function choose(handle: string): void {
    close();
    if (handle !== selected) host.select(handle);
  }

  /** Leaves for the text; the view on screen stays the one it was. */
  function goToDeclaration(handle: string | undefined): void {
    close();
    if (handle) host.goToDeclaration(handle);
  }

  function open(): void {
    if (!popover.hidden) return;
    popover.hidden = false;
    button.setAttribute("aria-expanded", "true");
    search.value = "";
    showNote();
    renderList();
    search.focus();
  }

  function close(): void {
    if (popover.hidden) return;
    popover.hidden = true;
    button.setAttribute("aria-expanded", "false");
    document.getElementById("fv-canvas")?.focus();
  }

  button.addEventListener("click", () => (popover.hidden ? open() : close()));
  followButton.addEventListener("click", () => host.setFollow(!follow.enabled));
  declarationButton.innerHTML = DECLARATION_ICON;
  declarationButton.addEventListener("click", () => goToDeclaration(selectedView()?.handle));
  search.addEventListener("input", () => renderList());
  search.addEventListener("keydown", (event) => {
    const element = interactive[active];
    switch (event.key) {
      case "ArrowDown":
        setActive(active + 1, true);
        break;
      case "ArrowUp":
        setActive(active - 1, true);
        break;
      case "PageDown":
        setActive(active + 10, true);
        break;
      case "PageUp":
        setActive(active - 10, true);
        break;
      case "Enter":
        element?.click();
        break;
      case "ArrowRight":
      case "ArrowLeft": {
        const path = element?.dataset.id?.startsWith("g:") ? element.dataset.id.slice(2) : undefined;
        if (!path || search.selectionStart !== search.value.length) return;
        toggleGroup(path, event.key === "ArrowRight");
        break;
      }
      case "Escape":
        if (search.value) {
          search.value = "";
          renderList();
        } else close();
        break;
      default:
        return;
    }
    event.preventDefault();
  });
  document.addEventListener("pointerdown", (event) => {
    const target = event.target as Node;
    if (!popover.hidden && !popover.contains(target) && !button.contains(target)) close();
  });
  document.addEventListener("keydown", (event) => {
    // In the list, F12 acts on the row the keyboard is on; elsewhere, on the view on screen.
    if (event.key === "F12") {
      const handle = popover.hidden ? selectedView()?.handle : interactive[active]?.dataset.handle;
      if (!handle) return;
      event.preventDefault();
      goToDeclaration(handle);
    }
    if (event.key === "/" && popover.hidden && !(event.target instanceof HTMLInputElement)) {
      event.preventDefault();
      open();
    }
  });

  showButton();
  return {
    setCatalog(next: ForkViewCatalog, handle?: string): void {
      catalog = next;
      if (handle !== undefined) selected = handle;
      showButton();
      if (!popover.hidden) renderList(true);
    },
    setFollow(next: ForkViewFollow): void {
      const toggled = next.enabled !== follow.enabled;
      follow = next;
      showButton();
      if (!popover.hidden) {
        showNote();
        renderList(!toggled);
      } else if (toggled && next.enabled) open();
    },
    open,
    close,
  };
}
