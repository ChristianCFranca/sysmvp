import assert from "node:assert/strict";
import { describe, it } from "node:test";
import type { TableColumnOption } from "../../generated/table-columns/TableColumnOption";
import type { TableColumnsDocument } from "../../generated/table-columns/TableColumnsDocument";
import {
  addOption,
  choice,
  describeChanges,
  diffLines,
  isChanged,
  moveColumn,
  openDraft,
  optionGroups,
  optionShowing,
  putBack,
  rebase,
  removeColumn,
  type ColumnsDraft,
} from "../../forkView/columnsModel";

const SOURCE = { uri: "file:///shop.sysml", range: [0, 0, 0, 1] as [number, number, number, number] };

const option = (id: string, kind: TableColumnOption["kind"], feature = id, of: string | null = null): TableColumnOption => ({ id, kind, feature, of, cells: ["x", null] });
const OPTIONS = [
  option("subj", "case-subject"),
  option("actors", "case-actors"),
  option("obj", "case-objective"),
  option("mass", "attribute", "mass", "Till"),
];

/** Columns as the model has them: a title, and the option it is; without one, written by hand. */
function document(declared: Array<[title: string, option?: string]>, options = OPTIONS): TableColumnsDocument {
  return {
    home: { rendering: "columns", source: SOURCE, library: null, sharedBy: ["review"], scopes: ["view", "rendering"] },
    declared: declared.map(([title, option]) => ({ title, source: SOURCE, option: option ?? null, notFound: [], named: true, referenced: false })),
    options,
  };
}

const titles = (draft: ColumnsDraft) => draft.columns.map((column) => column.title);
const rename = (draft: ColumnsDraft, key: string, title: string) => {
  draft.columns.find((column) => column.key === key)!.title = title;
};
const MODEL = () => document([["Subject", "subj"], ["Who", "actors"], ["Mine"]]);

describe("the columns a person chooses", () => {
  it("names the column that would take the place of Doc only when it shows all of it", () => {
    const draft = openDraft(MODEL());
    assert.equal(optionShowing(draft, ["x", null])?.id, "obj");
    assert.equal(optionShowing(draft, ["x", "of its own"]), undefined);
    assert.equal(optionShowing(draft, [null, null]), undefined);
    addOption(draft, "obj");
    assert.equal(optionShowing(draft, ["x", null]), undefined);
  });

  it("says what changed, and that nothing did when a change is taken back", () => {
    const draft = openDraft(MODEL());
    assert.equal(isChanged(draft), false);
    removeColumn(draft, "view:Who");
    assert.equal(describeChanges(draft), "1 removed");
    addOption(draft, "obj");
    rename(draft, "view:Subject", "About");
    assert.equal(describeChanges(draft), "1 added, 1 removed, 1 renamed");
    moveColumn(draft, "view:Mine", 0);
    assert.equal(describeChanges(draft), "1 added, 1 removed, 1 renamed, order changed");
    assert.deepEqual(choice(draft), [
      { title: "Mine", source: { from: "declared", index: 2 } },
      { title: "About", source: { from: "declared", index: 0 } },
      { title: "Objective text", source: { from: "option", id: "obj" } },
    ]);
  });

  it("gives back the place and the title of a column that is chosen again", () => {
    const draft = openDraft(MODEL());
    removeColumn(draft, "view:Who");
    addOption(draft, "actors");
    assert.deepEqual(titles(draft), ["Subject", "Who", "Mine"]);
    removeColumn(draft, "view:Mine");
    putBack(draft, "view:Mine");
    assert.equal(isChanged(draft), false);
    // Every column can go, and come back.
    for (const key of ["view:Subject", "view:Who", "view:Mine"]) removeColumn(draft, key);
    assert.equal(describeChanges(draft), "3 removed");
  });

  it("numbers a title that is taken", () => {
    const draft = openDraft(document([["Objective text"], ["Objective text 2"]]));
    addOption(draft, "obj");
    assert.equal(titles(draft).at(-1), "Objective text 3");
  });

  it("finds options by title, description and group", () => {
    const found = (query: string) => optionGroups(MODEL(), query).map(({ title, options }) => [title, options.map(({ id }) => id)]);
    assert.deepEqual(found(""), [["Cases", ["subj", "actors", "obj"]], ["Attributes of Till", ["mass"]]]);
    assert.deepEqual(found("till"), [["Attributes of Till", ["mass"]]]);
    assert.deepEqual(found("takes PART"), [["Cases", ["actors"]]]);
    assert.deepEqual(found("nothing"), []);
  });
});

describe("the columns when the text changes under the window", () => {
  it("follows the text while nothing was changed in the window", () => {
    const { draft, joined } = rebase(openDraft(MODEL()), document([["Other", "obj"]]));
    assert.deepEqual([titles(draft), joined, isChanged(draft)], [["Other"], [], false]);
  });

  it("keeps the changes and lets in what was written in the editor", () => {
    const open = openDraft(MODEL());
    addOption(open, "obj");
    rename(open, "view:Who", "People");
    const { draft, joined } = rebase(open, document([["Subject", "subj"], ["New"], ["Who", "actors"], ["Mine"]]));
    assert.deepEqual(titles(draft), ["Subject", "New", "People", "Mine", "Objective text"]);
    assert.deepEqual(joined, ["New"]);
    assert.equal(describeChanges(draft), "1 added, 1 renamed");
  });

  it("takes a column chosen here and written there for one", () => {
    const open = openDraft(MODEL());
    addOption(open, "obj");
    const { draft } = rebase(open, document([["Subject", "subj"], ["Who", "actors"], ["Mine"], ["Goal", "obj"]]));
    assert.deepEqual(titles(draft), ["Subject", "Who", "Mine", "Goal"]);
    assert.equal(isChanged(draft), false);
  });

  it("drops what the model no longer has", () => {
    const open = openDraft(MODEL());
    addOption(open, "mass");
    addOption(open, "obj");
    const { draft } = rebase(open, document([["Subject", "subj"], ["Mine"]], OPTIONS.slice(0, 3)));
    assert.deepEqual(titles(draft), ["Subject", "Mine", "Objective text"]);
    assert.equal(describeChanges(draft), "1 added");
  });
});

describe("the lines a change writes", () => {
  it("marks the lines that go and come, and keeps the others", () => {
    const lines = diffLines("a {\n  b\n  c\n}", "a {\n  c\n  d\n}");
    assert.deepEqual(lines.map(({ kind, text, line }) => [kind, text.trim(), line]), [
      ["same", "a {", 0],
      ["removed", "b", undefined],
      ["same", "c", 1],
      ["added", "d", 2],
      ["same", "}", 3],
    ]);
  });
});
