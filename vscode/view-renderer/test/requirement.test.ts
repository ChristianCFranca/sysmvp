import { describe, expect, it } from "vitest";
import { buildScene, createDefaultRegistry, TOKENS } from "../src/index.ts";
import { documentationLines, wrapLine } from "../src/notations/requirement.ts";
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
