import * as vscode from "vscode";
import type { SourceRef } from "../generated/model-tree/SourceRef";

/** Shows a declaration and leaves the keyboard where it is, as the Explorer does. Returns where it
 * puts the cursor.
 *
 * @param isName whether `source` is a name, which is selected, and not a whole declaration. */
export async function openDeclaration(source: SourceRef, isName: boolean): Promise<vscode.Location> {
  const [startLine, startCharacter, endLine, endCharacter] = source.range;
  const start = new vscode.Position(startLine, startCharacter);
  // `vscode.open` keeps no direction: the cursor goes to the end of what it selects.
  const selection = new vscode.Range(start, isName ? new vscode.Position(endLine, endCharacter) : start);
  const uri = vscode.Uri.parse(source.uri);
  const visible = vscode.window.visibleTextEditors.find((editor) => editor.document.uri.toString() === uri.toString());
  // `openTextDocument` would keep the document, and its file in the model, minutes after its
  // tab is closed.
  await vscode.commands.executeCommand("vscode.open", uri, {
    viewColumn: visible?.viewColumn ?? vscode.window.activeTextEditor?.viewColumn ?? vscode.ViewColumn.One,
    selection,
    preserveFocus: true,
    preview: true,
  } satisfies vscode.TextDocumentShowOptions);
  return new vscode.Location(uri, selection.end);
}
