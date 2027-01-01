import { describe, expect, it } from "vitest";
import { buildScene, createDefaultRegistry, renderView } from "../src/index.ts";
import { walkNodes } from "../src/scene.ts";
import { fixture, measurer } from "./support.ts";

const text = (line: { text: string }[]) => line.map((part) => part.text).join("");

/** The titles of each box's compartments, by the box's name. */
function titles(name: string): Record<string, (string | undefined)[]> {
  const input = fixture(name);
  const { nodes } = buildScene(input, createDefaultRegistry());
  return Object.fromEntries([...walkNodes(nodes)].filter((node) => node.header.length > 1).map((node) => [input.product.projection.nodes[node.ref!.node!].name, node.compartments.map(({ title }) => title)]));
}

function objectives(name: string): Record<string, string[] | undefined> {
  const input = fixture(name);
  const { nodes } = buildScene(input, createDefaultRegistry());
  return Object.fromEntries(nodes.map((node) => [input.product.projection.nodes[node.ref!.node!].name, node.compartments.find(({ title }) => title === "objective")?.lines.map(text)]));
}

// `action-flow-compartment` has the title `action flow` (8.2.3.17), `state-transition-compartment`
// has `state transition` (8.2.3.18) and `objective-compartment` has `objective` (8.2.3.22).
describe("the titles of the compartments", () => {
  it("names the steps that come after other compartments, in every kind that has them", () => {
    const flows = titles("compartments-flows");
    for (const name of ["ActionDef", "actionUsage", "CalcDef", "calcUsage"]) expect(flows[name], name).toEqual(["attributes", "action flow"]);
    for (const name of ["CaseDef", "caseUsage", "UseCaseDef", "useCaseUsage", "inheritsObjective", "AnalysisDef", "analysisUsage", "VerificationDef", "verificationUsage"]) {
      expect(flows[name], name).toEqual(["subject", "objective", "action flow"]);
    }
  });

  it("needs none for steps right under the name, at any depth", () => {
    const flows = titles("compartments-flows");
    expect([flows.plain, flows.inner, flows.titled, flows.step]).toEqual([[], [], ["attributes", "action flow"], []]);
  });

  it("names the states that come after other compartments", () => {
    expect(titles("compartments-modes")).toEqual({
      Modes: ["attributes", "state transition"],
      driving: ["attributes", "state transition"],
      cruising: [],
      parked: [],
      locked: [],
    });
  });

  it("puts the title between the compartments and the steps", async () => {
    for (const [name, title] of [["compartments-flows", "action flow"], ["compartments-modes", "state transition"]]) {
      const { layout } = await renderView(fixture(name), { registry: createDefaultRegistry(), measure: measurer, theme: "light" });
      const walk = (nodes: typeof layout.nodes): void => nodes.forEach((placed) => {
        const count = placed.node.compartments.length;
        if (placed.node.compartments.at(-1)?.title === title) {
          const top = Math.min(...placed.children.map((child) => child.box.y)) - placed.box.y;
          // The header and every compartment take at least a line of text each.
          expect(top).toBeGreaterThan((count + 1) * measurer.lineHeightOf([{ text: title, role: "compartmentTitle" }]));
        }
        walk(placed.children);
      });
      walk(layout.nodes);
    }
  });
});

describe("the objective of a case", () => {
  const said = {
    CaseDef: ["goal"],
    caseUsage: ["goal"],
    UseCaseDef: ["Carry a passenger from one place to another, safely, on time and for a price known before the trip."],
    useCaseUsage: ["Carry a passenger."],
    AnalysisDef: ["Find the fuel used."],
    analysisUsage: ["Find the fuel used."],
    VerificationDef: ["Show that the trip is safe."],
    verificationUsage: ["Show that the trip is safe."],
  };

  it("is said in an Action Flow View, `^` when it is inherited", () => {
    const flows = objectives("compartments-flows");
    expect(flows).toMatchObject(said);
    expect(flows.inheritsObjective).toEqual(["^ Carry a passenger from one place to another, safely, on time and for a price known before the trip."]);
    expect(flows.ActionDef).toBeUndefined();
  });

  it("is said in a General View, where a verification keeps its arrow to what it verifies", () => {
    expect(objectives("compartments-cases")).toMatchObject(said);
    const input = fixture("compartments-cases");
    const verifies = input.product.projection.edges.filter(({ kind }) => kind === "verify").map(({ source }) => input.product.projection.nodes[source].name);
    expect(verifies.sort()).toEqual(["VerificationDef", "verificationUsage"]);
  });

  it("stays with the texts where a tree shows no other compartment", () => {
    expect(objectives("compartments-texts")).toEqual({
      analysisUsage: ["Find the fuel used."],
      verificationUsage: ["Show that the trip is safe."],
      caseUsage: undefined,
      safeTrip: undefined,
    });
  });
});
