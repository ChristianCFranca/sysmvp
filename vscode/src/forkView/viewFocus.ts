// Which drawn nodes stand for an element that the panel points out. Free of the `vscode` module
// and of the page, so the webview and the tests share it.
import type { DiagramProduct } from "../generated/diagram-product/DiagramProduct";

/** The type of what a drag from the Model tree carries: VS Code names it after the tree's id. */
export const TREE_DRAG_TYPE = "application/vnd.code.tree.sysmvpmodeltree";

/** The nodes to point out for `keys`, each once. A node that is not drawn on its own, as a line of
 * a compartment is not, is in the nearest owner that is. */
export function focusNodes(nodes: DiagramProduct["projection"]["nodes"], keys: readonly string[], isDrawn: (node: number) => boolean): number[] {
  const wanted = new Set(keys);
  const found = new Set<number>();
  nodes.forEach(({ presentationKey }, index) => {
    if (!wanted.has(presentationKey)) return;
    let node: number | null = index;
    while (node !== null && !isDrawn(node)) node = nodes[node].owner;
    if (node !== null) found.add(node);
  });
  return [...found];
}
