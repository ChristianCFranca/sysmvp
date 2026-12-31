import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { buildScene, createDefaultRegistry, renderView } from "../src/index.ts";
import { fixture, measurer } from "./support.ts";

const text = (line: { text: string }[]) => line.map((part) => part.text).join("");

/** What each box says in its `objective` compartment, by the name line of the box. */
function objectives(name: string): Record<string, string[] | undefined> {
  const { nodes } = buildScene(fixture(name), createDefaultRegistry());
  return Object.fromEntries(nodes.filter(({ header }) => text(header[0]).includes("use case")).map(({ header, compartments }) =>
    [text(header.at(-1)!), compartments.find(({ title }) => title === "objective")?.lines.map(text)]));
}

// `objective-compartment-element = comp-prefix? …` (8.2.3.22), `^` for an inherited member.
describe("the objective of a use case", () => {
  it("is marked as inherited where the use case declares none", () => {
    expect(objectives("objectives-usages")).toEqual({
      "buyTicket : BuyTicket": ["^ The traveller leaves with a valid ticket."],
      "buyReturn : BuyReturnTicket": ["^ The traveller leaves with a valid ticket."],
      "renewPass : BuyTicket": ["The traveller leaves with a pass for one more month."],
      "refund : Refund": ["^objective"],
      complain: undefined,
    });
  });

  it("is said by the definition alone where the view shows it", () => {
    expect(objectives("objectives-definition")).toEqual({
      BuyTicket: ["The traveller leaves with a valid ticket."],
      "buyTicket : BuyTicket": undefined,
    });
  });

  it("stays, if it has a text, in a view of only names and texts", () => {
    expect(objectives("objectives-texts")).toEqual({
      "buyTicket : BuyTicket": ["^ The traveller leaves with a valid ticket."],
      "buyReturn : BuyReturnTicket": ["^ The traveller leaves with a valid ticket."],
      "renewPass : BuyTicket": ["The traveller leaves with a pass for one more month."],
      "refund : Refund": undefined,
      complain: undefined,
    });
  });
});

describe("a line drawn for a relationship that is declared inside a member", () => {
  it("opens the line that declares it", async () => {
    const input = fixture("objectives-texts");
    const { svg } = await renderView(input, { registry: createDefaultRegistry(), measure: measurer, theme: "light" });
    const model = readFileSync(new URL("models/objectives/Objectives.sysml", import.meta.url), "utf8").split("\n");
    const lineOf = ({ range }: { range: readonly number[] }) => model[range[0]].trim();
    const attribute = (style: string, name: string) => Number(new RegExp(`vr-edge-${style}"[^>]* ${name}="(\\d+)"`).exec(svg)?.[1]);
    const frame = input.specification!.tree!.links[attribute("requirement-frame", "data-link")];
    expect(lineOf(frame.source)).toBe("frame quickPurchase;");
    expect(lineOf(input.product.sources[attribute("use-case-include", "data-declared")])).toBe("include refund;");
  });
});
