import assert from "node:assert/strict";
import { describe, it } from "node:test";
import type { DiagramProduct } from "../../generated/diagram-product/DiagramProduct";
import { focusNodes } from "../../forkView/viewFocus";

type Nodes = DiagramProduct["projection"]["nodes"];
const nodes = (...made: Array<[key: string, owner: number | null]>) => made.map(([presentationKey, owner]) => ({ presentationKey, owner })) as unknown as Nodes;

describe("focusNodes", () => {
  const car = nodes(["car", null], ["engine", 0], ["mass", 1], ["power", 1], ["lost", null]);

  it("finds a node for each place the element has", () => {
    assert.deepEqual(focusNodes(car, ["engine", "car"], () => true), [0, 1]);
    assert.deepEqual(focusNodes(car, ["gone"], () => true), []);
  });

  it("takes the nearest owner that is drawn for a line of a compartment, once", () => {
    assert.deepEqual(focusNodes(car, ["mass", "power"], (node) => node < 2), [1]);
    assert.deepEqual(focusNodes(car, ["mass"], (node) => node === 0), [0]);
    assert.deepEqual(focusNodes(car, ["lost"], (node) => node === 0), []);
  });
});
