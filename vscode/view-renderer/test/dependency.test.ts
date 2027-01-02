import { describe, expect, it } from "vitest";
import { buildScene, createDefaultRegistry } from "../src/index.ts";
import { fixture } from "./support.ts";

/** Each dependency drawn in `name`: its ends, and its label with `|` between the lines. */
function dependencies(name: string): string[] {
  const input = fixture(name);
  const { edges } = buildScene(input, createDefaultRegistry());
  const { nodes } = input.product.projection;
  const nameOf = (id: string) => nodes[Number(id.slice(1))].name;
  return edges
    .filter((edge) => edge.style === "dependency")
    .map((edge) => {
      const text = edge.labels.flatMap(({ line, below }) => [line, ...(below ?? [])]).map((line) => line.map((part) => part.text).join(""));
      return `${nameOf(edge.source)} > ${nameOf(edge.target)}: ${text.join(" | ")}`.trim();
    })
    .sort();
}

describe("dependency notation (8.2.3.3)", () => {
  it("labels a dependency with its prefix keyword and leaves a plain one bare", () => {
    const { edges } = buildScene(fixture("dependency-keywords"), createDefaultRegistry());
    expect(edges.map((edge) => edge.style)).toEqual(["dependency", "dependency"]);
    expect(edges.map((edge) => edge.labels.map((label) => label.line.map((part) => part.text).join("")))).toEqual([["«#refinement»"], []]);
  });

  it("writes the identification of a dependency on its arrow, under its keyword", () => {
    expect(dependencies("dependency-names").filter((line) => !line.startsWith("Camera"))).toEqual([
      "PictureFormat > ColorProfile: <D-02>",
      "PictureFormat > JpegStandard: formatFromStandard",
      "TakePicture > CapturePhoto: «#refinement» | <D-03> stepsOfCapture",
      "TakePicture > Picture:",
      "TakePicture > PictureFormat: «#refinement»",
    ]);
  });

  it("hides no name or keyword behind another dependency between the same elements", () => {
    expect(dependencies("dependency-names").filter((line) => line.startsWith("Camera"))).toEqual([
      "Camera > Lens:",
      "Camera > Lens: opticalFit",
      "Camera > Lens: sold together",
      "Camera > Lens: «#refinement»",
    ]);
  });

  it("writes a name on the arrow of each pair of ends, and once for the ends one box holds", () => {
    expect(dependencies("dependency-names-ends")).toEqual([
      "Grip > Alloy: supplyContract",
      "Shell > Alloy: shellMaterial",
      "Shell > Alloy: supplyContract",
    ]);
  });
});
