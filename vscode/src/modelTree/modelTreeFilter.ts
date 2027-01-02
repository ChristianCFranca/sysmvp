// The filter of the model tree: the kinds its reader wants to see, and what supports them.
import * as vscode from "vscode";
import type { ModelTreeContent } from "../generated/model-tree/ModelTreeContent";
import type { ModelTreeKind } from "../generated/model-tree/ModelTreeKind";
import type { Glyph } from "./modelTreeIcons";

/** How the filter names each kind, in the order of the list, with the icon it lends it. */
export const KINDS: readonly { kind: ModelTreeKind; label: string; glyph: Glyph; description?: string }[] = [
  { kind: "packages", label: "Packages", glyph: "package" },
  { kind: "requirements", label: "Requirements", glyph: "requirement", description: "with concerns and satisfy" },
  { kind: "use-cases", label: "Use cases", glyph: "useCase" },
  { kind: "people", label: "Actors and stakeholders", glyph: "actor" },
  { kind: "parts", label: "Parts", glyph: "part" },
  { kind: "items", label: "Items", glyph: "item", description: "with occurrences" },
  { kind: "attributes", label: "Attributes", glyph: "attribute", description: "with enumerations" },
  { kind: "ports", label: "Ports", glyph: "port" },
  { kind: "connections", label: "Connections", glyph: "connection", description: "with interfaces, bindings, allocations and dependencies" },
  { kind: "flows", label: "Flows", glyph: "flow", description: "with messages" },
  { kind: "actions", label: "Actions", glyph: "action" },
  { kind: "states", label: "States", glyph: "state", description: "with transitions" },
  { kind: "calculations", label: "Calculations and constraints", glyph: "calculation" },
  { kind: "cases", label: "Analysis and verification cases", glyph: "verification" },
  { kind: "views", label: "Views", glyph: "view", description: "with viewpoints and renderings" },
  { kind: "metadata", label: "Metadata", glyph: "metadata", description: "with annotations" },
];

/** The filter in a few words, or none when the tree shows every kind. */
export function kindsInWords(kinds: readonly ModelTreeKind[]): string | undefined {
  if (kinds.length === 0) return undefined;
  const labels = KINDS.filter(({ kind }) => kinds.includes(kind)).map(({ label }) => label.toLowerCase());
  return labels.length > 3 ? `${labels.length} kinds` : labels.join(", ").replace(/, ([^,]*)$/, " and $1");
}

/** Why a search may miss an element, or none when the tree shows everything. */
export function hiddenInWords({ everything, kinds }: ModelTreeContent): string | undefined {
  if (kinds.length > 0) return "The filter of the tree hides some kinds.";
  return everything ? undefined : "Imports, comments and successions are hidden.";
}

export type Choice = vscode.QuickPickItem & { choice?: ModelTreeKind | "everything" };

/** Asks what the tree shows, from what it shows now. None when the reader leaves it as it is. */
export async function chooseContent(
  shown: ModelTreeContent,
  iconOf: (glyph: Glyph) => vscode.QuickPickItem["iconPath"],
  pick = vscode.window.createQuickPick<Choice>(),
): Promise<ModelTreeContent | undefined> {
  const kinds: Choice[] = KINDS.map(({ kind, label, glyph, description }) => ({ label, description, iconPath: iconOf(glyph), choice: kind }));
  const everything: Choice = { label: "Imports, comments and successions", description: "with documentation and annotations", choice: "everything" };
  const separator = (label: string): Choice => ({ label, kind: vscode.QuickPickItemKind.Separator });
  pick.title = "Filter the Model";
  pick.placeholder = "Check the kinds to show. With none checked, the tree shows them all.";
  pick.canSelectMany = true;
  pick.items = [separator("also show"), everything, separator("show only"), ...kinds];
  pick.selectedItems = [...kinds, everything].filter(({ choice }) => (choice === "everything" ? shown.everything : shown.kinds.some((kind) => kind === choice)));
  const clear: vscode.QuickInputButton = { iconPath: new vscode.ThemeIcon("clear-all"), tooltip: "Show Every Kind" };
  pick.buttons = [clear];
  return new Promise((resolve) => {
    const end = (content?: ModelTreeContent) => {
      resolve(content);
      pick.hide();
    };
    pick.onDidTriggerButton(() => end({ everything: pick.selectedItems.includes(everything), kinds: [] }));
    pick.onDidAccept(() => {
      const chosen = KINDS.map(({ kind }) => kind).filter((kind) => pick.selectedItems.some(({ choice }) => choice === kind));
      // All of them together are no filter, and then a parameter shows too, which is of none.
      end({ everything: pick.selectedItems.includes(everything), kinds: chosen.length === KINDS.length ? [] : chosen });
    });
    pick.onDidHide(() => {
      resolve(undefined);
      pick.dispose();
    });
    pick.show();
  });
}
