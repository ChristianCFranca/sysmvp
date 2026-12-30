import { describe, expect, it } from "vitest";
import { buildScene, createDefaultRegistry, renderView, TOKENS, type SceneEdge, type SceneNode, type ScenePort } from "../src/index.ts";
import { CONNECTION_STYLE, connectionStyle, FLOW_STYLE, SUCCESSION_FLOW_STYLE, type FlowGroupLabel, type FlowLanesLabel } from "../src/kinds/interconnection.ts";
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
    expect(level.style).toBe(FLOW_STYLE);
    expect(flowGroup(level)).toBeUndefined();
    expect(level.labels.map((label) => text(label.line))).toEqual(["levelReading of Level"]);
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
    expect(svg.match(/class="vr-flow-node"/g)).toHaveLength(6);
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

  it("keeps the item type between the line and the interface label, above the line and below it", async () => {
    const { svg, layout } = await renderView(parallel, { registry, measure: measurer, theme: "light", orientation: "horizontal" });
    const sides = layout.edges.filter((placed) => flowGroup(placed.edge)).map((placed) => {
      const group = svg.slice(svg.indexOf(`data-id="${placed.edge.id}"`));
      const y = (pattern: RegExp) => Number(pattern.exec(group)![1]);
      const line = y(/class="vr-flow-node"[^>]*><path d="M[\d.]+,([\d.]+)/);
      const item = y(/class="vr-flow-node".*?<text[^>]* y="([\d.]+)"/);
      const name = y(/<text[^>]* y="([\d.]+)"[^>]*>(?:<tspan[^>]*>)?«interface»/);
      expect(Math.abs(item - line)).toBeLessThan(Math.abs(name - line));
      expect(Math.sign(item - line)).toBe(Math.sign(name - line));
      return name < line ? "above" : "below";
    });
    // The layout puts one interface on each side, so both orders are covered.
    expect(sides.sort()).toEqual(["above", "below"]);
  });

  it("keeps the triangles of one line beside their labels when a bend passes nearer to them", () => {
    const control = scene.edges.find((edge) => flowGroup(edge)?.flows.length === 2)!;
    const [group, name] = control.labels;
    // Down the page: the bend at y = 80 is nearer to the wide group of labels than the line at x = 300.
    const placed = {
      edge: { ...control, turned: true },
      points: [{ x: 0, y: 0 }, { x: 0, y: 80 }, { x: 300, y: 80 }, { x: 300, y: 300 }],
      labels: [{ label: group, box: { x: 80, y: 120, width: 200, height: 20 } }, { label: name, box: { x: 80, y: 145, width: 200, height: 20 } }],
    };
    const svg = connectionStyle.paint(placed, { measure: measurer, tokens: TOKENS, theme: TOKENS.themes.light, idPrefix: "t" });
    const tips = [...svg.matchAll(/class="vr-flow-node"[^>]*><path d="M([\d.]+),/g)].map((match) => Number(match[1]));
    expect(tips).toEqual([300, 300]);
  });
});

describe("flows with no connection between the same two ports", () => {
  const input = fixture("bare-flows-circuits");
  const nodes = input.product.projection.nodes;
  const port = (part: string, name: string) => `n${nodes.findIndex((node) => node.name === name && nodes[node.owner ?? -1]?.name === part)}`;
  const lanes = (edge: SceneEdge) => (edge.labels[0] as FlowLanesLabel).lanes;

  it("keeps one flow per line, in the order of the text, each going its own way (8.2.3.16 flow)", () => {
    const { edges } = buildScene(input, registry);
    const water = edges.filter((edge) => edge.source === port("boiler", "water"));
    expect(water).toHaveLength(1);
    expect(lanes(water[0]).map((lane) => [text(lane.line), lane.direction])).toEqual([["Water", "forward"], ["Water", "reverse"]]);
    const control = edges.find((edge) => edge.source === port("thermostat", "control"))!;
    expect(lanes(control).map((lane) => [text(lane.line), lane.direction, lane.edge.style])).toEqual([
      ["newSetpoint of Command", "forward", FLOW_STYLE],
      ["Command", "forward", SUCCESSION_FLOW_STYLE],
      ["Reading", "reverse", FLOW_STYLE],
    ]);
  });

  it("draws parallel lines that end on their ports, a filled head where each flow goes", async () => {
    for (const orientation of ["horizontal", "vertical"] as const) {
      const { svg, layout } = await renderView(input, { registry, measure: measurer, theme: "light", orientation });
      const boxes = new Map<string, { x: number; y: number; width: number; height: number }>();
      const visit = (list: typeof layout.nodes) => list.forEach((node) => { node.ports.forEach((placed) => boxes.set(placed.port.id, placed.box)); visit(node.children); });
      visit(layout.nodes);
      // The stroke of a tip meets the outer side of the border, not the line in its middle.
      const tipSlack = (TOKENS.stroke.edge + TOKENS.stroke.usage) / 2 + 0.02;
      const touches = (id: string, x: number, y: number, slack = 0.5) => {
        const box = boxes.get(id)!;
        return x >= box.x - slack && x <= box.x + box.width + slack && y >= box.y - slack && y <= box.y + box.height + slack;
      };
      const starts = new Set<string>();
      for (const [source, target] of [["thermostat", "boiler"], ["boiler", "thermostat"]].map(([a, b]) => [port(a, "control"), port(b, "control")])) {
        const groups = [...svg.matchAll(new RegExp(`data-source="${source}" data-target="${target}"><path d="M([\\d.]+),([\\d.]+)[^>]*/><path d="M([\\d.]+),([\\d.]+)`, "g"))];
        expect(groups, orientation).toHaveLength(source === port("thermostat", "control") ? 2 : 1);
        for (const [, x, y, tipX, tipY] of groups) {
          expect(touches(source, Number(x), Number(y)), orientation).toBe(true);
          expect(touches(target, Number(tipX), Number(tipY), tipSlack), orientation).toBe(true);
          starts.add(orientation === "horizontal" ? y : x);
        }
      }
      expect(starts.size, orientation).toBe(3);
    }
  });
});
