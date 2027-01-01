// The Action Flow View module (src/kinds/action-flow.ts): notation of 8.2.3.16-8.2.3.17 on the
// `action-flow-fulfilment` fixture (test/models/action-flow, clean in the OMG pilot) and on the
// webshop checkout pipeline.
import { describe, expect, it } from "vitest";
import { buildScene, createDefaultRegistry, renderView, type PlacedNode } from "../src/index.ts";
import { walkNodes, type Scene, type SceneNode, type TextLine } from "../src/scene.ts";
import { fixture, measurer } from "./support.ts";

const registry = createDefaultRegistry();
const text = (line: TextLine) => line.map((part) => part.text).join("");

function scene(name: string): Scene {
  return buildScene(fixture(name), registry);
}

/** The scene node drawing the product node named `name` (the first one, depth first). */
function byName(view: Scene, name: string, input = fixture("action-flow-fulfilment")): SceneNode {
  const nodes = input.product.projection.nodes;
  const found = [...walkNodes(view.nodes)].find((node) => node.ref?.node !== undefined && nodes[node.ref.node].name === name);
  if (!found) throw new Error(`no scene node for ${name}`);
  return found;
}

describe("action flow view", () => {
  it("draws start, done and the control nodes with their own shapes", () => {
    const view = scene("action-flow-fulfilment");
    const input = fixture("action-flow-fulfilment");
    const nodes = input.product.projection.nodes;
    const shapeOf = (metaclassOrName: string) =>
      [...walkNodes(view.nodes)]
        .filter((node) => node.ref?.node !== undefined)
        .filter((node) => nodes[node.ref!.node!].metaclass === metaclassOrName || nodes[node.ref!.node!].name === metaclassOrName)
        .map((node) => node.shape);
    expect(shapeOf("start")).toEqual(["af-start"]);
    expect(shapeOf("done")).toEqual(["af-done"]);
    expect(shapeOf("ForkNode")).toEqual(["af-bar"]);
    expect(shapeOf("JoinNode")).toEqual(["af-bar"]);
    expect(shapeOf("DecisionNode")).toEqual(["af-diamond"]);
    expect(shapeOf("MergeNode")).toEqual(["af-diamond"]);
    // Control nodes carry no visible text; a named one keeps its name for the hover title.
    expect(byName(view, "route").header.map(text)).toEqual(["route"]);
    expect(byName(view, "start").header).toEqual([]);
  });

  it("names each action node by what it is", () => {
    const view = scene("action-flow-fulfilment");
    expect(byName(view, "FulfilOrder").header.map(text)).toEqual(["«action def»", "FulfilOrder"]);
    expect(byName(view, "check").header.map(text)).toEqual(["«action»", "check"]);
    expect(byName(view, "express").header.map(text)).toEqual(["«perform action»", "express : Ship"]);
    const accept = [...walkNodes(view.nodes)].find((node) => node.shape === "af-accept");
    expect(accept?.header.map(text)).toEqual(["«accept action»", "orderPlaced : Order"]);
  });

  it("puts parameters on the action's border: in left, out right", () => {
    const view = scene("action-flow-fulfilment");
    const pins = (name: string) =>
      byName(view, name)
        .ports.filter((port) => port.shape === "af-pin")
        .map((port) => [text(port.label ?? []), port.side]);
    expect(pins("check")).toEqual([
      ["approved : Order", "east"],
      ["order : Order", "west"],
    ]);
    expect(pins("FulfilOrder")).toEqual([
      ["invoice : Invoice", "east"],
      ["order : Order", "west"],
    ]);
    // A parameter is a pin, not also a compartment line; other features stay in compartments.
    const lines = byName(view, "FulfilOrder").compartments.flatMap((compartment) => compartment.lines.map(text));
    expect(lines).toEqual(["isExpress : Boolean", "ref customer : Customer"]);
  });

  it("draws successions with guards, flows between pins and bindings", () => {
    const view = scene("action-flow-fulfilment");
    const count = (style: string) => view.edges.filter((edge) => edge.style === style).length;
    expect(count("af-succession")).toBe(13);
    expect(count("af-flow")).toBe(2);
    expect(count("binding")).toBe(3);
    const guards = view.edges.flatMap((edge) => edge.labels.map((label) => text(label.line)));
    expect(guards.filter((label) => label !== "=").sort()).toEqual(["[isExpress]", "else"]);
    const pinIds = new Set([...walkNodes(view.nodes)].flatMap((node) => node.ports.map((port) => port.id)));
    for (const edge of view.edges.filter((edge) => edge.style === "af-flow" || edge.style === "binding")) {
      expect(pinIds.has(edge.source) && pinIds.has(edge.target), edge.id).toBe(true);
    }
    // A succession between actions meets each at its control point, the same for every action;
    // a join takes each incoming branch at a port of its own along the bar.
    const check = byName(view, "check");
    const join = byName(view, "joinWork");
    expect(view.edges.some((edge) => edge.style === "af-succession" && edge.source === `${check.id}:out` && edge.target.startsWith(`${join.id}:in:`))).toBe(true);
  });

  it("keeps the webshop pipeline's results as pins and its successions dashed and straight", async () => {
    const input = fixture("webshop-checkout-pipeline");
    const view = buildScene(input, registry);
    expect(view.edges.map((edge) => edge.style)).toEqual(Array(4).fill("af-succession"));
    const ports = byName(view, "validateCart", input).ports.map((port) => [port.shape, port.side, text(port.label ?? [])]);
    expect(ports).toEqual([
      ["af-control", "east", ""],
      ["af-pin", "east", "cartValid : Boolean"],
      ["af-control", "west", ""],
    ]);
    const { layout } = await renderView(input, { registry, measure: measurer, theme: "light" });
    for (const edge of layout.edges) {
      const ys = new Set(edge.points.map((point) => point.y));
      expect(ys.size, edge.edge.id).toBe(1);
    }
  });

  it("lays every pin on its action's border and changes only colours between themes", async () => {
    const light = await renderView(fixture("action-flow-fulfilment"), { registry, measure: measurer, theme: "light" });
    const dark = await renderView(fixture("action-flow-fulfilment"), { registry, measure: measurer, theme: "dark" });
    const walk = (node: PlacedNode): PlacedNode[] => [node, ...node.children.flatMap(walk)];
    const placed = light.layout.nodes.flatMap(walk);
    expect(placed.flatMap((node) => node.ports).filter((port) => port.port.shape === "af-pin")).toHaveLength(8);
    for (const owner of placed) {
      for (const port of owner.ports) {
        const cx = port.box.x + port.box.width / 2;
        const cy = port.box.y + port.box.height / 2;
        const onVertical = Math.min(Math.abs(cx - owner.box.x), Math.abs(cx - owner.box.x - owner.box.width)) <= port.box.width;
        const onHorizontal = Math.min(Math.abs(cy - owner.box.y), Math.abs(cy - owner.box.y - owner.box.height)) <= port.box.height;
        expect(onVertical || onHorizontal, port.port.id).toBe(true);
      }
    }
    const strip = (svg: string) => svg.replace(/#[0-9A-Fa-f]{6}|rgba\([^)]*\)|data-theme="\w+"/g, "");
    expect(strip(dark.svg)).toBe(strip(light.svg));
  });

  it("cuts an action into equal rows: successions in the top row, parameters below", async () => {
    const input = fixture("action-flow-fulfilment");
    const { layout } = await renderView(input, { registry, measure: measurer, theme: "light" });
    const walk = (node: PlacedNode): PlacedNode[] => [node, ...node.children.flatMap(walk)];
    const placed = layout.nodes.flatMap(walk);
    const names = input.product.projection.nodes;
    const named = (name: string) => placed.find((node) => node.node.ref?.node !== undefined && names[node.node.ref.node].name === name)!;
    const centreY = (box: { y: number; height: number }) => box.y + box.height / 2;
    // `check` has one in and one out parameter: two rows; `notify` has none: one row.
    for (const [name, rows] of [["check", 2], ["bill", 2], ["express", 2], ["notify", 1]] as const) {
      const action = named(name);
      const row = action.box.height / rows;
      expect(action.box.height, name).toBeGreaterThanOrEqual(rows * 34);
      for (const port of action.ports) {
        const expected = port.port.shape === "af-control" ? 0.5 : 1.5;
        expect(centreY(port.box) - action.box.y, port.port.id).toBeCloseTo(expected * row, 0);
      }
    }
    // Decisions, merges and done meet successions at their centre: the chain after `route`
    // runs level with the actions' control rows.
    const route = named("route");
    const express = named("express");
    const controlY = (node: PlacedNode) => centreY(node.ports.find((port) => port.port.id.endsWith(":in"))!.box);
    expect(centreY(route.box)).toBeCloseTo(controlY(express), 0);
    for (const name of ["rejoin", "notify", "done"]) expect(controlY(named(name)), name).toBeCloseTo(controlY(express), 0);
    // A fork takes its incoming succession at the centre of the bar, level with the start,
    // the accept action and its control line; its branches leave from evenly spaced points.
    const fork = placed.find((node) => node.node.shape === "af-bar" && node.ports.some((port) => port.port.id.endsWith(":in")))!;
    const accept = placed.find((node) => node.node.shape === "af-accept")!;
    expect(centreY(fork.box)).toBeCloseTo(controlY(accept), 0);
    expect(controlY(named("start"))).toBeCloseTo(controlY(accept), 0);
    const branches = fork.ports.filter((port) => port.port.id.includes(":out:")).map((port) => centreY(port.box) - fork.box.y);
    expect(branches).toHaveLength(2);
    expect(branches[0]).toBeCloseTo(fork.box.height / 4, 0);
    expect(branches[1]).toBeCloseTo((3 * fork.box.height) / 4, 0);
  });

  // A use case, any other case and a calculation are actions whose box holds an action flow
  // (SysML 8.2.3.19, 8.2.3.23 to 8.2.3.25; Annex A, Figure 67).
  describe("of a case or a calculation", () => {
    /** The successions of a view, each `from -> to`, by the names of the boxes they join. */
    const order = (fixtureName: string): string[] => {
      const input = fixture(fixtureName);
      const view = buildScene(input, registry);
      const nodes = input.product.projection.nodes;
      const names = new Map<string, string>();
      for (const node of walkNodes(view.nodes)) {
        const name = node.ref?.node === undefined ? undefined : (nodes[node.ref.node].name ?? nodes[node.ref.node].metaclass);
        names.set(node.id, name ?? "?");
        for (const port of node.ports) names.set(port.id, name ?? "?");
      }
      return view.edges.filter((edge) => edge.style === "af-succession").map((edge) => `${names.get(edge.source)} -> ${names.get(edge.target)}`).sort();
    };
    const steps = (...names: string[]) => names.slice(1).map((name, index) => `${names[index]} -> ${name}`);

    it.each([
      ["case-flows-use-case", "use case def", "CrossRiver", [...steps("start", "board", "sail", "payFare", "done"), ...steps("start", "castOff", "moor", "done")]],
      ["case-flows-use-case-actions", "use case", "evacuate", [...steps("start", "split", "soundAlarm", "gather", "headCount", "done"), ...steps("split", "lowerBoats", "gather")]],
      ["case-flows-case", "case def", "Inquiry", steps("start", "interview", "done")],
      ["case-flows-analysis", "analysis def", "StabilityAnalysis", steps("start", "heel", "compare", "done")],
      ["case-flows-verification", "verification def", "StabilityTest", steps("start", "tilt", "measure", "done")],
      ["case-flows-calculation", "calc def", "FuelUse", []],
      ["case-flows-step-of-action", "action def", "Season", [...steps("start", "crossing", "done"), ...steps("start", "board", "sail", "payFare", "done"), ...steps("start", "castOff", "moor", "done")]],
    ])("%s: a %s holds its steps in order", (name, keyword, root, successions) => {
      const view = scene(name);
      expect(view.nodes.map((node) => node.header.map(text))).toEqual([[`«${keyword}»`, root]]);
      expect(view.nodes[0].children.length).toBeGreaterThan(0);
      expect(order(name)).toEqual([...successions].sort());
      // `start` and `done`, which a use case redefines, are the circle and the bullseye.
      const nodes = fixture(name).product.projection.nodes;
      for (const node of walkNodes(view.nodes)) {
        const named = nodes[node.ref!.node!].name;
        if (named === "start" || named === "done") expect(node.shape).toBe(`af-${named}`);
      }
    });

    it("names an included use case, by its own name or by the one it includes", () => {
      const input = fixture("case-flows-use-case");
      const view = scene("case-flows-use-case");
      expect(byName(view, "board", input).header.map(text)).toEqual(["«include use case»", "board : Board"]);
      expect(byName(view, "sail", input).header.map(text)).toEqual(["«use case»", "sail"]);
      expect(byName(view, "payFare", input).header.map(text)).toEqual(["«include use case»", "payFare"]);
    });

    it("keeps the actors and what each is bound to in a compartment, without a line", () => {
      const view = scene("case-flows-use-case");
      const board = byName(view, "board", fixture("case-flows-use-case"));
      expect(board.compartments.map((compartment) => [compartment.title, compartment.lines.map(text)])).toEqual([
        ["subject", ["ferry"]],
        ["actors", [":>> traveller = CrossRiver::traveller"]],
      ]);
      expect(view.edges.filter((edge) => edge.style === "binding")).toEqual([]);
    });

    it("draws a result as an out parameter, which a binding reaches", () => {
      const input = fixture("case-flows-calculation");
      const view = scene("case-flows-calculation");
      const pins = (name: string) => byName(view, name, input).ports.filter((port) => port.shape === "af-pin").map((port) => [text(port.label ?? []), port.side]);
      expect(pins("FuelUse")).toEqual([["litres : Real", "east"], ["distance : Real", "west"]]);
      expect(pins("scale")).toEqual([["burnt : Real", "east"], ["length : Real", "west"]]);
      const pinIds = new Set([...walkNodes(view.nodes)].flatMap((node) => node.ports.map((port) => port.id)));
      const bindings = view.edges.filter((edge) => edge.style === "binding");
      expect(bindings).toHaveLength(2);
      for (const edge of bindings) expect(pinIds.has(edge.source) && pinIds.has(edge.target), edge.id).toBe(true);
    });
  });

  describe("details, expressions, flow labels, self-loops and pins", () => {
    it("renders inout cross-hierarchy bindings without crashing in either orientation", async () => {
      const input = fixture("action-flow-details");
      for (const orientation of ["horizontal", "vertical"] as const) {
        const { layout, scene: built, svg } = await renderView(input, { registry, measure: measurer, theme: "light", orientation });
        expect(svg, orientation).not.toMatch(/NaN|Infinity|undefined/);
        expect(layout.edges, orientation).toHaveLength(built.edges.length);
      }
    });

    it("labels flows with their payload type (8.2.3.16 flow-label)", () => {
      const view = scene("action-flow-details");
      const labels = (style: string) =>
        view.edges
          .filter((edge) => edge.style === style)
          .map((edge) => edge.labels.map((label) => text(label.line)).join(""));
      expect(labels("af-flow").sort()).toEqual(["", "Payload", "named of Payload"]);
      expect(labels("af-succession-flow")).toEqual(["sf of Payload"]);
    });

    it("shows full send and assign expressions from actionText (8.2.3.17)", () => {
      const fulfilment = scene("action-flow-fulfilment");
      const send = [...walkNodes(fulfilment.nodes)].find((node) => node.shape === "af-send");
      expect(send?.header.map(text)).toEqual(["«send action»", "notify", "invoice to customer"]);

      const view = scene("action-flow-details");
      const sends = [...walkNodes(view.nodes)]
        .filter((node) => node.shape === "af-send")
        .map((node) => node.header.map(text));
      expect(sends).toEqual([
        ["«send action»", "prepare.cmd to target"],
        ["«send action»", "prepare.cmd via tx"],
        ["«send action»", "prepare.cmd via tx to target"],
      ]);
      const assigns = [...walkNodes(view.nodes)]
        .filter((node) => node.header[0] && text(node.header[0]) === "«assign»")
        .map((node) => node.header.map(text));
      expect(assigns).toEqual([
        ["«assign»", "count := count + 1"],
        ["«assign»", "box.temp := 37.5"],
      ]);
    });

    it("keeps explicit self-loop successions between an action's out and in control ports", async () => {
      const input = fixture("action-flow-details");
      const view = buildScene(input, registry);
      const retry = byName(view, "retry", input);
      const selfLoops = view.edges.filter((edge) => edge.style === "af-succession" && edge.source === `${retry.id}:out` && edge.target === `${retry.id}:in`);
      expect(selfLoops).toHaveLength(1);

      const { layout } = await renderView(input, { registry, measure: measurer, theme: "light" });
      const placedLoop = layout.edges.find((edge) => edge.edge.id === selfLoops[0].id);
      expect(placedLoop?.points.length).toBeGreaterThanOrEqual(2);
    });

    it("shows pin multiplicity, literal defaults and implied :>> redefinitions (8.2.3.17, Table 5)", () => {
      const input = fixture("action-flow-details");
      const view = scene("action-flow-details");
      const pins = byName(view, "Pipeline", input)
        .ports.filter((port) => port.shape === "af-pin")
        .map((port) => text(port.label ?? []));
      expect(pins).toContain(":>> input");
      expect(pins).toContain("items : Payload [0..*]");
      expect(pins).toContain("retries : Integer default = 1");
    });

    it("breaks a long expression into lines and never drops its end: the receiver, the port (8.2.3.17)", () => {
      const nodes = [...walkNodes(scene("action-flow-long-expressions").nodes)];
      const expressions = nodes
        .filter((node) => node.shape === "af-send" || node.shape === "af-accept" || (node.header[0] && text(node.header[0]) === "«assign»"))
        .map((node) => node.header.map(text).filter((line) => !/^«.*»$|^(sendReading|relay|await)$/.test(line)));
      expect(expressions).toEqual([
        ["new Reading(temperature = measuredTemperature,", "pressure = 1.0, humidity = 0.5) to groundStation"],
        ["new Reading(measuredTemperature, 1.0, 0.5) via", "downlinkOfTheGroundStation to groundStation"],
        ["confirmationOfTheReading : Receipt via", "downlinkOfTheGroundStation"],
        ["average := (measuredTemperature +", "measuredTemperature + average) / 3.0"],
      ]);
    });

    it("breaks a long entry, do and exit action of a state the same way (8.2.3.18)", () => {
      const reporting = [...walkNodes(scene("action-flow-long-subactions").nodes)].find((node) => node.header.some((line) => text(line) === "Reporting"));
      const lines = reporting?.compartments.flatMap((compartment) => compartment.lines.map(text)) ?? [];
      expect(lines.slice(0, 5)).toEqual([
        "entry assign average := (average + average + average +",
        "  average + average) / 5.0",
        "do action report send new Reading(temperature = average, pressure =",
        "  1.0, humidity = 0.5) to groundStation",
        "exit send new Reading(average, 1.0, 0.5) to groundStation",
      ]);
    });

    it("tells the type of a flow from its payload, named or not (8.2.3.16 flow-label)", () => {
      const labels = (style: string) =>
        scene("action-flow-flow-labels")
          .edges.filter((edge) => edge.style === style)
          .map((edge) => edge.labels.map((label) => text(label.line)).join(""))
          .sort();
      expect(labels("af-flow")).toEqual([": Transfer", ": Transfer of Payload", "Payload", "typed1 : Transfer", "typed2 : Transfer of Payload"]);
      expect(labels("af-succession-flow")).toEqual([": Transfer"]);
    });
  });
});
