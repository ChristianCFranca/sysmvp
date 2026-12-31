import { describe, expect, it } from "vitest";
import { buildScene, createDefaultRegistry, renderView } from "../src/index.ts";
import { fixture, measurer } from "./support.ts";

const registry = createDefaultRegistry();
const text = (line: { text: string }[]) => line.map((part) => part.text).join("");

/** The view drawn, with its boxes and lines by the names the model gives its elements. */
async function drawn(name: string) {
  const input = fixture(name);
  const { layout, scene } = await renderView(input, { registry, measure: measurer, theme: "light" });
  const nameOf = (id: string) => {
    const node = scene.nodes.find((candidate) => candidate.id === id)!;
    return input.product.projection.nodes[node.ref!.node!].name;
  };
  const box = (name: string) => layout.nodes.find(({ node }) => nameOf(node.id) === name)!.box;
  const lines = scene.edges.map((edge) => `${nameOf(edge.source)} ${edge.style} ${nameOf(edge.target)}`).sort();
  const titles = (name: string) => scene.nodes.find(({ id }) => nameOf(id) === name)!.compartments.map(({ title }) => title);
  return { scene, layout, box, lines, titles, names: scene.nodes.map(({ id }) => nameOf(id)).sort() };
}

describe("the tree diagram of a trace", () => {
  it("has one box for each element exposed by its name, also within another one", async () => {
    const { names } = await drawn("trace-tree");
    expect(names).toEqual(["base", "boil", "heat", "noBurns", "quiet", "safety", "shutOff", "signal", "spare", "stop", "switch"]);
  });

  it("draws every relationship of the trace, and no other", async () => {
    const { lines } = await drawn("trace-tree");
    expect(lines).toMatchInlineSnapshot(`
      [
        "base dependency quiet",
        "base dependency switch",
        "base relationship boil",
        "boil composite-membership heat",
        "boil composite-membership stop",
        "boil dependency shutOff",
        "noBurns composite-membership safety",
        "noBurns derivation shutOff",
        "quiet connection shutOff",
        "shutOff composite-membership signal",
        "spare dependency shutOff",
      ]
    `);
  });

  it("puts the reasons above, what realizes them below and what is only related beside", async () => {
    const { box } = await drawn("trace-tree");
    const below = (lower: string, upper: string) => expect(box(lower).y, `${lower} below ${upper}`).toBeGreaterThan(box(upper).y + box(upper).height);
    below("noBurns", "safety");
    below("shutOff", "noBurns");
    below("signal", "shutOff");
    below("boil", "shutOff");
    below("heat", "boil");
    below("base", "boil");
    below("switch", "base");
    const [spare, shutOff] = [box("spare"), box("shutOff")];
    expect(spare.x).toBeGreaterThan(shutOff.x + shutOff.width);
    expect(spare.y).toBeLessThan(shutOff.y + shutOff.height);
    expect(spare.y + spare.height).toBeGreaterThan(shutOff.y);
  });

  it("keeps boxes apart", async () => {
    for (const name of ["trace-tree", "trace-tree-compartments"]) {
      const { layout } = await drawn(name);
      const boxes = layout.nodes.map(({ box }) => box);
      boxes.forEach((a, at) => boxes.slice(at + 1).forEach((b) => {
        const apart = a.x + a.width <= b.x || b.x + b.width <= a.x || a.y + a.height <= b.y || b.y + b.height <= a.y;
        expect(apart, name).toBe(true);
      }));
    }
  });

  it("shows only names and texts unless the view keeps the compartments", async () => {
    const brief = await drawn("trace-tree");
    expect(brief.titles("shutOff")).toEqual(["doc"]);
    expect(brief.titles("base")).toEqual([]);
    const full = await drawn("trace-tree-compartments");
    // What a line says is not said again in the box.
    expect(full.titles("base")).toEqual(["attributes", "states"]);
  });
});

describe("the arrows of any general view", () => {
  it("draws perform, exhibit, require and assume to what they reference", () => {
    const input = fixture("trace-arrows");
    const scene = buildScene(input, registry);
    const nameOf = (id: string) => input.product.projection.nodes[scene.nodes.find((node) => node.id === id)!.ref!.node!].name;
    const labelled = scene.edges.map((edge) => `${nameOf(edge.source)} ${(edge.labels ?? []).map(({ line }) => text(line)).join(" ")} ${nameOf(edge.target)}`).sort();
    expect(labelled).toMatchInlineSnapshot(`
      [
        "boil «satisfy» shutOff",
        "pump «exhibit» heating",
        "pump «perform» boil",
        "safeUse «assume» cold",
        "safeUse «require» shutOff",
      ]
    `);
  });
});
