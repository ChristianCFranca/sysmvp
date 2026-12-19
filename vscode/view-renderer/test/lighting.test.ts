import { describe, expect, it } from "vitest";
import { buildScene, createDefaultRegistry } from "../src/index.ts";
import { walkNodes, type SceneEdge, type SceneNode, type TextLine } from "../src/scene.ts";
import { fixture } from "./support.ts";

const registry = createDefaultRegistry();
const text = (line: TextLine) => line.map((part) => part.text).join("");
const labels = (edge: SceneEdge) => (edge.labels ?? []).map((label) => [label.line, ...(label.below ?? [])].map(text).join(" "));
const nodeNamed = (nodes: readonly SceneNode[], name: string) =>
  [...walkNodes(nodes)].find((node) => node.header.some((line) => line.some((part) => part.text === name)));

describe("interfaces and succession flows (8.2.3.14, 8.2.3.16)", () => {
  const scene = buildScene(fixture("lighting-airfield"), registry);

  it("draws an interface as one line carrying the flows its definition declares, in long and short form", () => {
    for (const name of ["mainFeed", "backupFeed"]) {
      const line = scene.edges.find((edge) => labels(edge).some((label) => label === `«interface» ${name} : ElectricInterface`));
      expect(line, name).toBeDefined();
      expect(labels(line!), name).toContain("ElectricPower");
    }
    // The interface usage and its end features are never boxes or ports of their own.
    const headers = [...walkNodes(scene.nodes)].flatMap((node) => node.header.map(text));
    expect(headers.some((header) => header.includes("«interface»"))).toBe(false);
    const ports = [...walkNodes(scene.nodes)].flatMap((node) => node.ports.map((port) => text(port.label ?? [])));
    expect(ports.some((port) => port.startsWith("entryPort") || port.startsWith("exitPort"))).toBe(false);
  });

  it("draws a succession flow dashed, a flow solid", () => {
    const succession = scene.edges.find((edge) => labels(edge).some((label) => label.startsWith("lampFeed")));
    expect(succession?.style).toBe("interconnection.succession-flow");
    const flow = scene.edges.find((edge) => labels(edge).some((label) => label === "Clicks"));
    expect(flow?.style).not.toBe("interconnection.succession-flow");
  });

  it("draws an action flow's succession flow dashed", () => {
    const flows = buildScene(fixture("lighting-take-picture"), registry).edges;
    expect(flows.some((edge) => edge.style === "af-succession-flow")).toBe(true);
  });
});

describe("user-defined keywords (8.2.3.6, 8.2.3.7)", () => {
  const scene = buildScene(fixture("lighting-structure"), registry);

  it("puts the keyword in the name compartment's keyword line", () => {
    const radio = nodeNamed(scene.nodes, "AircraftRadio");
    expect(text(radio!.header[0])).toBe("«#safety part def»");
  });

  it("puts the keyword before the feature in a compartment line and lists no metadata member", () => {
    const controller = nodeNamed(scene.nodes, "LightingController")!;
    const lines = controller.compartments.flatMap((compartment) => compartment.lines.map(text));
    expect(lines).toContain("#mop switchTime : DurationValue");
    expect(lines).toContain("powerIn : ~PowerPort");
    expect(controller.compartments.some((compartment) => compartment.title === "metadata")).toBe(false);
  });

  it("repeats the language-defined prefix of a declaration (8.2.3.6)", () => {
    expect(text(nodeNamed(scene.nodes, "operator")!.header[0])).toBe("«ref part»");
    const pilot = nodeNamed(buildScene(fixture("lighting-airfield"), registry).nodes, "pilot");
    expect(text(pilot!.header[0])).toBe("«ref part»");
  });
});

describe("an exposed package in an interconnection view (8.2.3.5)", () => {
  it("carries its name in the tab when its members are drawn inside it", () => {
    const scene = buildScene(fixture("lighting-wiring"), registry);
    const wiring = scene.nodes.find((node) => node.header.some((line) => text(line) === "Wiring"));
    expect(wiring?.shape).toBe("package-with-name-in-tab");
    expect(wiring?.header.map(text)).toEqual(["Wiring"]);
  });

  it("draws the features in the package, not its definitions (9.2.20.2.6)", () => {
    const scene = buildScene(fixture("lighting-wiring"), registry);
    const headers = [...walkNodes(scene.nodes)].map((node) => node.header.map(text).join(" "));
    expect(headers.some((header) => header.includes("Fuse"))).toBe(false);
    expect(headers.some((header) => header.includes("supply"))).toBe(true);
  });
});
