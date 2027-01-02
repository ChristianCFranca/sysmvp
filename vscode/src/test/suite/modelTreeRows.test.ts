import assert from "node:assert/strict";
import { describe, it } from "node:test";
import type { ModelTreeRow } from "../../generated/model-tree/ModelTreeRow";
import { GLYPHS, iconSvg, type Form } from "../../modelTree/modelTreeIcons";
import { alphabetically, descriptionOf, iconOf, kindInWords, labelOf, unwrapped } from "../../modelTree/modelTreeRows";

function row(kind: string, label: string, more: Partial<ModelTreeRow> = {}): ModelTreeRow {
  return {
    token: label, kind, role: null, label, detail: null, shortName: null, types: [], isNamed: true, isReference: false, isMessage: false,
    view: null, hasMembers: false, isContext: false, source: { uri: "file:///m.sysml", range: [0, 0, 0, 1] }, extent: [0, 0, 0, 1], ...more,
  };
}

describe("model tree rows", () => {
  it("gives a definition and its usages one icon, and a reference a dashed one", () => {
    const icon = (kind: string, more?: Partial<ModelTreeRow>) => {
      const { glyph, form } = iconOf(row(kind, "x", more));
      return `${glyph} ${form}`;
    };
    assert.equal(icon("PartDefinition"), "part definition");
    assert.equal(icon("PartUsage"), "part usage");
    assert.equal(icon("PartUsage", { isReference: true }), "part reference");
    assert.equal(icon("ReferenceUsage", { isReference: true }), "reference reference");
    assert.equal(icon("FlowConnectionUsage"), "flow usage");
    assert.equal(icon("FlowConnectionUsage", { isMessage: true }), "message usage");
    assert.equal(icon("ForkNode"), "fork usage");
    assert.equal(icon("JoinNode"), "join usage");
    assert.equal(icon("EnumerationUsage"), "enumeration usage");
    assert.equal(icon("EnumerationUsage", { role: "variant" }), "enumerationValue usage");
    assert.equal(icon("PartUsage", { role: "variant" }), "part usage");
    assert.equal(icon("PartUsage", { role: "actor" }), "actor usage");
    assert.equal(icon("RequirementUsage", { role: "objective" }), "objective usage");
    assert.equal(icon("DataType"), "kerml definition");
    assert.equal(icon("Feature"), "kerml usage");
  });

  it("draws every icon in every form, on the grid and in one colour", () => {
    for (const glyph of GLYPHS) {
      for (const form of ["definition", "usage", "reference"] satisfies Form[]) {
        const svg = iconSvg(glyph, form, "dark");
        assert.ok(!/NaN|undefined|currentColor/.test(svg), `${glyph} ${form}: ${svg}`);
        const colours = new Set(svg.match(/#[0-9a-f]{6}/g));
        assert.equal(colours.size, 1, `${glyph} ${form}`);
        assert.notEqual(svg, iconSvg(glyph, form, "light"));
      }
    }
  });

  it("says beside a name what the name does not", () => {
    assert.equal(labelOf(row("RequirementUsage", "quick", { shortName: "R-1" })), "R-1  quick");
    assert.equal(labelOf(row("RequirementUsage", "R-1", { shortName: "R-1" })), "R-1");
    assert.equal(descriptionOf(row("PartUsage", "jug", { types: ["Jug", "'Hot Thing'"] })), ": Jug, 'Hot Thing'");
    assert.equal(descriptionOf(row("ActionUsage", "action : Boil", { types: ["Boil"], isNamed: false })), "");
    assert.equal(descriptionOf(row("FlowConnectionUsage", "Water", { detail: "a to b" })), "a to b");
    assert.equal(descriptionOf(row("ReferenceUsage", "s", { types: ["Jug"], role: "subject" })), ": Jug  subject");
    assert.equal(descriptionOf(row("ActionUsage", "heat", { role: "do" })), "do");
    assert.equal(descriptionOf(row("ReferenceUsage", "x", { role: "parameter" })), "");
    assert.equal(kindInWords("SatisfyRequirementUsage"), "satisfy requirement usage");
  });

  it("joins the lines an author broke to fit the file, and keeps paragraphs and lists", () => {
    assert.equal(unwrapped("The jug shall\n  hold water.\n\nIt shall:\n- pour;\n- not\n  drip.\n1. Last"), "The jug shall hold water.\n\nIt shall:\n- pour;\n- not drip.\n1. Last");
    assert.equal(unwrapped("-5 C is\n-cold"), "-5 C is -cold");
    const long = unwrapped("word ".repeat(1000));
    assert.ok(long.length <= 1501 && long.endsWith("word…"), long.slice(-20));
  });

  it("sorts packages first, then by what the reader sees", () => {
    const rows = [
      row("PartUsage", "part10"), row("PartUsage", "Part2"), row("RequirementUsage", "a", { shortName: "Z-1" }),
      row("LibraryPackage", "Zoo"), row("Package", "apples"),
    ];
    assert.deepEqual(alphabetically(rows).map(({ label }) => label), ["apples", "Zoo", "Part2", "part10", "a"]);
    assert.equal(rows[0].label, "part10");
  });
});
