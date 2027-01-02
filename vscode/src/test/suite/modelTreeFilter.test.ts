import * as assert from "assert";
import * as vscode from "vscode";
import type { ModelTreeContent } from "../../generated/model-tree/ModelTreeContent";
import { chooseContent, hiddenInWords, KINDS, kindsInWords, type Choice } from "../../modelTree/modelTreeFilter";

/** The open filter and the hands of its reader. */
function openFilter(shown: ModelTreeContent) {
  const accepted = new vscode.EventEmitter<void>();
  const hidden = new vscode.EventEmitter<void>();
  const pressed = new vscode.EventEmitter<void>();
  const pick = {
    items: [] as Choice[], selectedItems: [] as readonly Choice[], buttons: [], canSelectMany: false,
    onDidAccept: accepted.event, onDidHide: hidden.event, onDidTriggerButton: pressed.event,
    show: () => undefined, hide: () => hidden.fire(), dispose: () => undefined,
  };
  const answer = chooseContent(shown, () => undefined, pick as unknown as vscode.QuickPick<Choice>);
  return {
    answer,
    checked: () => pick.selectedItems.map(({ choice }) => choice),
    check: (...choices: string[]) => { pick.selectedItems = pick.items.filter(({ choice }) => choice && choices.includes(choice)); },
    accept: () => accepted.fire(), escape: () => hidden.fire(), clear: () => pressed.fire(),
  };
}

describe("Model tree filter", () => {
  const all = KINDS.map(({ kind }) => kind);

  it("starts from what the tree shows and answers with what the reader checks", async () => {
    const filter = openFilter({ everything: true, kinds: ["parts"] });
    assert.deepStrictEqual(filter.checked().sort(), ["everything", "parts"]);
    filter.check("use-cases", "requirements");
    filter.accept();
    assert.deepStrictEqual(await filter.answer, { everything: false, kinds: ["requirements", "use-cases"] });
  });

  it("is no filter with none or all of the kinds, or once it is cleared", async () => {
    for (const [choices, everything] of [[[], false], [["everything"], true], [all, false], [[...all, "everything"], true]] as [string[], boolean][]) {
      const filter = openFilter({ everything: false, kinds: ["parts"] });
      filter.check(...choices);
      filter.accept();
      assert.deepStrictEqual(await filter.answer, { everything, kinds: [] });
    }
    const filter = openFilter({ everything: true, kinds: ["parts"] });
    filter.clear();
    assert.deepStrictEqual(await filter.answer, { everything: true, kinds: [] });
  });

  it("changes nothing when the reader leaves", async () => {
    const filter = openFilter({ everything: false, kinds: [] });
    filter.check("parts");
    filter.escape();
    assert.strictEqual(await filter.answer, undefined);
  });

  it("names the kinds in the order of the list", () => {
    assert.strictEqual(kindsInWords([]), undefined);
    assert.strictEqual(kindsInWords(["requirements"]), "requirements");
    assert.strictEqual(kindsInWords(["views", "parts", "use-cases"]), "use cases, parts and views");
    assert.strictEqual(kindsInWords(["views", "parts", "ports", "items"]), "4 kinds");
  });

  it("says what a search leaves out", () => {
    assert.strictEqual(hiddenInWords({ everything: true, kinds: [] }), undefined);
    assert.ok(hiddenInWords({ everything: false, kinds: [] })?.includes("comments"));
    assert.ok(hiddenInWords({ everything: true, kinds: ["parts"] })?.includes("filter"));
  });
});
