import * as path from "path";
import * as vscode from "vscode";
import { log, logError } from "../../logger";
import type { LspClientHandles } from "../lspClient";
import { isSysmlDoc, getConfigStringArray } from "../configBridge";
import { summarizeActiveFileSysmlDiagnostics, summarizeWorkspaceSysmlDiagnostics } from "../../diagnostics/workspaceDiagnostics";
import { hasWorkspaceFolder } from "../../providers/lspModelProvider";

export function registerExplorerCommands(context: vscode.ExtensionContext, _handles: LspClientHandles): void {
  context.subscriptions.push(
    vscode.commands.registerCommand("sysml.formatDocument", async () => { if (isSysmlDoc(vscode.window.activeTextEditor?.document)) await vscode.commands.executeCommand("editor.action.formatDocument"); }),
    vscode.commands.registerCommand("sysml.validateModel", async () => {
      const doc = vscode.window.activeTextEditor?.document;
      if (hasWorkspaceFolder()) {
        const configured = getConfigStringArray("libraryPaths") ?? [];
        const root = vscode.workspace.workspaceFolders?.[0]?.uri.fsPath ?? "";
        const summary = summarizeWorkspaceSysmlDiagnostics({ libraryRootPaths: configured.map(p => path.isAbsolute(p) ? p : path.resolve(root, p)) });
        vscode.window.showInformationMessage(`Validation (workspace): ${summary.errors} error(s), ${summary.warnings} warning(s) across ${summary.totalFiles} file(s).`);
      } else if (doc && isSysmlDoc(doc)) {
        const summary = summarizeActiveFileSysmlDiagnostics(doc);
        vscode.window.showInformationMessage(`Validation: ${summary.errors} error(s), ${summary.warnings} warning(s).`);
      }
      await vscode.commands.executeCommand("workbench.actions.view.problems");
    }),
    vscode.commands.registerCommand("sysml.showTypeHierarchy", () => vscode.commands.executeCommand("editor.showTypeHierarchy")),
    vscode.commands.registerCommand("spec42.showInheritedAttributeInfo", () => {}),
    vscode.commands.registerCommand("spec42.showReferencesCount", async (uri: vscode.Uri, position: vscode.Position) => {
      const targetUri = uri ?? vscode.window.activeTextEditor?.document.uri; const targetPosition = position ?? vscode.window.activeTextEditor?.selection.active;
      if (!targetUri || !targetPosition) return;
      try { const refs = await vscode.commands.executeCommand<vscode.Location[]>("vscode.executeReferenceProvider", targetUri, targetPosition) ?? []; if (refs.length) await vscode.commands.executeCommand("editor.action.showReferences", targetUri, targetPosition, refs); else vscode.window.showInformationMessage("No references found."); }
      catch (error) { logError("showReferencesCount command failed", error); }
    })
  );
  log("Editor commands registered");
}
