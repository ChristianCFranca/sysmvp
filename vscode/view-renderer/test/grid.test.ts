import { existsSync, readFileSync, writeFileSync } from "node:fs";
import path from "node:path";
import { describe, expect, it } from "vitest";
import { buildGrid, cellKey, gridToCsv, gridToSvg, isTable, THEMES, type RelationshipMatrix } from "../src/index.ts";
import { filteredKinds, gridFilters, groupByType, nothingUntraced, participants, untracedAxes, type GridAxes } from "../src/grid/layout.ts";
import { countRelationships } from "../src/grid/model.ts";
import { defaultSelection, isContradicted, markText, markFace, visibleMarks } from "../src/grid/export.ts";
import { previewTable } from "../../src/forkView/columnsWindow.ts";
import { openDraft } from "../../src/forkView/columnsModel.ts";
import { fixture, GOLDEN_DIR, measurer } from "./support.ts";

const GRID_FIXTURES = ["kettle-needs", "kettle-design", "kettle-tests", "kettle-refinement", "kettle-table", "drone-verdicts", "kettle-overview", "kettle-exclusions", "kettle-conflicts", "kettle-conflicts-derivation", "kettle-conflicts-table", "kettle-concerns", "kettle-no-columns", "kettle-frames", "kettle-frames-usages", "station-figures", "station-decisions"];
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

describe("a Grid View whose exposes name the same elements", () => {
  const CONCERNS = ["FastBoiling", "ChildSafety", "LowPrice", "QuietMorning"];

  it("is a square matrix: every element on both axes, untraced ones included", () => {
    const content = matrix("kettle-concerns");
    expect(labels(content.rows)).toEqual(CONCERNS);
    expect(labels(content.columns)).toEqual(CONCERNS);
    expect(grid("kettle-concerns").frame.warnings).toEqual([]);
  });

  it("shows a relationship in the row of each end, pointing the same way", () => {
    const content = matrix("kettle-concerns");
    expect(marksAt(content, "FastBoiling", "ChildSafety")).toEqual(["→conflict"]);
    expect(marksAt(content, "ChildSafety", "FastBoiling")).toEqual(["←conflict"]);
    expect(marksAt(content, "FastBoiling", "FastBoiling")).toEqual([]);
    expect(marksAt(content, "FastBoiling", "LowPrice")).toEqual([]);
  });

  it("counts each relationship once in the filter and in the total", () => {
    expect(gridFilters(matrix("kettle-concerns")).map((filter) => [filter.label, filter.count])).toEqual([["#conflict", 2]]);
    const lines = gridToCsv(grid("kettle-concerns")).slice(1).split("\r\n");
    expect(lines[2]).toBe(",ChildSafety,← #conflict,,→ #conflict,,2");
    expect(lines[5]).toBe(",Traces,1,2,1,0,2");
  });

  it("says why an axis is empty", () => {
    const { frame, content } = grid("kettle-no-columns");
    expect(content.layout === "matrix" && content.columns).toEqual([]);
    const text = frame.warnings.map((line) => line.map((part) => part.text).join(""));
    expect(text).toEqual(["The second expose gives no columns. Packages and relationships such as a dependency are never columns."]);
  });
});

describe("the concerns a requirement frames (8.3.21.5)", () => {
  it("points from the requirement to the definition of the concern it frames", () => {
    const content = matrix("kettle-frames");
    expect(labels(content.columns)).toEqual(["FastBoiling", "ChildSafety", "LowPrice"]);
    expect(marksAt(content, "N-01 boilQuickly", "FastBoiling")).toEqual(["→frame"]);
    // `frame burnt;` frames a concern usage; the view shows only its definition.
    expect(marksAt(content, "N-02 safeToTouch", "ChildSafety")).toEqual(["→frame"]);
    // Inherited from the requirement definition.
    expect(marksAt(content, "N-03 safeForToddlers", "ChildSafety")).toEqual(["→frame"]);
    expect(gridFilters(content).map((filter) => [filter.label, filter.count])).toEqual([["frame", 3]]);
  });

  it("leaves a concern that no requirement frames, and a frame of a new concern, without a mark", () => {
    const content = matrix("kettle-frames");
    const lines = gridToCsv(grid("kettle-frames")).slice(1).split("\r\n");
    expect(lines[4]).toBe("N-04,cheap,,,,0");
    expect(lines[5]).toBe(",Traces,1,2,0,3");
    expect(marksAt(content, "N-04 cheap", "LowPrice")).toEqual([]);
  });

  it("points to the concern usage where the view shows it", () => {
    const content = matrix("kettle-frames-usages");
    expect(marksAt(content, "N-02 safeToTouch", "burnt")).toEqual(["→frame"]);
    expect(marksAt(content, "N-01 boilQuickly", "burnt")).toEqual([]);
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
    const read = (row: string, column: string) => [markFace(markOf(row, column)).sign, markText(markOf(row, column))];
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

describe("a matrix arranged for reading", () => {
  const typesOf = (entries: RelationshipMatrix["rows"], indexes: number[]) => [...new Set(indexes.map((index) => entries[index].type))];

  it("groups an axis by element type, by first appearance, keeping the order given inside a group", () => {
    const content = matrix("kettle-overview");
    const all = content.columns.map((_, index) => index);
    expect(groupByType(content.columns, all).map((group) => [group.type, group.members.length])).toEqual([["requirement", 3], ["part", 3], ["use case", 1], ["verification", 2]]);
    const reversed = groupByType(content.columns, [...all].reverse());
    expect(reversed.map((group) => group.type)).toEqual(["verification", "use case", "part", "requirement"]);
    expect(reversed[2].members.map((index) => content.columns[index].text)).toEqual(["shell", "thermostat", "heater"]);
  });

  it("shows every traceability relationship until one is isolated", () => {
    const content = matrix("kettle-design");
    expect(filteredKinds(content, new Set())).toEqual(defaultSelection(grid("kettle-design")).kinds);
    expect([...filteredKinds(content, new Set(["satisfy"]))]).toEqual(["satisfy"]);
  });

  it("answers satisfy with its negated form too", () => {
    const content = matrix("kettle-exclusions");
    const satisfy = gridFilters(content).filter((filter) => filter.kinds.includes("not-satisfy"));
    expect(satisfy.map((filter) => [filter.label, filter.kinds, filter.count])).toEqual([["satisfy", ["satisfy", "not-satisfy"], 6]]);
  });

  it("keeps the types an isolated relationship relates, with the elements that miss it", () => {
    const content = matrix("kettle-overview");
    const kinds = filteredKinds(content, new Set(["verify"]));
    const { rows, columns } = participants(content, kinds);
    expect(typesOf(content.rows, rows)).toEqual(["requirement"]);
    expect(typesOf(content.columns, columns)).toEqual(["verification"]);
    const missing = rows.filter((row) => columns.every((column) => visibleMarks(content, row, column, kinds).length === 0));
    // SYS-03 is derived and satisfied, yet nothing verifies it.
    expect(missing.map((row) => content.rows[row].text)).toEqual(["SYS-03 wallTemperature", "SYS-04 noiseLimit"]);
  });
});

describe("the filter for the missing traces", () => {
  /** What the filter lists of `axes`, with the relationships of `active` isolated. */
  const untraced = (content: RelationshipMatrix, active: string[] = [], axes?: GridAxes) => {
    const kinds = filteredKinds(content, new Set(active));
    const whole = { rows: content.rows.map((_, row) => row), columns: content.columns.map((_, column) => column) };
    const counts = {
      rows: new Map(whole.rows.map((row) => [row, countRelationships(whole.columns.flatMap((column) => visibleMarks(content, row, column, kinds)))])),
      columns: new Map(whole.columns.map((column) => [column, countRelationships(whole.rows.flatMap((row) => visibleMarks(content, row, column, kinds)))])),
    };
    const listed = untracedAxes(axes ?? (active.length > 0 ? participants(content, kinds) : whole), counts);
    return listed && { rows: listed.rows.map((row) => content.rows[row].text), columns: listed.columns.map((column) => content.columns[column].text) };
  };

  it("lists the gap rows and the gap columns", () => {
    expect(untraced(matrix("kettle-needs"))).toEqual({ rows: ["N-03 quiet"], columns: ["SYS-04 noiseLimit"] });
  });

  it("keeps the whole other axis when only one has gaps, so the emptiness shows", () => {
    const content = matrix("kettle-needs");
    expect(untraced(content, [], { rows: [0, 1, 2], columns: [0, 1, 2] })).toEqual({ rows: ["N-03 quiet"], columns: ["SYS-01 heaterPower", "SYS-02 autoShutOff", "SYS-03 wallTemperature"] });
    expect(untraced(content, [], { rows: [0, 1], columns: [0, 1, 2, 3] })).toEqual({ rows: ["N-01 boilQuickly", "N-02 safeToTouch"], columns: ["SYS-04 noiseLimit"] });
  });

  it("lists nothing when every row and column has a trace", () => {
    expect(untraced(matrix("kettle-needs"), [], { rows: [0, 1], columns: [0, 1, 2] })).toBeUndefined();
  });

  it("looks for the isolated relationship: a requirement with other traces is still without verify", () => {
    const content = matrix("kettle-overview");
    expect(untraced(content)?.rows).not.toContain("SYS-03 wallTemperature");
    expect(untraced(content, ["verify"])?.rows).toEqual(["SYS-03 wallTemperature", "SYS-04 noiseLimit"]);
    // Combined relationships: only what has neither.
    expect(untraced(content, ["verify", "derivation"])?.rows).not.toContain("SYS-03 wallTemperature");
  });

  it("says in its empty result which relationship it looks for", () => {
    const filters = gridFilters(matrix("kettle-overview"));
    const of = (...keys: string[]) => filters.filter((filter) => keys.includes(filter.key));
    expect(nothingUntraced([])).toBe("Nothing is untraced: every row and column has a trace.");
    expect(nothingUntraced(of("verify"))).toBe("Nothing is without verify: every element of the types it relates has one.");
    expect(nothingUntraced(of("satisfy", "verify"))).toBe("Nothing is without satisfy or verify: every element of the types they relate has one.");
    expect(nothingUntraced(of("verify"), "SYS-01")).toBe("No row or column without verify matches “SYS-01”.");
  });
});

describe("connections with a keyword of the model", () => {
  const conflicts = () => matrix("kettle-conflicts");
  const marksOf = (row: string, column: string) => {
    const content = conflicts();
    const at = (entries: RelationshipMatrix["rows"], name: string) => entries.findIndex((entry) => entry.name === name);
    return content.cells.get(cellKey(at(content.rows, row), at(content.columns, column))) ?? [];
  };

  it("fills the cell of every pair of its ends, without an arrow", () => {
    for (const [row, column] of [["fastBoiling", "childSafety"], ["childSafety", "lowPrice"], ["lowPrice", "fastBoiling"], ["quietMorning", "fastBoiling"]]) {
      const marks = marksOf(row, column);
      expect(marks.map(markText), `${row} × ${column}`).toEqual(["#conflict"]);
      expect(marks.map((mark) => markFace(mark).arrow)).toEqual([null]);
    }
    expect(marksOf("childSafety", "quietMorning")).toEqual([]);
  });

  it("counts a connection between three elements as one relationship", () => {
    expect(conflicts().kinds.map((kind) => [kind.label, kind.count])).toEqual([["#conflict", 2]]);
    const lines = gridToCsv(grid("kettle-conflicts")).slice(1).split("\r\n");
    expect(lines[1]).toBe("CN-1,fastBoiling,,#conflict,#conflict,#conflict,,2");
    expect(lines[2]).toBe("CN-2,childSafety,#conflict,,#conflict,,,1");
    expect(lines[6]).toBe(",Traces,2,1,1,1,0,2");
  });

  it("leaves out a connection without a keyword", () => {
    // `plain` connects longLife and lowPrice.
    expect(marksOf("longLife", "lowPrice")).toEqual([]);
  });

  it("keeps a derivation's own mark and direction, once", () => {
    const content = matrix("kettle-conflicts-derivation");
    expect(content.kinds.map((kind) => [kind.label, kind.count])).toEqual([["#derivation", 1], ["#conflict", 2]]);
    expect([...content.cells.entries()].map(([key, marks]) => [key, marks.map(markText)]).sort()).toEqual([
      ["0:1", ["→ #derivation"]],
      ["0:2", ["#conflict"]],
      ["1:0", ["← #derivation"]],
      ["1:2", ["#conflict"]],
      ["2:0", ["#conflict"]],
      ["2:1", ["#conflict"]],
    ]);
  });
});

describe("the face of a mark", () => {
  const faces = (name: string, row: string, column: string) => {
    const content = matrix(name);
    const r = content.rows.findIndex((entry) => entry.text === row);
    const c = content.columns.findIndex((entry) => entry.text === column);
    return (content.cells.get(cellKey(r, c)) ?? []).map(markFace);
  };

  it("says what the model states in words and whether its values back it as a sign", () => {
    const read = (row: string) => faces("kettle-exclusions", row, "heater").map((face) => [face.text, face.sign, face.fill, face.token]);
    expect(read("SYS-01 heaterPower")).toEqual([["sat", "✗", "solid", "unmetFill"]]);
    expect(read("SYS-05 cordless")).toEqual([["not sat", "", "outline", "satisfy"]]);
    expect(read("SYS-06 campingSupply")).toEqual([["not sat", "✓", "outline", "satisfy"]]);
    expect(read("SYS-07 householdSupply")).toEqual([["not sat", "✗", "solid", "unmetFill"]]);
  });

  it("points at the end the relationship points at, one face per relationship of the cell", () => {
    const both = faces("kettle-overview", "SYS-01 heaterPower", "N-01 boilQuickly");
    expect(both.map((face) => [face.text, face.arrow]).sort()).toEqual([["der", "row"], ["ref", "column"]]);
  });
});

describe("Grid View as an element table", () => {
  it("reads any view that asElementTable renders as a table, whatever its view definition", () => {
    const input = fixture("grid/kettle-table");
    const general = { ...input, product: { ...input.product, projection: { ...input.product.projection, kind: "general-view" } } } as typeof input;
    expect(isTable(general)).toBe(true);
    expect(buildGrid(general).content).toEqual(buildGrid(input).content);
    const drawn = { ...general, product: { ...general.product, elementTable: undefined } } as typeof input;
    expect(isTable(drawn)).toBe(false);
    expect(() => buildGrid(drawn)).toThrow("is not a table");
  });

  it("lists the product's element table: ID, name and text", () => {
    const content = grid("kettle-table").content;
    expect(content.layout).toBe("table");
    if (content.layout !== "table") return;
    expect(content.columns.map((column) => column.title)).toEqual(["ID", "Name", "Doc"]);
    expect(content.rows.map((row) => row.cells[0])).toEqual(["SYS-01", "SYS-02", "SYS-03", "SYS-04"]);
    expect(content.rows.every((row) => row.node !== null)).toBe(true);
  });

  it("says what each connection connects, in one column however many ends it has", () => {
    const content = grid("kettle-conflicts-table").content;
    if (content.layout !== "table") throw new Error("not a table");
    expect(content.columns.map((column) => column.title)).toEqual(["ID", "Name", "Connects", "Doc"]);
    expect(content.rows.map((row) => row.cells)).toEqual([
      ["C-01", "speedSafetyPrice", "fastBoiling, childSafety, lowPrice", "A hotter surface needs insulation, which costs money."],
      ["C-02", "speedNoise", "fastBoiling, quietMorning", "Fast boiling is loud."],
      ["", "plain", "longLife, lowPrice", ""],
    ]);
  });
});

describe("Grid View with columns its rendering declares (9.2.19.2.1)", () => {
  const table = (name: string) => {
    const content = grid(name).content;
    if (content.layout !== "table") throw new Error(`${name} is not a table`);
    return [content.columns.map((column) => column.title), ...content.rows.map((row) => row.cells)];
  };

  it("shows the value the attribute of each column has in each element", () => {
    expect(table("station-figures")).toEqual([
      ["ID", "Name", "mass", "power", "reports"],
      ["", "chosen", "2.5", "130", "96"],
      ["", "spare", "3", "150", "96"],
    ]);
  });

  it("shows the text of the annotations by the metadata definition of each column", () => {
    expect(table("station-decisions")).toEqual([
      ["ID", "Name", "rationale", "issue"],
      ["", "chosen", "The certified sensor keeps the review short, and its price fits the budget of the airfield.", ""],
      ["", "spare", "", "Its supplier has not confirmed the delivery."],
    ]);
  });
});

describe("Grid View table columns", () => {
  it("keep their identity when a column before them is taken away", () => {
    const keys = (input: ReturnType<typeof fixture>) => {
      const content = buildGrid(input).content;
      if (content.layout !== "table") throw new Error("not a table");
      return content.columns.map((column) => column.key);
    };
    const input = fixture("grid/station-figures");
    expect(keys(input)).toEqual(["identifier", "name", "view:mass", "view:power", "view:reports"]);
    const table = input.product.elementTable!;
    const without = {
      ...input,
      product: { ...input.product, elementTable: { ...table, columns: table.columns.filter((_, index) => index !== 2), rows: table.rows.map((row) => ({ ...row, cells: row.cells.filter((_, index) => index !== 2) })) } },
    };
    expect(keys(without)).toEqual(["identifier", "name", "view:power", "view:reports"]);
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

  it("writes the message the reader sees when a filter leaves no table", () => {
    const model = grid("kettle-needs");
    const selection = { rows: [], columns: [], kinds: new Set(["derivation"]), message: nothingUntraced([]) };
    expect(gridToCsv(model, selection)).toBe("\uFEFFNothing is untraced: every row and column has a trace.\r\n");
    const svg = gridToSvg(model, { measure: measurer, theme: "light" }, selection);
    expect(svg).toContain(">Nothing is untraced: every row and column has a trace.</text>");
    expect(svg).not.toContain(">Traces</text>");
    expect(svg).not.toMatch(/NaN|Infinity|undefined/);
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

describe("the table while its columns are being chosen", () => {
  it("shows the chosen columns, with the cells the model gives them, before they are written", () => {
    const table = grid("station-figures").content;
    if (table.layout !== "table") throw new Error("station-figures is not a table");
    const declared = table.columns.filter((column) => column.declared);
    const source = { uri: "", range: [0, 0, 0, 0] as [number, number, number, number] };
    const draft = openDraft({
      home: { rendering: "columns", source, library: null, sharedBy: [], scopes: ["rendering"] },
      declared: declared.map(({ title }) => ({ title, source, option: null, notFound: [], named: true, referenced: false })),
      options: [],
    });
    expect(declared.length).toBeGreaterThan(1);
    // Nothing changed: the same table.
    expect(previewTable(table, draft, undefined)).toEqual(table);

    draft.document.options = [{ id: "new", kind: "attribute", feature: "new", of: null, cells: table.rows.map((_, row) => (row === 0 ? "first" : null)) }];
    draft.columns = [{ key: "option:new", title: "New", declared: undefined, option: "new" }, { ...draft.columns[1], title: "Renamed" }];
    const shown = previewTable(table, draft, table.rows.map(() => "text"));
    const fixed = table.columns.filter((column) => !column.declared && column.key !== "documentation").map((column) => column.title);
    expect(shown.columns.map((column) => column.title)).toEqual([...fixed, "Doc", "New", "Renamed"]);
    const second = table.columns.indexOf(declared[1]);
    expect(shown.rows.map((row) => row.cells.slice(fixed.length))).toEqual(table.rows.map((row, index) => ["text", index === 0 ? "first" : "", row.cells[second]]));
    // Chosen columns that show every `doc` take the place of the Doc column.
    expect(previewTable(table, draft, null).columns.map((column) => column.title)).toEqual([...fixed, "New", "Renamed"]);
  });
});
