// The errors and warnings of the model tree: a row has the number of those inside its declaration,
// in the colour that VS Code gives them in the Explorer.
//
// VS Code asks for the mark of a row by a URI, and not by the row. The URI says which part of which
// files the row stands for, so that a mark is right for as long as its row is shown.
import * as vscode from "vscode";
import type { ModelTreeProject } from "../generated/model-tree/ModelTreeProject";
import type { ModelTreeRow } from "../generated/model-tree/ModelTreeRow";

const SCHEME = "sysmvp-model-tree";
type Extent = ModelTreeRow["extent"];
type Place = { file: string; extent?: Extent };
const LAST_LINE = 0x7fffffff;

const uriOf = (places: Place[]) => vscode.Uri.from({ scheme: SCHEME, path: "/row", query: JSON.stringify(places) });

/** The files of a project, whole. */
export function placeOfProject({ rows }: ModelTreeProject): vscode.Uri {
  return uriOf([...new Set(rows.map(({ source }) => source.uri))].map((file) => ({ file })));
}

/** The declaration of a row. What a file says outside its declarations, such as an `import` at its
 * top, counts for the row at the top it is next to: no other row stands for it. */
export function placeOfRow(row: ModelTreeRow, project: ModelTreeProject, isRoot: boolean): vscode.Uri {
  const file = row.source.uri;
  if (!isRoot) return uriOf([{ file, extent: row.extent }]);
  const siblings = project.rows.filter(({ source }) => source.uri === file);
  const index = siblings.findIndex(({ token }) => token === row.token);
  const next = siblings[index + 1]?.extent;
  const [line, character] = index > 0 ? row.extent : [0, 0];
  const [endLine, endCharacter] = next ?? [LAST_LINE, 0];
  return uriOf([{ file, extent: [line, character, endLine, endCharacter] }]);
}

function isInside({ line, character }: vscode.Position, [startLine, startCharacter, endLine, endCharacter]: Extent): boolean {
  return (line > startLine || (line === startLine && character >= startCharacter)) && (line < endLine || (line === endLine && character < endCharacter));
}

export class ModelTreeProblems implements vscode.FileDecorationProvider, vscode.Disposable {
  private readonly changed = new vscode.EventEmitter<undefined>();
  readonly onDidChangeFileDecorations = this.changed.event;
  private readonly disposables: vscode.Disposable[] = [this.changed];

  /** @param problemsIn what SysMVP reports about a file: another extension may check it too. */
  constructor(private readonly problemsIn: (file: vscode.Uri) => readonly vscode.Diagnostic[]) {
    this.disposables.push(
      vscode.languages.onDidChangeDiagnostics(() => this.changed.fire(undefined)),
      vscode.workspace.onDidChangeConfiguration((change) => {
        if (change.affectsConfiguration("problems.decorations.enabled")) this.changed.fire(undefined);
      }),
    );
  }

  dispose(): void {
    this.disposables.splice(0).forEach((disposable) => disposable.dispose());
  }

  provideFileDecoration(uri: vscode.Uri): vscode.FileDecoration | undefined {
    if (uri.scheme !== SCHEME || !vscode.workspace.getConfiguration("problems").get("decorations.enabled", true)) return undefined;
    let errors = 0;
    let warnings = 0;
    for (const { file, extent } of JSON.parse(uri.query) as Place[]) {
      for (const { severity, range } of this.problemsIn(vscode.Uri.parse(file))) {
        if (extent && !isInside(range.start, extent)) continue;
        if (severity === vscode.DiagnosticSeverity.Error) errors += 1;
        else if (severity === vscode.DiagnosticSeverity.Warning) warnings += 1;
      }
    }
    if (errors + warnings === 0) return undefined;
    const count = (number: number, word: string) => (number > 0 ? `${number} ${word}${number === 1 ? "" : "s"}` : "");
    return {
      badge: errors + warnings > 9 ? "9+" : String(errors + warnings),
      color: new vscode.ThemeColor(errors > 0 ? "list.errorForeground" : "list.warningForeground"),
      tooltip: [count(errors, "error"), count(warnings, "warning")].filter(Boolean).join(", "),
    };
  }
}
