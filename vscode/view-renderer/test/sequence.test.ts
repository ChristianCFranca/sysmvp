import { existsSync, readFileSync, writeFileSync } from "node:fs";
import path from "node:path";
import { describe, expect, it } from "vitest";
import { buildSequence, drawSequence, layoutSequence, THEMES, TOKENS, type SequenceModel, type SequenceOptions } from "../src/index.ts";
import { labelSpan } from "../src/sequence/layout.ts";
import { fixture, GOLDEN_DIR, measurer } from "./support.ts";

const SEQUENCE_FIXTURES = ["alarm-call", "readings-in-any-order", "crossing-messages", "use-case-ports", "twelve-lifelines", "phases", "contradiction"];
/** Fixtures whose dark rendering is also pinned. */
const DARK_GOLDENS = new Set(["use-case-ports", "contradiction"]);
const sequence = (name: string) => buildSequence(fixture(`sequence/${name}`));
const layout = (model: SequenceModel, view?: SequenceOptions) => layoutSequence(model, measurer, TOKENS, view);
const draw = (name: string, theme: "light" | "dark" = "light", view?: SequenceOptions) => drawSequence(sequence(name), { measure: measurer, theme, view }).svg;
const count = (svg: string, part: string) => svg.split(part).length - 1;
const named = (model: SequenceModel, view?: SequenceOptions) => [...layout(model, view).names.keys()].map((event) => model.events[event].name);

describe("Sequence View (9.2.20.2.7)", () => {
  it("gives the parts and their ports a lifeline each, with the keyword they are declared with", () => {
    const model = sequence("use-case-ports");
    expect(model.lifelines.map(({ keyword, name, owner }) => [keyword, name, owner])).toEqual([
      ["subject", "station", null],
      ["port", "plug", 0],
      ["port", "network", 0],
      ["actor", "driver", null],
      ["actor", "car", null],
      ["actor", "operator", null],
    ]);
    expect(layout(model).heads.map(({ lifeline, ports }) => [lifeline, ports])).toEqual([[0, [1, 2]], [3, []], [4, []], [5, []]]);
  });

  it("puts both ends of a message at one height, and slants two that cross in transit", () => {
    const model = sequence("crossing-messages");
    const { shapes, rows, rowOf } = layout(model);
    const slanted = model.messages.filter((_, index) => shapes[index] === "slanted");
    expect(slanted.map(({ name }) => name)).toEqual(["resumeCommand", "alarm"]);
    for (const { ends: [source, target] } of slanted) expect(rows[rowOf[target]!]).toBeGreaterThan(rows[rowOf[source]!]);
  });

  it("says which part of the order the model leaves open", () => {
    const open = draw("readings-in-any-order");
    expect([count(open, "vr-order-set"), count(open, "vr-order-open"), count(open, "vr-order-brace")]).toEqual([1, 2, 1]);
    expect(open).toContain(">any</tspan>");
    const set = draw("alarm-call");
    expect([count(set, "vr-order-set"), count(set, "vr-order-open"), count(set, "vr-order-brace")]).toEqual([2, 0, 0]);
  });

  it("names only the events whose name tells something, or all of them on request", () => {
    expect(named(sequence("alarm-call"))).toEqual([]);
    expect(named(sequence("alarm-call"), { names: "all" })).toEqual(["smokeFound", "smokeNoted", "callOrdered", "orderTaken", "callPlaced", "callAnswered"]);
    expect(named(sequence("use-case-ports"))).toEqual(expect.arrayContaining(["readingSent [0..*]", "readingStored [0..*]"]));
  });

  it("draws a contradiction whole, and marks the statement that closes it", () => {
    const model = sequence("contradiction");
    const svg = draw("contradiction");
    expect(count(svg, "vr-message")).toBe(model.messages.length);
    expect(count(svg, "vr-succession vr-contradicted")).toBe(1);
    expect(svg).toMatch(/class="vr-edge vr-succession vr-contradicted" data-declared="\d+"/);
    expect(model.frame.warnings.map((line) => line.map(({ text }) => text).join(""))).toEqual(["The order contradicts itself: tractionReleased → closeOrdered → closedNoted → tractionReleased."]);
  });

  it("puts every phase around its own messages, one under the other", () => {
    const model = sequence("phases");
    const { bars, rows } = layout(model);
    expect(bars.map(({ phase }) => model.phases[phase].name)).toEqual(["finalPoll", "automaticSequence", "ignition", "firstStageFlight", "stageSeparation", "orbitInjection"]);
    bars.slice(1).forEach((bar, index) => expect(bar.top).toBeGreaterThan(bars[index].bottom));
    model.rows.forEach((row, index) => {
      const bar = bars.find(({ phase }) => phase === row.phase)!;
      expect(rows[index]).toBeGreaterThan(bar.top + TOKENS.sequence.phaseTitleH);
      expect(rows[index]).toBeLessThan(bar.bottom);
    });
  });

  it("keeps labels, names and boxes off each other", () => {
    for (const name of SEQUENCE_FIXTURES) {
      for (const names of ["telling", "all"] as const) {
        const model = sequence(name);
        const placed = layout(model, { names });
        placed.heads.slice(1).forEach((head, index) => {
          const before = placed.heads[index];
          const end = placed.lanes[before.ports[before.ports.length - 1] ?? before.lifeline] + before.right;
          expect(placed.lanes[head.lifeline] - head.left, `${name} ${model.lifelines[head.lifeline].name}`).toBeGreaterThan(end);
        });
        model.messages.forEach((message, index) => {
          if (placed.shapes[index] === "loop") return;
          const { left, right } = labelSpan(model, placed.lanes, TOKENS, message, placed.labels[index]);
          const ends = message.ends.map((event) => placed.lanes[model.events[event].lifeline]);
          expect(left, `${name} ${message.name}`).toBeGreaterThan(Math.min(...ends));
          expect(right, `${name} ${message.name}`).toBeLessThan(Math.max(...ends));
        });
        expect(placed.width).toBeGreaterThan(Math.max(...placed.lanes));
      }
    }
  });

  it("opens the declaration of what it draws", () => {
    const model = sequence("phases");
    const svg = draw("phases");
    for (const { node } of [...model.lifelines, ...model.messages, ...model.phases]) expect(svg).toContain(`data-node="${node}"`);
  });

  it("changes only colours between themes, and writes only finite numbers", () => {
    const strip = (svg: string) => svg.replace(/#[0-9A-Fa-f]{6}|data-theme="\w+"/g, "");
    for (const name of SEQUENCE_FIXTURES) {
      expect(strip(draw(name, "dark")), name).toBe(strip(draw(name, "light")));
      expect(draw(name), name).not.toMatch(/NaN|Infinity|undefined/);
    }
  });

  it("says so when the exposed elements have no lifeline", () => {
    const empty = { ...sequence("alarm-call"), lifelines: [], events: [], messages: [], successions: [], rows: [] };
    expect(drawSequence(empty, { measure: measurer, theme: "light" }).svg).toContain("No part or port with a lifeline");
  });

  it("matches the reviewed goldens", () => {
    for (const name of SEQUENCE_FIXTURES) {
      for (const theme of THEMES) {
        if (theme === "dark" && !DARK_GOLDENS.has(name)) continue;
        const svg = draw(name, theme);
        const golden = path.join(GOLDEN_DIR, `sequence-${name}.${theme}.svg`);
        if (process.env.UPDATE_GOLDENS === "1" || !existsSync(golden)) {
          if (process.env.CI === "true") throw new Error(`missing golden ${golden}`);
          writeFileSync(golden, svg);
        }
        expect(svg, `${name} ${theme}`).toBe(readFileSync(golden, "utf8"));
      }
    }
  });
});
