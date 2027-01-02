// The search of the model tree: what the author writes, what the server finds, and the tree going
// to the result the author is on. The tree has no place for a text field, so it is a quick pick.
import * as path from "node:path";
import * as vscode from "vscode";
import type { ModelTreeItem } from "./modelTreeView";
import { descriptionOf, labelOf } from "./modelTreeRows";

/** Quiet time after a key before the server is asked, and before the tree goes to a result. */
export const SEARCH_DELAY_MS = 120;

export type ElementItem = Extract<ModelTreeItem, { kind: "element" }>;

export interface SearchedTree {
  /** The elements that `query` describes, the best first, or none when a newer query took over. */
  search(query: string, isWanted: () => boolean): Promise<{ items: ElementItem[]; total: number } | undefined>;
  /** Whether the tree hides what only supports an element, which the search then does not find. */
  readonly hidesSupport: boolean;
  /** Selects the row of an item and leaves the keyboard where it is. */
  select(item: ElementItem): Promise<void>;
  /** Puts the keyboard in the declaration of an item. */
  goTo(item: ElementItem): Promise<void>;
  iconOf(item: ElementItem): vscode.QuickPickItem["iconPath"];
}

export type Result = vscode.QuickPickItem & { item?: ElementItem };

/** What owns an element, and its file: `: Mass  Kettle::Jug  Kettle.sysml`. */
export function placeInWords(item: ElementItem): string {
  const owners: string[] = [];
  for (let above = item.parent; above; above = above.kind === "project" ? undefined : above.parent) {
    if (above.kind === "element") owners.unshift(above.row.label);
  }
  const file = path.posix.basename(vscode.Uri.parse(item.row.source.uri).path);
  return [descriptionOf(item.row), owners.join("::"), file].filter(Boolean).join("  ");
}

function statusOf(found: number, total: number, hidesSupport: boolean): string {
  const count = (elements: number) => `${elements.toLocaleString("en")} ${elements === 1 ? "element" : "elements"}`;
  if (total === 0) return hidesSupport ? "No element found. Imports, comments and successions are hidden." : "No element found.";
  return found < total ? `The first ${found} of ${count(total)}. Write another word to narrow them.` : count(total);
}

/** Opens the search and ends with it. Tells whether its reader chose a result. */
export async function searchModelTree(tree: SearchedTree, pick = vscode.window.createQuickPick<Result>()): Promise<boolean> {
  const title = "Search the Model";
  pick.title = title;
  pick.placeholder = "Name, ID, kind or owner: mass, R-1, port def, Jug mass";
  // The order of the server says which result is best. The setting is in every version of VS Code
  // and not in its published types: without it the results are only in another order.
  (pick as { sortByLabel?: boolean }).sortByLabel = false;
  /** The query whose results are shown. */
  let answered = "";
  let isAccepted = false;
  let hasMoved = false;
  let isOpen = true;
  let asking: ReturnType<typeof setTimeout> | undefined;
  let going: ReturnType<typeof setTimeout> | undefined;

  const ask = async (query: string) => {
    const isWanted = () => isOpen && pick.value === query;
    try {
      const found = query.trim() ? await tree.search(query, isWanted) : { items: [], total: 0 };
      if (!found || !isWanted()) return;
      const results: Result[] = [];
      for (const item of found.items) {
        if (item.isLibrary && !results.at(-1)?.item?.isLibrary) results.push({ label: "Libraries", kind: vscode.QuickPickItemKind.Separator });
        // `alwaysShow`: the words are also found in the kind and the owners, which the label lacks.
        results.push({ label: labelOf(item.row), description: placeInWords(item), iconPath: tree.iconOf(item), alwaysShow: true, item });
      }
      hasMoved = false;
      if (going) clearTimeout(going);
      pick.items = results;
      pick.title = query.trim() ? `${title}: ${statusOf(found.items.length, found.total, tree.hidesSupport)}` : title;
      answered = query;
      if (isAccepted) accept(found.items[0]);
    } catch (error) {
      if (!isWanted()) return;
      isAccepted = false;
      pick.items = [];
      pick.title = `${title}: ${error instanceof Error ? error.message : String(error)}`;
    }
    pick.busy = false;
  };

  let chosen: ElementItem | undefined;
  const accept = (item: ElementItem | undefined) => {
    isAccepted = false;
    if (!item) return;
    chosen = item;
    pick.hide();
  };

  const closed = new Promise<void>((resolve) => pick.onDidHide(() => resolve()));
  pick.onDidChangeValue((query) => {
    isAccepted = false;
    pick.busy = true;
    if (asking) clearTimeout(asking);
    asking = setTimeout(() => void ask(query), SEARCH_DELAY_MS);
  });
  pick.onDidChangeActive(([active]) => {
    const item = active?.item;
    if (!item) return;
    // The first result is active at once. The tree goes to it once the reader has looked around.
    hasMoved ||= item !== pick.items.find((result) => result.item)?.item;
    if (!hasMoved) return;
    if (going) clearTimeout(going);
    going = setTimeout(() => void tree.select(item), SEARCH_DELAY_MS);
  });
  pick.onDidAccept(() => {
    // Enter right after a key means the results on their way, not those of the word before.
    if (pick.value === answered) accept(pick.selectedItems[0]?.item);
    else isAccepted = true;
  });
  pick.show();
  await closed;
  isOpen = false;
  if (asking) clearTimeout(asking);
  if (going) clearTimeout(going);
  pick.dispose();
  if (chosen) await tree.goTo(chosen);
  return chosen !== undefined;
}
