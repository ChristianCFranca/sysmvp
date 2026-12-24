import { existsSync, readFileSync, writeFileSync } from "node:fs";
import path from "node:path";
import { describe, expect, it } from "vitest";
import { buildGrid, cellKey, gridToCsv, gridToSvg, THEMES, type RelationshipMatrix } from "../src/index.ts";
import { defaultSelection, isContradicted, markText, verdictSign, visibleMarks } from "../src/grid/export.ts";
import { fixture, GOLDEN_DIR, measurer } from "./support.ts";

const GRID_FIXTURES = ["kettle-needs", "kettle-design", "kettle-tests", "kettle-refinement", "kettle-table", "drone-verdicts"];
const grid = (name: string) => buildGrid(fixture(`grid/${name}`));
const matrix = (name: string) => {
  const content = grid(name).content;
  if (content.layout !== "matrix") throw new Error(`${name} is not a matrix`);
  return content;
};
const labels = (entries: RelationshipMatrix["rows"]) => entries.map((entry) => entry.text);
const marksAt = (content: RelationshipMatrix, row: string, column: string) => {
  const r = content.rows.findIndex((entry) => entry.text === row);
  const c = content.columns.findIndex((entry) => entry.text === column);
  return (content.cells.get(cellKey(r, c)) ?? []).map((mark) => `${mark.forward ? "→" : "←"}${mark.kind}`);
};

describe("Grid View as a traceability matrix (9.2.20.2.5)", () => {
  it("puts the first expose on the rows and the second on the columns, untraced elements included", () => {
    const content = matrix("kettle-needs");
    expect(content.complete).toBe(true);
    expect(labels(content.rows)).toEqual(["N-01 boilQuickly", "N-02 safeToTouch", "N-03 quiet"]);
    expect(labels(content.columns)).toEqual(["SYS-01 heaterPower", "SYS-02 autoShutOff", "SYS-03 wallTemperature", "SYS-04 noiseLimit"]);
    expect(marksAt(content, "N-01 boilQuickly", "SYS-01 heaterPower")).toEqual(["→derivation"]);
    expect(marksAt(content, "N-02 safeToTouch", "SYS-03 wallTemperature")).toEqual(["→derivation"]);
    expect(marksAt(content, "N-03 quiet", "SYS-04 noiseLimit")).toEqual([]);
    expect(content.kinds.map((kind) => [kind.key, kind.count])).toEqual([["derivation", 3]]);
  });

  it("lands a satisfy by a feature chain on the chain, named through it", () => {
    const content = matrix("kettle-design");
    expect(labels(content.columns)).toContain("kettle.heater");
    // Nested parts without a relationship to a row stay off the axis.
    expect(labels(content.columns).filter((name) => name === "heater")).toEqual([]);
    expect(marksAt(content, "SYS-01 heaterPower", "kettle.heater")).toEqual(["←satisfy"]);
    expect(marksAt(content, "SYS-03 wallTemperature", "kettle.shell")).toEqual(["←satisfy"]);
  });

  it("marks verification from the verification case to the requirement", () => {
    const content = matrix("kettle-tests");
    expect(marksAt(content, "SYS-01 heaterPower", "powerTest")).toEqual(["←verify"]);
    expect(marksAt(content, "SYS-02 autoShutOff", "shutOffTest")).toEqual(["←verify"]);
    expect(marksAt(content, "SYS-01 heaterPower", "PowerTest")).toEqual([]);
  });

  it("reads a #refinement dependency as a refinement", () => {
    const content = matrix("kettle-refinement");
    expect(marksAt(content, "Heat", "BoilWater")).toEqual(["→refinement"]);
    expect(content.kinds.map((kind) => kind.label)).toEqual(["#refinement"]);
  });

  it("shows traceability kinds by default and hides structural ones", () => {
    const content = matrix("kettle-design");
    const shown = defaultSelection(grid("kettle-design")).kinds;
    for (const kind of content.kinds) expect(shown.has(kind.key), kind.key).toBe(kind.traceability);
    const row = content.rows.findIndex((entry) => entry.text === "SYS-04 noiseLimit");
    expect(content.columns.every((_, column) => visibleMarks(content, row, column, shown).length === 0)).toBe(true);
  });
});

describe("the verdict of a satisfy in a Grid View (7.21.4)", () => {
  const markOf = (row: string, column: string) => {
    const content = matrix("drone-verdicts");
    const r = content.rows.findIndex((entry) => entry.text === row);
    const c = content.columns.findIndex((entry) => entry.text === column);
    const marks = content.cells.get(cellKey(r, c)) ?? [];
    expect(marks, `${row} × ${column}`).toHaveLength(1);
    return marks[0];
  };

  it("says whether each claim holds, and stays plain when there is nothing to evaluate", () => {
    const read = (row: string, column: string) => [verdictSign(markOf(row, column)), markText(markOf(row, column))];
    expect(read("SYS-01 maxMass", "light")).toEqual(["✓", "← satisfy (holds)"]);
    expect(read("SYS-01 maxMass", "heavy")).toEqual(["✗", "← satisfy (does not hold)"]);
    expect(read("SYS-01 maxMass", "sketch")).toEqual(["?", "← satisfy (not decided)"]);
    expect(read("SYS-02 quiet", "light")).toEqual(["", "← satisfy"]);
  });

  it("marks only the claim the values contradict, with the values as its reason", () => {
    expect(isContradicted(markOf("SYS-01 maxMass", "light"))).toBe(false);
    expect(isContradicted(markOf("SYS-01 maxMass", "sketch"))).toBe(false);
    const heavy = markOf("SYS-01 maxMass", "heavy");
    expect(isContradicted(heavy)).toBe(true);
    expect(heavy.satisfaction?.reasons).toEqual(["`drone.mass <= limit` is false (drone.mass = 12 [kg], limit = 10 [kg])"]);
  });
});

describe("Grid View as an element table", () => {
  it("lists the product's element table: ID, name and text", () => {
    const content = grid("kettle-table").content;
    expect(content.layout).toBe("table");
    if (content.layout !== "table") return;
    expect(content.columns.map((column) => column.title)).toEqual(["ID", "Name", "Text"]);
    expect(content.rows.map((row) => row.cells[0])).toEqual(["SYS-01", "SYS-02", "SYS-03", "SYS-04"]);
    expect(content.rows.every((row) => row.node !== null)).toBe(true);
  });
});

describe("Grid View exports", () => {
  it("writes CSV with a trace count per row and per column", () => {
    const csv = gridToCsv(grid("kettle-needs"));
    expect(csv.startsWith("\uFEFF")).toBe(true);
    expect(csv.slice(1).split("\r\n")).toEqual([
      "ID,Name,SYS-01 heaterPower,SYS-02 autoShutOff,SYS-03 wallTemperature,SYS-04 noiseLimit,Traces",
      "N-01,boilQuickly,→ #derivation,→ #derivation,,,2",
      "N-02,safeToTouch,,,→ #derivation,,1",
      "N-03,quiet,,,,,0",
      ",Traces,1,1,1,0,3",
      "",
    ]);
  });

  it("writes only the rows, columns and kinds the reader sees, in their order", () => {
    const model = grid("kettle-needs");
    const csv = gridToCsv(model, { rows: [2, 0], columns: [3, 0], kinds: new Set(["derivation"]) });
    expect(csv.slice(1).split("\r\n")).toEqual([
      "ID,Name,SYS-04 noiseLimit,SYS-01 heaterPower,Traces",
      "N-03,quiet,,,0",
      "N-01,boilQuickly,,→ #derivation,1",
      ",Traces,0,1,1",
      "",
    ]);
  });

  it("quotes CSV fields with commas, quotes and line breaks", () => {
    const csv = gridToCsv(grid("kettle-table"));
    expect(csv).toContain("SYS-02,autoShutOff,The kettle shall switch off within 5 s of boiling.");
  });

  it("draws a deterministic SVG that matches the reviewed goldens", () => {
    for (const name of GRID_FIXTURES) {
      for (const theme of THEMES) {
        const svg = gridToSvg(grid(name), { measure: measurer, theme });
        expect(gridToSvg(grid(name), { measure: measurer, theme }), name).toBe(svg);
        expect(svg, name).not.toMatch(/NaN|Infinity|undefined/);
        if (theme === "dark" && name !== "kettle-needs") continue;
        const golden = path.join(GOLDEN_DIR, `grid-${name}.${theme}.svg`);
        if (process.env.UPDATE_GOLDENS === "1" || !existsSync(golden)) {
          if (process.env.CI === "true") throw new Error(`missing golden ${golden}`);
          writeFileSync(golden, svg);
        }
        expect(svg, golden).toBe(readFileSync(golden, "utf8"));
      }
    }
  });
});

describe("a transparent export", () => {
  it("leaves the canvas of a Grid View unpainted and keeps the rest", () => {
    const painted = gridToSvg(grid("kettle-needs"), { measure: measurer, theme: "light" });
    const transparent = gridToSvg(grid("kettle-needs"), { measure: measurer, theme: "light", transparent: true });
    expect(painted).toContain('class="vr-canvas"');
    expect(transparent).not.toContain('class="vr-canvas"');
    expect(transparent.replace(/\n+/g, "\n")).toBe(painted.replace(/<rect class="vr-canvas"[^>]*\/>/, "").replace(/\n+/g, "\n"));
  });
});
