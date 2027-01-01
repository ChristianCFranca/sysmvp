import { existsSync, readFileSync, writeFileSync } from "node:fs";
import path from "node:path";
import { describe, expect, it } from "vitest";
import { buildScene, createDefaultRegistry, renderView, type SceneNode } from "../src/index.ts";
import { walkNodes } from "../src/scene.ts";
import { STATE_SHAPES, transitionLabel } from "../src/kinds/state-transition.ts";
import { fixture, GOLDEN_DIR, measurer } from "./support.ts";

const registry = createDefaultRegistry();
const text = (line: { text: string }[]) => line.map((part) => part.text).join("");
const named = (nodes: SceneNode[], name: string) => [...walkNodes(nodes)].find((node) => node.header.some((line) => text(line) === name));

describe("state transition view", () => {
  const input = fixture("states-washer-cycle");
  const scene = buildScene(input, registry);
  const all = [...walkNodes(scene.nodes)];

  it("draws the machine as a state definition holding its states", () => {
    expect(scene.nodes).toHaveLength(1);
    const machine = scene.nodes[0];
    expect(machine.shape).toBe(STATE_SHAPES.stateDefinition);
    expect(text(machine.header[0])).toBe("«state def»");
    // The attribute the guard reads stays a feature line; transitions and successions do not.
    expect(machine.compartments.map((compartment) => compartment.title)).toEqual(["attributes", "state transition"]);
    expect(machine.compartments[0].lines.map(text)).toEqual(["doorClosed : Boolean"]);
  });

  it("draws pseudostates for each initial succession and for done", () => {
    expect(all.filter((node) => node.shape === STATE_SHAPES.initial)).toHaveLength(2);
    expect(all.filter((node) => node.shape === STATE_SHAPES.final)).toHaveLength(1);
    // No succession, transition or state action is drawn as a box; only the initial
    // pseudostate stands for its `entry; then s;` succession.
    const product = input.product.projection.nodes;
    for (const node of all.filter((candidate) => candidate.shape !== STATE_SHAPES.initial)) {
      const metaclass = product[node.ref!.node!].metaclass;
      expect(["SuccessionAsUsage", "TransitionUsage", "ActionUsage", "PerformActionUsage"]).not.toContain(metaclass);
    }
  });

  it("lists entry, do and exit actions in one compartment, in that order", () => {
    const running = named(scene.nodes, "running")!;
    expect(running.compartments.map(({ title }) => title)).toEqual([undefined, "state transition"]);
    expect(running.compartments[0].lines.map(text)).toEqual(["entry lockDoor : LockDoor", "do agitate : Agitate", "exit unlockDoor : UnlockDoor"]);
    // A nested machine: its own initial pseudostate and states.
    expect(running.children.map((child) => child.shape)).toEqual([STATE_SHAPES.initial, STATE_SHAPES.state, STATE_SHAPES.state]);
  });

  it("marks a parallel state and keeps its substates as children", () => {
    const monitoring = named(scene.nodes, "monitoring")!;
    expect(monitoring.shape).toBe(STATE_SHAPES.state);
    expect(monitoring.header.map(text)).toEqual(["«state»", "monitoring", "«parallel»"]);
    expect(monitoring.children).toHaveLength(2);
    expect(named(scene.nodes, "running")!.header.map(text)).not.toContain("«parallel»");
  });

  it("draws each transition once, labelled trigger [guard] / effect", () => {
    const transitions = input.product.projection.kind === "state-transition-view" ? input.product.projection.scene.transitions : [];
    expect(scene.edges).toHaveLength(transitions.length);
    expect(scene.edges.every((edge) => edge.style === "transition")).toBe(true);
    const labels = scene.edges.map((edge) => edge.labels.map((label) => text(label.line)).join(""));
    expect(labels).toContain("Start [doorClosed] / beep");
    expect(labels).toContain("WaterFull");
    expect(labels).toContain("Fault");
    // The initial transitions have no label.
    expect(labels.filter((label) => label === "")).toHaveLength(2);
    // Navigation goes to the transition usage.
    const product = input.product.projection.nodes;
    const start = scene.edges[labels.indexOf("Start [doorClosed] / beep")];
    expect(product[start.ref!.node!].metaclass).toBe("TransitionUsage");
    expect(product[start.ref!.node!].name).toBe("startCycle");
  });

  it("says unsettled transition parts in words", () => {
    const base = { id: "t", label: null, source: 0, target: 1, provenance: "authored" as const, navigation: 0 };
    expect(text(transitionLabel({ ...base, trigger: { status: "unresolved" }, guard: { status: "absent" }, effect: { status: "ambiguous" } }))).toBe(
      "(unresolved trigger) / (ambiguous effect)",
    );
    expect(text(transitionLabel({ ...base, trigger: { status: "absent" }, guard: { status: "supported", label: "x > 0", navigation: 0 }, effect: { status: "absent" } }))).toBe("[x > 0]");
  });

  // Table 17 (State with Graphical Compartment, parallel states) and 8.2.3.18 draw the substates
  // of a parallel state as boxes alone: the only dashed box there is a reference to a state.
  it("draws nothing between the substates of a parallel state", async () => {
    const { svg } = await renderView(input, { registry, measure: measurer, theme: "light" });
    expect(svg).toContain(">«parallel»<");
    expect(svg).not.toContain("stroke-dasharray");
  });

  it("replaces the generic transition and succession edges of the webshop machine", () => {
    const webshop = buildScene(fixture("webshop-order-lifecycle"), registry);
    const transitions = fixture("webshop-order-lifecycle").product.projection;
    expect(transitions.kind).toBe("state-transition-view");
    if (transitions.kind !== "state-transition-view") return;
    expect(webshop.edges).toHaveLength(transitions.scene.transitions.length);
    expect(webshop.edges.some((edge) => edge.style === "succession")).toBe(false);
    expect([...walkNodes(webshop.nodes)].filter((node) => node.shape === STATE_SHAPES.initial)).toHaveLength(1);
    // The machine's empty `entry;` only starts the initial succession; it is not listed.
    expect(webshop.nodes[0].compartments).toEqual([]);
  });

  it("matches the reviewed dark golden", async () => {
    const { svg } = await renderView(input, { registry, measure: measurer, theme: "dark" });
    const golden = path.join(GOLDEN_DIR, "states-washer-cycle.dark.svg");
    if (process.env.UPDATE_GOLDENS === "1" || !existsSync(golden)) {
      if (process.env.CI === "true") throw new Error(`missing golden ${golden}`);
      writeFileSync(golden, svg);
    }
    expect(svg).toBe(readFileSync(golden, "utf8"));
  });
});
