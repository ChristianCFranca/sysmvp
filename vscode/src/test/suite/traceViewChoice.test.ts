import * as assert from "node:assert/strict";
import { describe, it } from "node:test";
import type { TraceReachDocument } from "../../generated/traceability-map/TraceReachDocument";
import { DEFAULT_CHOICE, depthChoice, depthOf, elementCount, fittingHow, isReadable, sideCount, startingChoice, withLevels } from "../../traceView/traceViewChoice";

const element = (at: Partial<TraceReachDocument>): TraceReachDocument => ({ why: null, how: null, related: false, named: true, ...at });
const many = (count: number, at: Partial<TraceReachDocument>) => Array.from({ length: count }, () => element(at));

describe("the choice of a traceability view", () => {
  it("starts with all of Why, two levels of How and nothing Related", () => {
    const reach = [element({ why: 1 }), element({ why: 4 }), element({ how: 1 }), element({ how: 2 }), element({ how: 3 }), element({ related: true })];
    assert.equal(elementCount(reach, DEFAULT_CHOICE), 5);
    assert.deepEqual(depthChoice(reach, DEFAULT_CHOICE, "why"), { show: "everything" });
    assert.deepEqual(depthChoice(reach, DEFAULT_CHOICE, "how"), { show: "levels", count: 2 });
    assert.equal(elementCount(reach, { ...DEFAULT_CHOICE, related: true }), 6);
  });

  it("counts an element on two sides once, and one without a name never", () => {
    const reach = [element({ why: 1, how: 1 }), element({ how: 1, related: true }), element({ how: 2, named: false })];
    const choice = { ...DEFAULT_CHOICE, related: true };
    assert.equal(elementCount(reach, choice), 3);
    assert.equal(sideCount(reach, choice, "how"), 2);
    // An unticked side says what it would add.
    assert.equal(sideCount(reach, { ...choice, related: false }, "related"), 1);
    // A level with nothing to show is not offered.
    assert.equal(depthOf(reach, "how"), 1);
  });

  it("asks for nothing of a side that is empty or off", () => {
    const reach = [element({ how: 1 })];
    assert.deepEqual(depthChoice(reach, DEFAULT_CHOICE, "why"), { show: "nothing" });
    // Fewer levels than the choice names: what is there.
    assert.deepEqual(depthChoice(reach, DEFAULT_CHOICE, "how"), { show: "levels", count: 1 });
    const off = { ...DEFAULT_CHOICE, how: { ...DEFAULT_CHOICE.how, shown: false } };
    assert.deepEqual(depthChoice(reach, off, "how"), { show: "nothing" });
    assert.equal(elementCount(reach, off), 1);
  });

  it("starts with Related only where there is nothing else to show", () => {
    assert.equal(startingChoice([element({ related: true })]).related, true);
    assert.equal(startingChoice([element({ related: true }), element({ how: 1 })]).related, false);
    assert.equal(startingChoice([element({ related: true, named: false })]).related, false);
  });

  it("judges by the shape of the view whether it is readable", () => {
    // As many elements: in rows, side by side, and one below the other.
    const everything = { ...DEFAULT_CHOICE, how: { ...DEFAULT_CHOICE.how, everything: true } };
    const rows = [1, 2, 3].flatMap((how) => many(8, { how }));
    assert.equal(isReadable(rows, everything), true);
    assert.equal(isReadable(many(24, { how: 1 }), everything), false);
    assert.equal(isReadable(Array.from({ length: 24 }, (_, at) => element({ how: at + 1 })), everything), false);
    // Boxes with every compartment take more room.
    const deep = Array.from({ length: 7 }, (_, at) => element({ how: at + 1 }));
    assert.equal(isReadable(deep, everything), true);
    assert.equal(isReadable(deep, { ...everything, brief: false }), false);
    // Related elements are a column beside the element.
    const related = many(12, { related: true });
    assert.equal(isReadable(related, DEFAULT_CHOICE), true);
    assert.equal(isReadable(related, { ...DEFAULT_CHOICE, related: true }), false);
  });

  it("lowers How to the most levels that are readable", () => {
    const reach = [...many(9, { how: 1 }), ...many(9, { how: 2 }), ...many(20, { how: 3 })];
    const all = withLevels(DEFAULT_CHOICE, "how", 3);
    assert.equal(isReadable(reach, all), false);
    assert.equal(fittingHow(reach, all), 2);
    assert.equal(fittingHow(reach, DEFAULT_CHOICE), undefined);
    // Nothing to lower: the first level alone is too much.
    assert.equal(fittingHow(many(30, { how: 1 }), DEFAULT_CHOICE), undefined);
    // Nor is How of use where Why alone is too much.
    assert.equal(fittingHow([...many(30, { why: 1 }), ...reach], all), undefined);
  });
});
