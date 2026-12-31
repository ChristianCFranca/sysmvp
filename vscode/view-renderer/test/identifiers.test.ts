import { describe, expect, it } from "vitest";
import { buildScene, createDefaultRegistry } from "../src/index.ts";
import type { SceneNode } from "../src/scene.ts";
import { fixture } from "./support.ts";

const registry = createDefaultRegistry();
const text = (line: { text: string }[]) => line.map((part) => part.text).join("");

/** The last header line of every box, with the lines of its ports and compartments. */
function declarations(name: string): string[] {
  const lines: string[] = [];
  const visit = (node: SceneNode) => {
    lines.push(text(node.header.at(-1) ?? []));
    lines.push(...node.ports.map((port) => text(port.label ?? [])));
    lines.push(...node.compartments.flatMap((compartment) => compartment.lines.map((line) => `  ${text(line)}`)));
    node.children.forEach(visit);
  };
  buildScene(fixture(name), registry).nodes.forEach(visit);
  return lines.filter((line) => line.trim() !== "");
}

// `Identification = ( '<' NAME '>' )? NAME?` is part of the declaration that every name compartment
// and every compartment line shows (8.2.3.5, 8.2.3.6).
describe("the short name of an element", () => {
  it("is written on the boxes and compartment lines of a General View", () => {
    expect(declarations("identifiers-general")).toMatchInlineSnapshot(`
      [
        "BuyTicket",
        "  objective",
        "<M-9>",
        "<M-0> kiosk : Machine",
        "<S-0> modes",
        "  <S-1> idle",
        "  <S-2> selling",
        "<F-0> sell",
        "  <F-1> choose",
        "  <F-2> pay",
        "<P-1> Hardware",
        "Printer",
        "<D-1> Machine",
        "  <A-1> mass",
        "  <IF-1> slot",
        "<M-1> printer : Printer",
        "<UC-1> buyTicket : BuyTicket",
      ]
    `);
  });

  it("is written in the other views", () => {
    expect(["action-flow", "states", "interconnection"].map((view) => declarations(`identifiers-${view}`))).toMatchInlineSnapshot(`
      [
        [
          "<F-0> sell",
          "<F-2> pay",
          "<F-1> choose",
        ],
        [
          "<S-0> modes",
          "<S-1> idle",
          "<S-2> selling",
        ],
        [
          "<M-0> kiosk : Machine",
          "<IF-1> slot",
          "<M-1> printer : Printer",
        ],
      ]
    `);
  });

  it("is written where the boxes have only names and texts", () => {
    expect(declarations("identifiers-trace")).toEqual(["<C-1> speed", "<UC-1> buyTicket : BuyTicket"]);
  });
});
