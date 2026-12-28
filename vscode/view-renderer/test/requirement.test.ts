import { describe, expect, it } from "vitest";
import { buildScene, createDefaultRegistry, renderView, TOKENS } from "../src/index.ts";
import { documentationLines } from "../src/generic.ts";
import { wrapLine } from "../src/text.ts";
import { run, walkNodes, type SceneNode, type TextLine } from "../src/scene.ts";
import { fixture, measurer } from "./support.ts";

const text = (line: TextLine) => line.map((part) => part.text).join("");
const scene = () => buildScene(fixture("kettle-requirements"), createDefaultRegistry());
const byName = (nodes: SceneNode[], name: string) => {
  const found = [...walkNodes(nodes)].find((node) => node.header.some((line) => line.some((part) => part.role === "name" && part.text === name)));
  if (!found) throw new Error(`no node named ${name}`);
  return found;
};
const compartments = (node: SceneNode) => Object.fromEntries(node.compartments.map((compartment) => [compartment.title, compartment.lines.map(text)]));

describe("the verdict of a satisfy (7.21.4)", () => {
  it("is said under the keyword when the values decide it, and left out otherwise", () => {
    const { edges } = buildScene(fixture("satisfy-verdicts"), createDefaultRegistry());
    const labels = edges.flatMap((edge) => edge.labels.map((label) => [label.line, ...(label.below ?? [])].map(text)));
    expect(labels.sort()).toEqual([["«satisfy»"], ["«satisfy»"], ["«satisfy»", "does not hold"], ["«satisfy»", "holds"]]);
  });
});

describe("a satisfy without `by` (7.21.4, Table 20)", () => {
  it("is an arrow from the element it is written in, and only from that one", () => {
    const { nodes, edges } = buildScene(fixture("satisfy-arrows"), createDefaultRegistry());
    const names = new Map([...walkNodes(nodes)].map((node) => [node.id, node.header.flat().find((part) => part.role === "name")?.text]));
    const satisfies = edges
      .filter((edge) => edge.style === "dependency")
      .map((edge) => [names.get(edge.source), edge.labels.map((label) => text(label.line)).join(), names.get(edge.target)].join(" "));
    expect(satisfies.sort()).toEqual([
      "Flange «not satisfy» strong",
      "Flange «satisfy» light",
      "casing «satisfy» light",
      "rotor «satisfy» light",
      "rotor «satisfy» short",
    ]);
    // A requirement of its own is in the same box, so there is no arrow to draw.
    expect(compartments(byName(nodes, "gasket"))).toMatchObject({ requirements: ["thin : MaxMass"], "satisfy requirements": ["thin", "soft : MaxMass"] });
    expect(compartments(byName(nodes, "Flange"))["satisfy requirements"]).toBeUndefined();
  });

  it("names its requirement in the satisfy requirements compartment when that is not in the view", () => {
    const { nodes } = buildScene(fixture("satisfy-compartments"), createDefaultRegistry());
    const lines = (name: string) => compartments(byName(nodes, name))["satisfy requirements"];
    expect(lines("Flange")).toEqual(["light", "not strong"]);
    expect(lines("casing")).toEqual(["light", "short by rotor"]);
    expect(lines("rotor")).toEqual(["light"]);
    expect(lines("spareGasket")).toEqual(["^thin", "^soft : MaxMass"]);
  });
});

describe("requirement notation (8.2.3.21)", () => {
  it("names a requirement with its prefix keywords, short name and type", () => {
    const node = byName(scene().nodes, "boilTimeLimit");
    expect(node.shape).toBe("requirement-usage");
    expect(node.header.map(text)).toEqual(["«#sysReq requirement»", "<SYS-1> boilTimeLimit : MaximumTime"]);
    expect(node.header[1][0]).toEqual(run("<SYS-1>", "shortName"));
  });

  it("draws doc, subject, require and assume constraints in the standard order", () => {
    const node = byName(scene().nodes, "boilTimeLimit");
    expect(node.compartments.map((compartment) => compartment.title)).toEqual(["doc", "subject", "require constraints", "assume constraints", "attributes"]);
    expect(compartments(node)).toMatchObject({
      doc: ["In normal mode, the kettle shall boil 1.7 l of water in at most 240 s."],
      subject: ["kettle : Kettle"],
      // Inherited from MaximumTime, so marked with a caret.
      "require constraints": ["^actual <= limit"],
      "assume constraints": ["kettle.mode == Mode::normal"],
    });
  });

  it("lists framed concerns and concern stakeholders", () => {
    const { nodes } = scene();
    expect(compartments(byName(nodes, "quickBoil")).frames).toEqual(["waiting : WaitingTime"]);
    const concern = byName(nodes, "WaitingTime");
    expect(concern.shape).toBe("requirement-definition");
    expect(concern.header.map(text)).toEqual(["«concern def»", "<C-1> WaitingTime"]);
    expect(compartments(concern).stakeholders).toEqual(["user : User"]);
  });

  it("draws `frame c;` as a solid arrow to the concern, in place of its compartment line", () => {
    const { nodes, edges } = buildScene(fixture("requirement-frames"), createDefaultRegistry());
    const frames = edges.filter((edge) => edge.style === "requirement-frame");
    expect(frames.map((edge) => [edge.source, edge.target, edge.labels.map((label) => text(label.line)).join()])).toEqual([
      [byName(nodes, "safeToTouch").id, byName(nodes, "burnt").id, "«frame»"],
    ]);
    expect(compartments(byName(nodes, "safeToTouch")).frames).toBeUndefined();
    // The specification has no arrow to a concern definition: the framed concern is a member.
    expect(compartments(byName(nodes, "boilQuickly")).frames).toEqual(["speed : FastBoiling"]);
    expect(compartments(byName(nodes, "safeForToddlers")).frames).toEqual(["^safety : ChildSafety"]);
  });

  it("draws the arrow from requirements, viewpoints and their definitions, once per frame", () => {
    const { nodes, edges } = buildScene(fixture("requirement-framers"), createDefaultRegistry());
    const nameOf = (id: string) => [...walkNodes(nodes)].find((node) => node.id === id)?.header.flat().find((part) => part.role === "name")?.text;
    const frames = edges.filter((edge) => edge.style === "requirement-frame").map((edge) => `${nameOf(edge.source)} → ${nameOf(edge.target)}`);
    expect(frames.sort()).toEqual(["Parents → cold", "WarmNeed → cold", "parents → cold", "quietLid → sleepingHouse", "quietSwitch → sleepingHouse", "staysWarm → cold"]);
  });

  it("lays out an arrow into a package, where ELK's default placement throws", async () => {
    const { svg } = await renderView(fixture("requirement-frame-into-package"), { registry: createDefaultRegistry(), measure: measurer, theme: "light" });
    expect(svg).toContain("quietSwitch");
    expect(svg).toContain("sleepingHouse");
  });

  it("keeps documentation and prefix metadata out of the member compartments", () => {
    for (const node of walkNodes(scene().nodes)) {
      if (!node.shape.startsWith("requirement-")) continue;
      const titles = node.compartments.map((compartment) => compartment.title);
      expect(titles, text(node.header[1])).not.toContain("members");
      expect(titles, text(node.header[1])).not.toContain("metadata");
    }
  });

  it("draws satisfy, verify and derivation with their keywords, and the derivation connection only as edges", () => {
    const { nodes, edges } = scene();
    const labelled = edges.map((edge) => [edge.style, edge.labels.map((label) => text(label.line)).join()]);
    expect(labelled).toEqual(
      expect.arrayContaining([
        ["dependency", "«satisfy»"],
        ["dependency", "«verify»"],
        ["derivation", "«#derivation»"],
      ]),
    );
    expect(labelled.filter(([style]) => style === "derivation")).toHaveLength(2);
    expect([...walkNodes(nodes)].some((node) => text(node.header[0]) === "«connection»")).toBe(false);
  });
});

describe("requirement text", () => {
  it("joins hard-wrapped doc lines into paragraphs", () => {
    expect(documentationLines(["A full kettle shall boil\nquickly.\n\nMeasured from switch-on."]).map(text)).toEqual([
      "A full kettle shall boil quickly.",
      "Measured from switch-on.",
    ]);
  });

  it("wraps at word boundaries within the requirement text width", () => {
    const width = TOKENS.space.requirementTextW;
    const line = [run("The kettle shall boil 1.7 l of water in at most 240 s from switch-on, in normal mode and at sea level.", "docText")];
    const lines = wrapLine(line, width, measurer);
    expect(lines.length).toBeGreaterThan(1);
    for (const wrapped of lines) expect(measurer.lineWidth(wrapped)).toBeLessThanOrEqual(width);
    expect(lines.map(text).join(" ")).toBe(text(line));
  });

  it("keeps a word wider than the width on a line of its own", () => {
    const long = "x".repeat(80);
    expect(wrapLine([run(`a ${long} b`, "docText")], 60, measurer).map(text)).toEqual(["a", long, "b"]);
  });
});
