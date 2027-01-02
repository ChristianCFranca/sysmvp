import * as assert from "assert";
import * as vscode from "vscode";
import type { ModelTreeProject } from "../../generated/model-tree/ModelTreeProject";
import type { ModelTreeRow } from "../../generated/model-tree/ModelTreeRow";
import { SEARCH_DELAY_MS, searchModelTree, type ElementItem, type Result, type SearchedTree } from "../../modelTree/modelTreeSearch";

const PROJECT: ModelTreeProject = { projectUri: "file:///w/kettle", modelDigest: "1", rows: [], hasLibraries: true, files: [] };

function item(label: string, owner?: ElementItem, more: Partial<ModelTreeRow> = {}, isLibrary = false): ElementItem {
  const row: ModelTreeRow = {
    token: label, kind: "PartUsage", role: null, label, detail: null, shortName: null, types: [], isNamed: true, isReference: false,
    isMessage: false, view: null, hasMembers: false, isContext: false, source: { uri: "file:///w/kettle/m.sysml", range: [3, 0, 3, 1] }, extent: [3, 0, 3, 1], ...more,
  };
  return { kind: "element", project: PROJECT, parent: owner, row, isRoot: !owner, isLibrary };
}

/** An open search over a tree that answers with `found`, and the hands of its reader. */
function openSearch(found: (query: string) => ElementItem[] | Promise<ElementItem[]>, { total, hidden }: { total?: number; hidden?: string } = {}) {
  const value = new vscode.EventEmitter<string>();
  const active = new vscode.EventEmitter<readonly Result[]>();
  const accepted = new vscode.EventEmitter<void>();
  const closed = new vscode.EventEmitter<void>();
  let results: readonly Result[] = [];
  const pick = {
    value: "", title: "", placeholder: "", busy: false, selectedItems: [] as Result[],
    get items() { return results; },
    set items(next: readonly Result[]) {
      results = next;
      const first = next.find((result) => result.item);
      pick.selectedItems = first ? [first] : [];
      active.fire(pick.selectedItems);
    },
    onDidChangeValue: value.event, onDidChangeActive: active.event, onDidAccept: accepted.event, onDidHide: closed.event,
    show: () => undefined,
    hide: () => closed.fire(),
    dispose: () => undefined,
  };
  const asked: string[] = [];
  const selected: string[] = [];
  const gone: string[] = [];
  const tree: SearchedTree = {
    hidden,
    search: async (query, isWanted) => {
      asked.push(query);
      const items = await found(query);
      return isWanted() ? { items, total: total ?? items.length } : undefined;
    },
    select: async ({ row }) => void selected.push(row.label),
    goTo: async ({ row }) => void gone.push(row.label),
    iconOf: () => undefined,
  };
  const ended = searchModelTree(tree, pick as unknown as vscode.QuickPick<Result>);
  const wait = () => new Promise((resolve) => setTimeout(resolve, SEARCH_DELAY_MS * 2));
  const write = (text: string) => { pick.value = text; value.fire(text); };
  return {
    pick, asked, selected, gone, ended, wait, write,
    type: async (text: string) => { write(text); await wait(); },
    moveTo: (index: number) => { pick.selectedItems = [results[index]]; active.fire(pick.selectedItems); },
    enter: () => accepted.fire(),
    shown: () => results.map(({ label, description, kind }) => (kind === vscode.QuickPickItemKind.Separator ? `--${label}` : [label, description].filter(Boolean).join(" | "))),
  };
}

describe("Model tree search", () => {
  const kettle = item("Kettle", undefined, { kind: "Package" });
  const jug = item("jug", kettle, { types: ["Jug"], shortName: "P-1" });
  const lid = item("lid", jug);

  it("shows each result with its owners and its file, libraries last", async () => {
    const search = openSearch(() => [lid, jug, kettle, item("Length", item("ISQ", undefined, {}, true), {}, true)]);
    await search.type("x");
    assert.deepStrictEqual(search.shown(), [
      "lid | Kettle::jug  m.sysml", "P-1  jug | : Jug  Kettle  m.sysml", "Kettle | m.sysml", "--Libraries", "Length | ISQ  m.sysml",
    ]);
    assert.ok(search.pick.items.every(({ alwaysShow, kind }) => alwaysShow || kind === vscode.QuickPickItemKind.Separator));
    assert.strictEqual(search.pick.title, "Search the Model: 4 elements");
    assert.strictEqual(search.pick.busy, false);
    await search.type(" ");
    assert.deepStrictEqual([search.shown(), search.pick.title, search.asked], [[], "Search the Model", ["x"]]);
    search.pick.hide();
    await search.ended;
    assert.deepStrictEqual(search.gone, []);
  });

  it("says how many it left out, that nothing matches and what went wrong", async () => {
    for (const [found, options, title] of [
      [() => [jug], { total: 1234 }, "The first 1 of 1,234 elements. Write another word to narrow them."],
      [() => [jug], {}, "1 element"],
      [() => [], { hidden: "Comments are hidden." }, "No element found. Comments are hidden."],
      [() => [], {}, "No element found."],
      [() => Promise.reject(new Error("Analysis failed")), {}, "Analysis failed"],
    ] as [() => ElementItem[] | Promise<ElementItem[]>, object, string][]) {
      const search = openSearch(found, options);
      await search.type("jug");
      assert.strictEqual(search.pick.title, `Search the Model: ${title}`);
      assert.strictEqual(search.pick.busy, false);
      search.pick.hide();
      await search.ended;
    }
  });

  it("asks once the reader pauses, and keeps the answer to the last word", async () => {
    let answer!: (items: ElementItem[]) => void;
    const search = openSearch((query) => (query === "ju" ? new Promise((resolve) => (answer = resolve)) : [jug]));
    search.write("j");
    await search.type("ju");
    await search.type("jug");
    assert.deepStrictEqual(search.asked, ["ju", "jug"]);
    answer([lid]);
    await search.wait();
    assert.deepStrictEqual(search.shown(), ["P-1  jug | : Jug  Kettle  m.sysml"]);
    search.pick.hide();
    await search.ended;
  });

  it("moves the tree with the reader, not with each key", async () => {
    const search = openSearch(() => [lid, jug, kettle]);
    await search.type("x");
    assert.deepStrictEqual(search.selected, []);
    search.moveTo(1);
    search.moveTo(2);
    await search.wait();
    assert.deepStrictEqual(search.selected, ["Kettle"]);
    search.moveTo(0);
    await search.wait();
    assert.deepStrictEqual(search.selected, ["Kettle", "lid"]);
    await search.type("xy");
    assert.strictEqual(search.selected.length, 2);
    search.moveTo(1);
    search.enter();
    await search.ended;
    await search.wait();
    assert.deepStrictEqual([search.selected.length, search.gone], [2, ["jug"]]);
  });

  it("goes to the first result of the word that Enter ends, not of the one before", async () => {
    const search = openSearch((query) => (query === "j" ? [lid] : query === "jug" ? [jug] : []));
    await search.type("j");
    search.write("nothing");
    search.enter();
    await search.wait();
    assert.deepStrictEqual(search.gone, []);
    search.write("jug");
    search.enter();
    await search.ended;
    assert.deepStrictEqual(search.gone, ["jug"]);
  });
});
