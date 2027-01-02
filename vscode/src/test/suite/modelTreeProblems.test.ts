import * as assert from "assert";
import * as vscode from "vscode";
import type { ModelTreeProject } from "../../generated/model-tree/ModelTreeProject";
import type { ModelTreeRow } from "../../generated/model-tree/ModelTreeRow";
import { ModelTreeProblems, placeOfProject, placeOfRow } from "../../modelTree/modelTreeProblems";

const A = "file:///w/kettle/a.sysml";
const B = "file:///w/kettle/b.sysml";
const C = "file:///w/kettle/c.sysml";

function row(token: string, uri: string, extent: ModelTreeRow["extent"]): ModelTreeRow {
  return {
    token, kind: "Package", role: null, label: token, detail: null, shortName: null, types: [], isNamed: true, isReference: false,
    isMessage: false, view: null, hasMembers: true, isContext: false, source: { uri, range: extent }, extent,
  };
}

const { Error: E, Warning: W, Information: I } = vscode.DiagnosticSeverity;

describe("Model tree problems", () => {
  // a.sysml: an import, a package P with a part, a comment, a package Q. b.sysml: a package R. c.sysml: nothing that reads.
  const P = row("P", A, [1, 0, 5, 1]);
  const Q = row("Q", A, [8, 0, 9, 1]);
  const R = row("R", B, [0, 0, 9, 1]);
  const project: ModelTreeProject = { projectUri: "file:///w/kettle", modelDigest: "1", rows: [P, Q, R], hasLibraries: false,
    files: [{ uri: A, starts: [[1, 0], [8, 0]] }, { uri: B, starts: [[0, 0]] }, { uri: C, starts: [] }] };
  const jug = row("jug", A, [2, 2, 3, 8]);

  function marks(reported: Record<string, [vscode.DiagnosticSeverity, number, number][]>, shown = project) {
    const problems = new ModelTreeProblems((file) =>
      (reported[file.toString()] ?? []).map(([severity, line, character]) => new vscode.Diagnostic(new vscode.Range(line, character, line, character + 1), "x", severity)));
    const mark = (uri: vscode.Uri) => {
      const decoration = problems.provideFileDecoration(uri);
      return decoration && `${decoration.badge} ${decoration.tooltip} ${(decoration.color as { id: string }).id}`;
    };
    const all = { P: mark(placeOfRow(P, shown, true)), jug: mark(placeOfRow(jug, shown, false)), Q: mark(placeOfRow(Q, shown, true)), R: mark(placeOfRow(R, shown, true)), project: mark(placeOfProject(shown)) };
    problems.dispose();
    return all;
  }

  it("counts what is inside a declaration for it and for all it is in", () => {
    assert.deepStrictEqual(marks({ [A]: [[E, 2, 4], [W, 3, 7]], [B]: [[W, 4, 0], [I, 5, 0]] }), {
      P: "2 1 error, 1 warning list.errorForeground",
      jug: "2 1 error, 1 warning list.errorForeground",
      Q: undefined,
      R: "1 1 warning list.warningForeground",
      project: "3 1 error, 2 warnings list.errorForeground",
    });
  });

  it("leaves out what is beside a declaration, on its first and last lines too", () => {
    const { P: p, jug: j } = marks({ [A]: [[E, 2, 1], [E, 3, 8]] });
    assert.deepStrictEqual([p, j], ["2 2 errors list.errorForeground", undefined]);
  });

  it("counts what a file says outside its declarations for a row at the top", () => {
    assert.deepStrictEqual(marks({ [A]: [[E, 0, 8], [W, 6, 0], [W, 30, 0]] }), {
      P: "2 1 error, 1 warning list.errorForeground", jug: undefined, Q: "1 1 warning list.warningForeground", R: undefined,
      project: "3 1 error, 2 warnings list.errorForeground",
    });
  });

  it("leaves the problems of what a filter hides to the project", () => {
    for (const [rows, problem] of [[[P], [E, 8, 4]], [[Q], [E, 2, 4]], [[R], [E, 8, 4]]] as [ModelTreeRow[], [vscode.DiagnosticSeverity, number, number]][]) {
      const label = rows[0].label as "P" | "Q" | "R";
      const all = marks({ [A]: [problem] }, { ...project, rows });
      assert.deepStrictEqual([all[label], all.project], [undefined, "1 1 error list.errorForeground"], label);
    }
  });

  it("counts a file that declares nothing for its project", () => {
    assert.strictEqual(marks({ [C]: [[E, 0, 0]] }).project, "1 1 error list.errorForeground");
  });

  it("has room for two characters", () => {
    assert.strictEqual(marks({ [B]: Array.from({ length: 12 }, (_, line) => [W, line, 0]) }).R, "9+ 12 warnings list.warningForeground");
  });

  it("marks nothing of another scheme", () => {
    const problems = new ModelTreeProblems(() => [new vscode.Diagnostic(new vscode.Range(0, 0, 0, 1), "x")]);
    assert.strictEqual(problems.provideFileDecoration(vscode.Uri.parse(A)), undefined);
    problems.dispose();
  });
});
