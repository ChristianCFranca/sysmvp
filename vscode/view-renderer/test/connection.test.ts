import { describe, expect, it } from "vitest";
import { buildScene, createDefaultRegistry, renderView, type Scene } from "../src/index.ts";
import type { TextLine } from "../src/scene.ts";
import { fixture, measurer } from "./support.ts";

const scene = (name: string): Scene => buildScene(fixture(name), createDefaultRegistry());
const text = (line: TextLine) => line.map((part) => part.text).join("");
const nameOf = (content: Scene, id: string) => {
  const node = content.nodes.find((candidate) => candidate.id === id || candidate.ports.some((port) => port.id === id))!;
  return node.shape === "connection-dot" ? text(node.label!.at(-1)!) : text(node.header.at(-1)!);
};
const lines = (content: Scene) =>
  content.edges.map((edge) => ({
    ends: [nameOf(content, edge.source), nameOf(content, edge.target)],
    style: edge.style,
    label: edge.labels.flatMap((label) => [label.line, ...(label.below ?? [])]).map(text),
  }));

describe("connections in a General View (8.2.3.13)", () => {
  it("draws a connection with two ends as a line, labelled with its keyword and declaration", () => {
    expect(lines(scene("connections-conflicts")).filter((line) => line.label.length > 0)).toEqual([
      { ends: ["<CN-1> fastBoiling", "<CN-4> quietMorning"], style: "connection", label: ["«#conflict connection»", "<C-02> speedNoise"] },
    ]);
  });

  it("draws one with three ends as a dot with a line to each", () => {
    const content = scene("connections-conflicts");
    const dots = content.nodes.filter((node) => node.shape === "connection-dot");
    expect(dots.map((dot) => dot.label!.map(text))).toEqual([["«#conflict connection»", "<C-01> speedSafetyPrice"]]);
    const segments = lines(content).filter((line) => line.label.length === 0);
    expect(segments.map((segment) => segment.ends.filter((end) => !end.startsWith("<C-01>"))).flat().sort()).toEqual(["<CN-1> fastBoiling", "<CN-2> childSafety", "<CN-3> lowPrice"]);
    expect(segments.every((segment) => segment.style === "connection" && segment.ends.includes("<C-01> speedSafetyPrice"))).toBe(true);
  });

  it("brings in a connection with a keyword for its ends, and a plain one only when exposed", () => {
    // The view exposes the concerns; the conflicts and `plain` are in another package.
    const content = scene("connections-conflicts");
    expect(content.nodes).toHaveLength(6);
    expect(lines(content).flatMap((line) => line.label)).not.toContain("plain");
  });

  it("reads named ends and ends inside another element, and leaves a derivation as it is", () => {
    const drawn = lines(scene("connections-mixed"));
    expect(drawn.filter((line) => line.ends.includes("<C-03> named")).flatMap((line) => line.ends).filter((end) => end !== "<C-03> named").sort()).toEqual(["<R-1> boilTime", "<R-3> wallTemperature", "kettle"]);
    expect(drawn.find((line) => line.label.includes("<C-04> chained"))?.ends).toEqual(["<R-2> heaterPower", "kettle"]);
    // Its keyword is the user's, so it keeps the `#` (7.27.4), though the view does not expose it.
    expect(drawn.filter((line) => line.style === "derivation")).toEqual([{ ends: ["<R-1> boilTime", "<R-2> heaterPower"], style: "derivation", label: ["«#derivation»"] }]);
  });

  it("lays out ends inside one package on one side of a dot outside it", () => {
    const content = scene("packages-dot-elsewhere");
    const segments = content.edges.filter((edge) => edge.style === "connection" && edge.labels.length === 0);
    expect(segments).toHaveLength(3);
    expect(new Set(segments.map((segment) => segment.source)).size).toBe(1);
  });

  it("draws the dot once, with its lines meeting on it in both reading directions", async () => {
    for (const orientation of ["vertical", "horizontal"] as const) {
      const { layout, svg } = await renderView(fixture("connections-mixed"), { registry: createDefaultRegistry(), measure: measurer, theme: "light", orientation });
      const dot = layout.nodes.filter((placed) => placed.node.shape === "connection-dot");
      expect(dot).toHaveLength(1);
      expect(svg.split("&lt;C-03&gt;")).toHaveLength(2);
      const { box } = dot[0];
      const ends = layout.edges.filter((edge) => edge.edge.source.startsWith(`${dot[0].node.id}:`) || edge.edge.target.startsWith(`${dot[0].node.id}:`));
      expect(ends).toHaveLength(3);
      for (const { edge, points } of ends) {
        const at = edge.source.startsWith(`${dot[0].node.id}:`) ? points[0] : points[points.length - 1];
        expect(Math.hypot(at.x - (box.x + box.width / 2), at.y - (box.y + box.height / 2))).toBeCloseTo(box.width / 2, 0);
      }
    }
  });
});
