import { describe, expect, it } from "vitest";
import { buildScene, createDefaultRegistry, renderView, type SceneEdge, type SceneNode, type ScenePort } from "../src/index.ts";
import { CONNECTION_STYLE, type FlowGroupLabel } from "../src/kinds/interconnection.ts";
import { fixture, measurer } from "./support.ts";

const registry = createDefaultRegistry();
const input = fixture("solar-pump-station");
const scene = buildScene(input, registry);
const nodes = input.product.projection.nodes;

const text = (line: { text: string }[]) => line.map((part) => part.text).join("");

/** The scene id of the port `part.port` of the drawing. */
function portId(part: string, port: string): string {
  const index = nodes.findIndex((node) => node.name === port && node.metaclass === "PortUsage" && nodes[node.owner ?? -1]?.name === part);
  expect(index, `${part}.${port}`).toBeGreaterThanOrEqual(0);
  return `n${index}`;
}

function ports(list: readonly SceneNode[]): ScenePort[] {
  return list.flatMap((node) => [...node.ports, ...ports(node.children)]);
}

function edgeBetween(a: string, b: string): SceneEdge {
  const found = scene.edges.filter((edge) => (edge.source === a && edge.target === b) || (edge.source === b && edge.target === a));
  expect(found, `${a} - ${b}`).toHaveLength(1);
  return found[0];
}

const flowGroup = (edge: SceneEdge) => edge.labels.find((label): label is FlowGroupLabel => "flows" in label);

describe("interconnection view", () => {
  it("draws a flow on a connection as one line with a flow node (8.2.3.16 flow-on-connection)", () => {
    // Five connections and interfaces, three binding connectors and one flow with no connection
    // under it: the six flows on connections add no line of their own.
    expect(scene.edges).toHaveLength(9);
    expect(scene.edges.filter((edge) => edge.style === "flow")).toHaveLength(0);
    const pipe = edgeBetween(portId("well", "outlet"), portId("pump", "suction"));
    expect(pipe.style).toBe(CONNECTION_STYLE);
    // The flow's label sits first, next to its triangle on the line; the connection's follows.
    expect(pipe.labels.map((label) => text(label.line))).toEqual(["Water", "supplyPipe : Pipe"]);
    expect(flowGroup(pipe)?.flows.map((flow) => flow.direction)).toEqual(["forward"]);
  });

  it("runs a connection the way its flow goes, whatever order its ends are written in", () => {
    // `connect pump.dcIn to controller.dcOut` carries `flow of DcPower from controller.dcOut ...`.
    const power = edgeBetween(portId("controller", "dcOut"), portId("pump", "dcIn"));
    expect(power.source).toBe(portId("controller", "dcOut"));
    expect(flowGroup(power)?.flows.map((flow) => [text(flow.line), flow.direction])).toEqual([["DcPower", "forward"]]);
  });

  it("labels an interface and points each of its flow nodes its own way (8.2.3.14)", () => {
    const control = edgeBetween(portId("controller", "pumpLink"), portId("pump", "control"));
    expect(control.source).toBe(portId("controller", "pumpLink"));
    // `«interface» name : Type` on one line, after the flow labels (8.2.3.14 `interface-connection`).
    expect(text(control.labels[1].line)).toBe("«interface» control : ControlLink");
    expect(control.labels[1].below).toBeUndefined();
    // Flows against the line come first, so the two triangles point away from each other.
    expect(flowGroup(control)?.flows.map((flow) => [text(flow.line), flow.direction])).toEqual([
      ["Telemetry", "reverse"],
      ["Command", "forward"],
    ]);
  });

  it("draws a flow without a connection as its own line with the full flow label", () => {
    const level = edgeBetween(portId("tank", "levelOut"), portId("controller", "levelIn"));
    expect(level.style).toBe(CONNECTION_STYLE);
    expect(flowGroup(level)?.flows.map((flow) => text(flow.line))).toEqual(["levelReading of Level"]);
  });

  it("draws binding connectors to nested ports with `=`", () => {
    const binding = edgeBetween(portId("pump", "dcIn"), portId("motor", "dcIn"));
    expect(binding.style).toBe("binding");
    expect(binding.labels.map((label) => text(label.line))).toEqual(["="]);
  });

  it("puts directed ports by direction and undirected ones on the side their connections use", () => {
    const sides = new Map(ports(scene.nodes).map((port) => [port.id, port]));
    // `~ControlPort` and `ControlPort` have an `in` and an `out` feature: no single direction.
    expect(sides.get(portId("controller", "pumpLink"))?.direction).toBe("inout");
    expect(sides.get(portId("controller", "pumpLink"))?.side).toBe("east");
    expect(sides.get(portId("pump", "control"))?.side).toBe("west");
    // Conjugation turns the `out` item of `DcPort` into an `in` port.
    expect(sides.get(portId("controller", "dcIn"))?.direction).toBe("in");
    expect(sides.get(portId("controller", "dcIn"))?.conjugated).toBe(true);
    expect(text(sides.get(portId("controller", "dcIn"))?.label ?? [])).toContain("~DcPort");
  });

  it("paints one triangle per flow, on the line, pointing along the flow", async () => {
    const { svg, layout } = await renderView(input, { registry, measure: measurer, theme: "light" });
    expect(svg.match(/class="vr-flow-node"/g)).toHaveLength(7);
    const water = layout.edges.find((placed) => placed.edge.source === portId("well", "outlet"))!;
    const group = svg.slice(svg.indexOf(`data-id="${water.edge.id}"`));
    const triangle = /class="vr-flow-node"[^>]*><path d="M([\d.]+),([\d.]+) L([\d.]+),([\d.]+)/.exec(group)!;
    const [tipX, tipY, baseX] = [Number(triangle[1]), Number(triangle[2]), Number(triangle[3])];
    // The tip lies on the route.
    const onRoute = water.points.slice(1).some((point, i) => {
      const a = water.points[i];
      const within = (v: number, p: number, q: number) => v >= Math.min(p, q) - 0.5 && v <= Math.max(p, q) + 0.5;
      return within(tipX, a.x, point.x) && within(tipY, a.y, point.y) && (a.x === point.x || a.y === point.y);
    });
    expect(onRoute).toBe(true);
    // The pipe runs west to east from the well to the pump: the tip is east of the base.
    expect(tipX).toBeGreaterThan(baseX);
  });
});

describe("interfaces between the same two ports", () => {
  const parallel = fixture("parallel-interfaces-links");
  const parallelScene = buildScene(parallel, registry);
  const productNodes = parallel.product.projection.nodes;
  const nameOf = (node: number) => productNodes[node]?.name;
  const port = (name: string) => `n${productNodes.findIndex((node) => node.name === name && node.metaclass === "PortUsage")}`;

  it("puts each interface's flow on that interface's own line, the way it goes (8.2.3.16)", () => {
    const lines = parallelScene.edges.filter((edge) => edge.style === CONNECTION_STYLE);
    expect(lines).toHaveLength(2);
    const byName = new Map(lines.map((edge) => [nameOf(parallel.product.projection.edges[edge.ref!.edge!].origin), edge]));
    const drive = byName.get("drive")!;
    const regen = byName.get("regen")!;
    // `drive` runs motor to wheel and `regen` wheel to motor: one flow each, never both on one line.
    expect(flowGroup(drive)?.flows).toHaveLength(1);
    expect(flowGroup(regen)?.flows).toHaveLength(1);
    expect(nameOf(productNodes[flowGroup(drive)!.flows[0].node!]?.owner ?? -1)).toBe("drive");
    expect(nameOf(productNodes[flowGroup(regen)!.flows[0].node!]?.owner ?? -1)).toBe("regen");
    // A flow that writes no `of` is labelled by the type of the item it carries (8.2.3.16
    // `flow-label`): the product publishes the source item's type as the implied payload type.
    expect(text(flowGroup(drive)!.flows[0].line)).toBe("Torque");
    // Each line runs the way its own flow goes.
    expect([drive.source, drive.target, flowGroup(drive)!.flows[0].direction]).toEqual([port("shaft"), port("hub"), "forward"]);
    expect([regen.source, regen.target, flowGroup(regen)!.flows[0].direction]).toEqual([port("hub"), port("shaft"), "forward"]);
  });
});
