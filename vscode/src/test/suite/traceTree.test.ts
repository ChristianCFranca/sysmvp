import assert from "node:assert/strict";
import { describe, it } from "node:test";
import type { TraceElementLabel } from "../../generated/traceability-map/TraceElementLabel";
import type { TraceFocusDocument } from "../../generated/traceability-map/TraceFocusDocument";
import type { TraceKindName } from "../../generated/traceability-map/TraceKindName";
import type { TraceLevelDocument } from "../../generated/traceability-map/TraceLevelDocument";
import type { TraceSideName } from "../../generated/traceability-map/TraceSideName";
import { NewerModel, nothingOpened, ROW_LIMIT, tokenOf, TraceTree, type LevelReader, type TreeLine } from "../../traceMap/traceTree";

/** `why` neighbours by element: `kind name`. */
type Graph = Record<string, string[]>;

function element(name: string): TraceElementLabel {
  return { token: name, kind: "requirement", name, shortName: null, types: [], doc: null, owners: [], isPackage: false, isOrigin: false, source: { uri: "file:///m.sysml", range: [0, 0, 0, 1] } };
}

function level(graph: Graph, name: string): TraceLevelDocument {
  return {
    rows: (graph[name] ?? []).map((edge) => {
      const [kind, target] = edge.split(" ") as [TraceKindName, string];
      return {
        relation: { kind, keyword: null, source: element(target).source },
        target: target.endsWith("?") ? { status: "unresolved", authored: target.slice(0, -1) } : { status: "resolved", element: element(target) },
        path: null,
        ownPath: null,
        within: [],
        via: null,
        continues: (graph[target] ?? []).length > 0,
        gaps: [],
      };
    }),
    omitted: 0,
    gaps: [],
  };
}

/** A tree of `graph` on the Why side, and the elements each request asked for. */
function open(graph: Graph, focus = "a") {
  const requests: string[][] = [];
  const read: LevelReader = (_side: TraceSideName, elements) => {
    requests.push(elements.map(({ token, within }) => [...within, token].join(".")));
    return Promise.resolve(elements.map(({ token }) => level(graph, token)));
  };
  const document: TraceFocusDocument = { element: element(focus), relation: null, why: level(graph, focus), how: level({}, focus), related: [], generals: [] };
  return { tree: new TraceTree("1", document, read), requests, read, document };
}

function text(line: TreeLine): string {
  const indent = "  ".repeat(line.depth);
  if (line.type === "more") return `${indent}+${line.count}`;
  if (line.type === "omitted") return `${indent}-${line.count}`;
  const name = tokenOf(line.row.target) ?? "?";
  return `${indent}${name} ${line.state}${line.openElsewhere ? ` ${line.openElsewhere}` : ""}`;
}

const shown = (tree: TraceTree) => tree.lines("why").map(text);
const keyOf = (tree: TraceTree, name: string, nth = 0) =>
  (tree.lines("why").filter((line) => line.type === "row" && tokenOf(line.row.target) === name)[nth] as { key: string }).key;

describe("the tree of a trace", () => {
  it("reads a level when its row is opened, and only once", async () => {
    const { tree, requests } = open({ a: ["satisfy b"], b: ["derivation c"], c: ["derivation d"] });
    assert.deepEqual(shown(tree), ["b closed"]);
    assert.deepEqual(requests, []);
    await tree.toggle("why", keyOf(tree, "b"));
    assert.deepEqual(shown(tree), ["b open", "  c closed"]);
    await tree.toggle("why", keyOf(tree, "b"));
    await tree.toggle("why", keyOf(tree, "b"));
    assert.deepEqual(requests, [["b"]]);
  });

  it("opens a row with everything under it closed", async () => {
    const { tree } = open({ a: ["satisfy b"], b: ["derivation c"], c: ["derivation d"] });
    await tree.toggle("why", keyOf(tree, "b"));
    await tree.toggle("why", keyOf(tree, "c"));
    assert.deepEqual(shown(tree), ["b open", "  c open", "    d leaf"]);
    await tree.toggle("why", keyOf(tree, "b"));
    await tree.toggle("why", keyOf(tree, "b"));
    assert.deepEqual(shown(tree), ["b open", "  c closed"]);
  });

  it("stops where a chain comes back to itself", async () => {
    const { tree } = open({ a: ["derivation b"], b: ["derivation c"], c: ["derivation b", "derivation a"] });
    const all = await tree.everything("why", tree.opened.why);
    tree.opened.why = all.opened;
    assert.equal(all.complete, true);
    assert.deepEqual(shown(tree), ["b open", "  c open", "    b loop", "    a loop"]);
  });

  it("opens an element once and points to it from its other places", async () => {
    const { tree } = open({ a: ["satisfy b", "satisfy c"], b: ["derivation d"], c: ["derivation d"], d: ["derivation e"] });
    tree.opened.why = (await tree.everything("why", tree.opened.why)).opened;
    assert.deepEqual(shown(tree), ["b open", "  d open", "    e leaf", "c open", "  d closed above"]);
  });

  it("offers the rest of a long group, one kind at a time", () => {
    const { tree } = open({ a: ["satisfy b1", "satisfy b2", "satisfy b3", "satisfy b4", "satisfy b5", "satisfy b6", "frame c"] });
    assert.deepEqual(shown(tree), ["b1 leaf", "b2 leaf", "b3 leaf", "b4 leaf", "+2", "c leaf"]);
    tree.showGroup("why", (tree.lines("why")[4] as { key: string }).key);
    assert.equal(tree.lines("why").length, 7);
  });

  it("expands a wide model up to its limit", async () => {
    const graph: Graph = { a: [] };
    for (let index = 0; index < 40; index += 1) {
      graph.a.push(`satisfy b${index}`);
      graph[`b${index}`] = Array.from({ length: 40 }, (_, at) => `derivation c${index}x${at}`);
    }
    const { tree } = open(graph);
    const { opened, complete } = await tree.everything("why", nothingOpened());
    assert.equal(complete, false);
    const rows = tree.lines("why", opened).filter((line) => line.type === "row").length;
    assert.ok(rows <= ROW_LIMIT && rows > ROW_LIMIT - 40, `${rows}`);
  });

  it("keeps what is open when the model changes, and drops what is gone", async () => {
    const { tree } = open({ a: ["satisfy b", "satisfy x"], b: ["derivation c"], c: ["derivation d"], x: ["derivation y"] });
    for (const name of ["b", "c", "x"]) await tree.toggle("why", keyOf(tree, name));
    const newer = open({ a: ["satisfy b"], b: ["derivation c", "derivation n"], c: ["derivation d"] });
    const next = await tree.refreshed("2", newer.document, newer.read);
    assert.deepEqual(shown(next), ["b open", "  c open", "    d leaf", "  n leaf"]);
    assert.deepEqual(newer.requests, [["b"], ["c"]]);
  });

  it("keeps what the reader opens while the newer model is read", async () => {
    const graph = { a: ["satisfy b", "satisfy x"], b: ["derivation c"], x: ["derivation y"] };
    const { tree } = open(graph);
    await tree.toggle("why", keyOf(tree, "b"));
    const newer = open(graph);
    const refreshed = tree.refreshed("2", newer.document, newer.read);
    await tree.toggle("why", keyOf(tree, "x"));
    assert.deepEqual(shown(await refreshed), ["b open", "  c leaf", "x open", "  y leaf"]);
  });

  it("reads again a row that got no answer", async () => {
    const { document, read } = open({ a: ["satisfy b"], b: ["derivation c"] });
    let answers = false;
    const tree = new TraceTree("1", document, (side, tokens) => (answers ? read(side, tokens) : Promise.reject(new NewerModel())));
    await tree.toggle("why", keyOf(tree, "b")).catch(() => undefined);
    answers = true;
    await tree.settle();
    assert.deepEqual(shown(tree), ["b open", "  c leaf"]);
  });

  it("leaves a row open for the refresh when the server is on a newer model", async () => {
    const { document } = open({ a: ["satisfy b"], b: ["derivation c"] });
    const tree = new TraceTree("1", document, () => Promise.reject(new NewerModel()));
    await tree.toggle("why", keyOf(tree, "b"));
    assert.deepEqual(shown(tree), ["b loading"]);
    const failing = new TraceTree("1", document, () => Promise.reject(new Error("no")));
    await assert.rejects(failing.toggle("why", keyOf(failing, "b")));
    assert.deepEqual(shown(failing), ["b closed"]);
  });

  it("filters to what matches and the rows that lead to it", async () => {
    const { tree } = open({ a: ["satisfy b", "satisfy x"], b: ["derivation c", "derivation n"], c: ["derivation d"], x: ["derivation y"] });
    const { opened } = await tree.everything("why", nothingOpened());
    const keep = (name: string) => TraceTree.matching(tree.lines("why", opened), (row) => tokenOf(row.target) === name).map(text);
    assert.deepEqual(keep("d"), ["b open", "  c open", "    d leaf"]);
    assert.deepEqual(keep("y"), ["x open", "  y leaf"]);
    assert.deepEqual(keep("nothing"), []);
  });

  it("tells apart one element meant within two others", async () => {
    // `s.mass` derives from `t.mass`: the same declaration, and no loop.
    const { tree, requests, document } = open({ a: ["satisfy mass", "satisfy mass"], mass: ["derivation b"], b: ["frame c"] });
    document.why.rows[0].within = ["s"];
    document.why.rows[1].within = ["t"];
    await tree.toggle("why", keyOf(tree, "mass"));
    assert.deepEqual(shown(tree), ["mass open", "  b closed", "mass closed"]);
    await tree.toggle("why", keyOf(tree, "mass", 1));
    assert.deepEqual(requests, [["s.mass"], ["t.mass"]]);
    const all = await tree.everything("why", nothingOpened());
    assert.deepEqual(tree.lines("why", all.opened).map(text), ["mass open", "  b open", "    c leaf", "mass open", "  b closed above"]);
  });

  it("stops in a definition that contains itself", async () => {
    const { document } = open({ a: ["subrequirement sub"], sub: ["subrequirement sub"] });
    document.why.rows[0].within = ["a"];
    const tree = new TraceTree("1", document, (_side, elements) =>
      Promise.resolve(elements.map(({ token, within }) => {
        const below = level({ sub: ["subrequirement sub"] }, token);
        for (const row of below.rows) row.within = [...within, token];
        return below;
      })));
    const all = await tree.everything("why", nothingOpened());
    assert.deepEqual(tree.lines("why", all.opened).map(text), ["sub open", "  sub loop"]);
  });

  it("tells apart two relationships to one element", () => {
    const { tree } = open({ a: ["satisfy b", "satisfy b", "satisfy gone?", "satisfy lost?"] });
    const keys = tree.lines("why").map((line) => line.key);
    assert.equal(new Set(keys).size, 4);
  });
});
