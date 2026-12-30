import { existsSync, readFileSync, writeFileSync } from "node:fs";
import path from "node:path";
import { describe, expect, it } from "vitest";
import { buildSequence, DEFAULT_SEQUENCE_OPTIONS, drawSequence, focusSequence, layoutSequence, orderOf, THEMES, TOKENS, type SequenceModel, type SequenceOptions, unorderedWithMessage } from "../src/index.ts";
import { labelSpan } from "../src/sequence/layout.ts";
import { fixture, GOLDEN_DIR, measurer } from "./support.ts";

const SEQUENCE_FIXTURES = ["alarm-call", "readings-in-any-order", "crossing-messages", "use-case-ports", "twelve-lifelines", "phases", "contradiction", "events-without-message", "free-event-between"];
/** Fixtures whose dark rendering is also pinned. */
const DARK_GOLDENS = new Set(["use-case-ports", "contradiction"]);
const ALL_NAMES: SequenceOptions = { ...DEFAULT_SEQUENCE_OPTIONS, names: "all" };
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

  // What the lines say is in sequence-order.test.ts, which reads the order back from them.
  it("makes a lifeline solid only where the model sets the order, with a line round what is free", () => {
    const lines = (name: string) => {
      const { straight, bypasses } = layout(sequence(name)).lines;
      return [straight.length, bypasses.length];
    };
    expect(lines("alarm-call")).toEqual([2, 0]);
    // The three readings are free, and the summary waits for all of them.
    expect(lines("readings-in-any-order")).toEqual([2, 1]);
    expect(count(draw("readings-in-any-order"), 'class="vr-order')).toBe(3);
  });

  it("names only the events whose name tells something, or all of them on request", () => {
    expect(named(sequence("alarm-call"))).toEqual([]);
    expect(named(sequence("alarm-call"), ALL_NAMES)).toEqual(["smokeFound", "smokeNoted", "callOrdered", "orderTaken", "callPlaced", "callAnswered"]);
    expect(named(sequence("use-case-ports"))).toEqual(expect.arrayContaining(["readingSent [0..*]", "readingStored [0..*]"]));
  });

  it("draws an event that no message reaches, with its name and in its place", () => {
    const model = sequence("events-without-message");
    const { rows, rowOf, names } = layout(model);
    const alone = model.events.flatMap((event, index) => model.messages.some(({ ends }) => ends.includes(index)) ? [] : [index]);
    // Of what the desk has from its definition, the interaction orders `openedForTheDay` and says
    // nothing of `countVisitors`. `event closingBell;` has only the name of what it stands for.
    expect(alone.map((event) => [model.events[event].name, model.events[event].performed]).sort()).toEqual([["bookChosen", false], ["closingBell", false], ["openedForTheDay", false], ["returnPlanned", false], ["stampBook", true]]);
    for (const event of alone) expect(names.has(event)).toBe(true);
    const height = (name: string) => rows[rowOf[model.events.findIndex((event) => event.name === name)]!];
    const down = ["openedForTheDay", "requestTaken", "stampBook", "bookHanded", "closingBell"].map(height);
    expect(down).toEqual([...down].sort((a, b) => a - b));
    expect(new Set(down).size).toBe(down.length);
  });

  it("draws a contradiction whole, and marks the statement that closes it", () => {
    const model = sequence("contradiction");
    const svg = draw("contradiction");
    expect(count(svg, "vr-message-label")).toBe(model.messages.length);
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
        const placed = layout(model, { ...DEFAULT_SEQUENCE_OPTIONS, names });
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

  it("closes a phase to one bar and keeps only the lifelines that what is open uses", () => {
    const model = sequence("phases");
    const closed = model.phases.filter(({ name }) => name !== "ignition").map(({ key }) => key);
    const focused = focusSequence(model, { closed, isolated: null });
    expect(focused.lifelines.map(({ name }) => name)).toEqual(["launchDirector", "groundSequencer", "umbilicals", "flightComputer", "inertialUnit", "firstStage", "telemetry", "trackingStation"]);
    expect(focused.messages).toHaveLength(11);
    const bars = layout(focused).bars.map(({ phase }) => focused.phases[phase]);
    expect(bars.map(({ name, closed: held }) => [name, held && [held.messages, held.lifelines]])).toEqual([
      ["finalPoll", [9, 6]],
      ["automaticSequence", [14, 8]],
      ["ignition", null],
      ["firstStageFlight", [11, 7]],
      ["stageSeparation", [9, 7]],
      ["orbitInjection", [9, 8]],
    ]);
    // One row for each closed phase, and what the model orders stays so.
    expect(focused.rows).toHaveLength(11 + 5);
    expect(focused.phases.map(({ name, follows }) => [name, follows.map((phase) => focused.phases[phase].name)])).toEqual([
      ["ignition", ["automaticSequence"]],
      ["finalPoll", []],
      ["automaticSequence", ["finalPoll"]],
      ["firstStageFlight", ["ignition"]],
      ["stageSeparation", ["firstStageFlight"]],
      ["orbitInjection", ["stageSeparation"]],
    ]);

    const none = focusSequence(model, { closed: model.phases.map(({ key }) => key), isolated: null });
    expect([none.lifelines.length, none.messages.length, none.rows.length]).toEqual([16, 0, 6]);
  });

  it("isolates a lifeline with its ports and the order between what stays", () => {
    const model = sequence("use-case-ports");
    const isolate = (name: string) => focusSequence(model, { closed: [], isolated: model.lifelines.find((lifeline) => lifeline.name === name)!.key });
    expect(isolate("station").messages.map(({ name }) => name)).toEqual(model.messages.map(({ name }) => name));
    const port = isolate("network");
    expect(port.messages.map(({ name }) => name)).toEqual(["request", "approval", "meter"]);
    // The part stays with its port, since the port is on its box.
    expect(port.lifelines.map(({ name, owner }) => [name, owner])).toEqual([["station", null], ["network", 0], ["operator", null]]);
    // Other messages stood between these, and each still comes after the one above it.
    const order = orderOf(port);
    port.messages.slice(1).forEach(({ ends }, index) => expect(order.precedes(port.messages[index].ends[1], ends[0])).toBe(true));

    const readings = sequence("readings-in-any-order");
    const sensor = readings.lifelines[readings.events[readings.messages[2].ends[0]].lifeline];
    expect(focusSequence(readings, { closed: [], isolated: sensor.key }).events.map(({ follows }) => follows)).toEqual([[], [0]]);
  });

  it("changes nothing for a phase or a lifeline the view does not have", () => {
    const model = sequence("alarm-call");
    expect(focusSequence(model, { closed: ["elsewhere"], isolated: "elsewhere" })).toBe(model);
  });

  it("tells what the model sets no order with", () => {
    const model = sequence("crossing-messages");
    const about = (name: string) => unorderedWithMessage(model, model.messages.findIndex((message) => message.name === name)).names;
    expect(about("alarm")).toContain("resumeCommand");
    expect(about("resumeCommand")).toContain("alarm");
    const set = sequence("alarm-call");
    set.messages.forEach((_, index) => expect(unorderedWithMessage(set, index)).toEqual({ events: [], messages: [], names: [] }));
  });

  it("repeats the names of the lifelines at each phase of a page", () => {
    const model = sequence("phases");
    const times = (repeatNames: boolean) => count(drawSequence(model, { measure: measurer, theme: "light", repeatNames }).svg, ">trackingStation</tspan>");
    // The first phase is right under the heads.
    expect([times(false), times(true)]).toEqual([1, model.phases.length]);
  });

  it("says so when the exposed elements have no lifeline", () => {
    const empty = { ...sequence("alarm-call"), lifelines: [], events: [], messages: [], successions: [], rows: [] };
    expect(drawSequence(empty, { measure: measurer, theme: "light" }).svg).toContain("No part or port with a lifeline");
  });

  it("matches the reviewed goldens", () => {
    const matches = (name: string, svg: string) => {
      const golden = path.join(GOLDEN_DIR, `sequence-${name}.svg`);
      if (process.env.UPDATE_GOLDENS === "1" || !existsSync(golden)) {
        if (process.env.CI === "true") throw new Error(`missing golden ${golden}`);
        writeFileSync(golden, svg);
      }
      expect(svg, name).toBe(readFileSync(golden, "utf8"));
    };
    for (const name of SEQUENCE_FIXTURES) {
      for (const theme of THEMES) {
        if (theme === "light" || DARK_GOLDENS.has(name)) matches(`${name}.${theme}`, draw(name, theme));
      }
    }
    // One phase open, as a file: the names of the lifelines stand again at the phase.
    const model = sequence("phases");
    const closed = model.phases.filter(({ name }) => name !== "ignition").map(({ key }) => key);
    matches("phases-one-open.light", drawSequence(model, { measure: measurer, theme: "light", view: { ...DEFAULT_SEQUENCE_OPTIONS, closed }, repeatNames: true }).svg);
  });
});
