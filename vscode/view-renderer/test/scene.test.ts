import { describe, expect, it } from "vitest";
import { genericContent, keywordOf } from "../src/generic.ts";
import { buildScene, createDefaultRegistry, Registry, type RendererModule } from "../src/index.ts";
import { walkNodes } from "../src/scene.ts";
import { coreModule } from "../src/core.ts";
import { fixture, fixtureNames } from "./support.ts";

describe("keywords", () => {
  it("follow the SysML declaration keyword of each metaclass", () => {
    expect(keywordOf("PartDefinition")).toBe("part def");
    expect(keywordOf("PartUsage")).toBe("part");
    expect(keywordOf("UseCaseDefinition")).toBe("use case def");
    expect(keywordOf("ReferenceUsage")).toBe("ref");
    expect(keywordOf("CalculationDefinition")).toBe("calc def");
    expect(keywordOf("Package")).toBe("package");
  });
});

describe("the generic scene", () => {
  it("draws ports on their owner and connections between port ids", () => {
    const scene = buildScene(fixture("webshop-connections"), createDefaultRegistry());
    const nodes = [...walkNodes(scene.nodes)];
    const ports = new Set(nodes.flatMap((node) => node.ports.map((port) => port.id)));
    const ids = new Set(nodes.map((node) => node.id));
    expect(ports.size).toBe(30);
    expect(nodes).toHaveLength(15);
    const connections = scene.edges.filter((edge) => edge.style === "connection");
    expect(connections).toHaveLength(16);
    for (const edge of connections) {
      expect(ports.has(edge.source) || ids.has(edge.source)).toBe(true);
      expect(ports.has(edge.target) || ids.has(edge.target)).toBe(true);
    }
    // Connection usages are edges, never boxes.
    expect(nodes.some((node) => node.header.some((line) => line.some((part) => part.text === "«connection»")))).toBe(false);
  });

  it("keeps a general view's roots closed, members in compartments", () => {
    const scene = buildScene(fixture("drone-missions"), new Registry().use(coreModule));
    expect(scene.nodes).toHaveLength(6);
    for (const node of scene.nodes) {
      expect(node.children).toEqual([]);
      expect(node.compartments.map((compartment) => compartment.title)).toEqual(["subject", "actors", "members"]);
    }
  });

  it("marks inherited compartment members with a caret", () => {
    const scene = buildScene(fixture("webshop-connections"), new Registry().use(coreModule));
    const lines = scene.nodes[0].compartments.flatMap((compartment) => compartment.lines);
    expect(lines.length).toBeGreaterThan(0);
    expect(lines.every((line) => line[0].text === "^")).toBe(true);
  });

  it("draws every fixture with ids unique and every edge end drawn", () => {
    for (const name of fixtureNames()) {
      const scene = buildScene(fixture(name), createDefaultRegistry());
      const ids = [...walkNodes(scene.nodes)].flatMap((node) => [node.id, ...node.ports.map((port) => port.id)]);
      expect(new Set(ids).size, name).toBe(ids.length);
      for (const edge of scene.edges) {
        expect(ids, `${name} ${edge.id}`).toContain(edge.source);
        expect(ids, `${name} ${edge.id}`).toContain(edge.target);
        expect(edge.source).not.toBe(edge.target);
      }
    }
  });
});

describe("the registry", () => {
  it("asks the latest element notation first, so a module overrides the core", () => {
    const input = fixture("drone-missions");
    const useCase: RendererModule = {
      id: "test",
      elements: [
        {
          id: "test.use-case",
          appliesTo: (node) => node.metaclass === "UseCaseDefinition",
          decorate: (draft) => ({ ...draft, shape: "definition", compartments: [] }),
        },
      ],
    };
    const scene = buildScene(input, createDefaultRegistry().use(useCase));
    expect(scene.nodes.every((node) => node.compartments.length === 0)).toBe(true);
  });

  it("lets an edge notation leave an edge out", () => {
    const registry = createDefaultRegistry().use({
      id: "test",
      edges: [{ id: "drop", appliesTo: (edge) => edge.kind === "connector", decorate: () => null }],
    });
    const scene = buildScene(fixture("webshop-connections"), registry);
    expect(scene.edges.filter((edge) => edge.style === "connection")).toHaveLength(0);
  });

  it("refuses a painter nobody registered rather than drawing nothing", () => {
    expect(() => new Registry().shape("usage")).toThrow(/No shape painter/);
  });

  it("covers every view kind of the scene with a module or the core's generic drawing", () => {
    const registry = createDefaultRegistry();
    for (const kind of ["general-view", "interconnection-view", "action-flow-view", "state-transition-view", "browser-view", "grid-view", "geometry-view"] as const) {
      expect(registry.kind(kind), kind).toBeDefined();
    }
  });

  it("builds generic content with any depth", () => {
    const input = fixture("webshop-connections");
    const registry = createDefaultRegistry();
    const context = { input, product: input.product, projection: input.product.projection, registry };
    const closed = genericContent(context, { depth: 0 });
    expect(closed.nodes).toHaveLength(1);
    expect(closed.nodes[0].children).toEqual([]);
  });
});
