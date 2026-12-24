import { describe, expect, it } from "vitest";
import { buildScene, createDefaultRegistry } from "../src/index.ts";
import { fixture } from "./support.ts";

describe("dependency notation (8.2.3.3)", () => {
  it("labels a dependency with its prefix keyword and leaves a plain one bare", () => {
    const { edges } = buildScene(fixture("dependency-keywords"), createDefaultRegistry());
    expect(edges.map((edge) => edge.style)).toEqual(["dependency", "dependency"]);
    expect(edges.map((edge) => edge.labels.map((label) => label.line.map((part) => part.text).join("")))).toEqual([["«#refinement»"], []]);
  });
});
