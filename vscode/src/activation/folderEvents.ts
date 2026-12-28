import * as path from "path";
import * as vscode from "vscode";
import {
  DidChangeWatchedFilesNotification,
  DidDeleteFilesNotification,
  FileChangeType,
  type LanguageClient,
} from "vscode-languageclient/node";

/** Files the server follows on disk: models, and the files that delimit or configure a project. */
export const MODEL_FILES_GLOB = "**/*.{sysml,kerml}";
export const PROJECT_FILES_GLOB = "**/{.project.json,sysmvp.toml,spec42.toml,sysand-lock.toml,env.toml}";

/**
 * Tells the server about the contents of folders that move or disappear outside VS Code.
 *
 * VS Code may report such a folder as one event for the folder alone, which the file globs
 * above do not match. The server knows which files it had there; the new ones are listed here.
 */
export function watchFolders(client: LanguageClient): vscode.Disposable {
  const watcher = vscode.workspace.createFileSystemWatcher("**/*", false, true, false);
  return vscode.Disposable.from(
    watcher,
    watcher.onDidDelete((uri) => {
      if (client.isRunning() && !isFollowedFile(uri)) {
        void client.sendNotification(DidDeleteFilesNotification.type, {
          files: [{ uri: client.code2ProtocolConverter.asUri(uri) }],
        });
      }
    }),
    watcher.onDidCreate(async (uri) => {
      if (!client.isRunning() || isFollowedFile(uri) || !(await isFolder(uri))) {
        return;
      }
      const found = await Promise.all(
        [MODEL_FILES_GLOB, PROJECT_FILES_GLOB].map((glob) =>
          vscode.workspace.findFiles(new vscode.RelativePattern(uri, glob))
        )
      );
      const changes = found.flat().map((file) => ({
        uri: client.code2ProtocolConverter.asUri(file),
        type: FileChangeType.Created,
      }));
      if (changes.length > 0 && client.isRunning()) {
        void client.sendNotification(DidChangeWatchedFilesNotification.type, { changes });
      }
    })
  );
}

function isFollowedFile(uri: vscode.Uri): boolean {
  return /\.(sysml|kerml)$/i.test(path.posix.basename(uri.path));
}

async function isFolder(uri: vscode.Uri): Promise<boolean> {
  try {
    return (await vscode.workspace.fs.stat(uri)).type === vscode.FileType.Directory;
  } catch {
    return false; // Already gone again.
  }
}
