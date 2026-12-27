import { describe, expect, it } from "vitest";
import { buildFrame, predicateText, relativeName } from "../src/frame.ts";
import type { FilterPredicate } from "../../src/generated/view-specification/FilterPredicate.ts";
import { fixture } from "./support.ts";

const text = (line: { text: string }[]) => line.map((part) => part.text).join("");
const label = (qualifiedName: string) => ({ name: qualifiedName.split("::").pop()!, shortName: null, qualifiedName, source: null });

describe("filter conditions", () => {
  const metadata = (spelling: string) =>
    ({ kind: "metadata", target: { status: "resolved", element: label(`P::${spelling}`), spelling } }) as const;
  const feature = (owner: string, name: string) =>
    ({
      kind: "metadata-feature",
      metadata: label(`P::${owner}`),
      feature: label(`P::${owner}::${name}`),
      metadataSpelling: owner,
      featureSpelling: name,
    }) as const;
  const mandatory = { kind: "truthy", operand: feature("Safety", "isMandatory") } as const;
  const done = {
    kind: "compare",
    operator: "ne",
    left: feature("Status", "status"),
    right: { kind: "element", element: label("P::StatusKind::done"), spelling: "StatusKind::done" },
  } as const;

  it("are worded as SysML, parenthesised only where the grammar needs it", () => {
    const predicate: FilterPredicate = { kind: "and", left: metadata("Safety"), right: { kind: "or", left: mandatory, right: { kind: "not", operand: done } } };
    expect(predicateText(predicate)).toBe("@Safety and ((as Safety).isMandatory or not ((as Status).status != StatusKind::done))");
    expect(predicateText({ kind: "metadata", target: { status: "unresolved" } })).toBe("@(unresolved)");
    expect(predicateText({ kind: "unsupported" })).toBe("(condition not evaluated)");
  });

  it("parenthesise the operand of `not` unless it is a primary expression", () => {
    const not = (operand: FilterPredicate) => predicateText({ kind: "not", operand });
    expect(not(metadata("SysML::ConnectionUsage"))).toBe("not (@SysML::ConnectionUsage)");
    expect(not({ kind: "not", operand: metadata("Safety") })).toBe("not (not (@Safety))");
    expect(not({ kind: "and", left: metadata("A"), right: metadata("B") })).toBe("not (@A and @B)");
    expect(not(mandatory)).toBe("not (as Safety).isMandatory");
    expect(not({ kind: "boolean", value: true })).toBe("not true");
    expect(not({ kind: "unsupported" })).toBe("not (condition not evaluated)");
  });

  it("shortens qualified names to what differs from the view's namespace", () => {
    expect(relativeName(label("Filters::Parts"), label("Filters::mandatory"))).toBe("Parts");
    expect(relativeName(label("Other::Parts"), label("Filters::mandatory"))).toBe("Other::Parts");
  });
});

describe("the view frame", () => {
  it("names the view and its definition and lists what it exposes, filters and keeps", () => {
    const frame = buildFrame(fixture("filters-mandatory"), []);
    expect(text(frame.title)).toBe("«view» mandatory : SafetyView");
    expect(frame.specification.map(text)).toEqual([
      "expose Parts::*;  1 of 3",
      "filter (as Safety).isMandatory;",
      "filter @Safety;  from SafetyView",
      "1 exposed · 2 excluded by filters",
    ]);
    expect(frame.warnings).toEqual([]);
  });

  it("says why a view may be partial instead of drawing an empty frame silently", () => {
    const frame = buildFrame(fixture("filters-unknown"), []);
    expect(frame.specification.map(text)).toContain("filter @(unresolved);");
    expect(frame.warnings.length).toBeGreaterThan(0);
    expect(frame.specification.map(text)).toContain("0 exposed · 4 undecided");
  });

  it("adds the module's notices as warnings", () => {
    const frame = buildFrame(fixture("webshop-connections"), ["Something was not drawn."]);
    expect(frame.warnings.map(text)).toEqual(["Something was not drawn."]);
    expect(frame.specification.map(text)).toEqual(["expose WebShopExample::webshopSystem;"]);
  });
});
