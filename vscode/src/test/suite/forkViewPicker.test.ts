import assert from "node:assert/strict";
import { describe, it } from "node:test";
import type { DiagramProduct } from "../../generated/diagram-product/DiagramProduct";
import type { ViewKind } from "../../generated/diagram-product/ViewKind";
import type { ForkViewOption } from "../../forkView/forkViewProtocol";
import { ancestorPaths, buildTree, followedElement, matchView, opensAtFirst, searchViews, ShownIndex, shownElements, type PickerTreeNode } from "../../forkView/viewPicker";

function view(name: string, kind: ViewKind, ...packages: string[]): ForkViewOption {
  const namespaces = packages.map((_, index) => ({ name: packages[index], qualifiedName: packages.slice(0, index + 1).join("::") }));
  return { handle: `h:${name}`, key: `${kind}:${name}`, name, kind, namespaces };
}

/** The tree as text: `+` a group with its count, `-` a view. */
function outline(nodes: PickerTreeNode[], depth = 0): string[] {
  return nodes.flatMap((node) =>
    node.type === "package"
      ? [`${"  ".repeat(depth)}+ ${node.label} (${node.count})`, ...outline(node.children, depth + 1)]
      : [`${"  ".repeat(depth)}- ${node.view.name}`],
  );
}

describe("fork view picker", () => {
  const portao = [
    view("estrutura", "general-view", "PortaoEletronico", "00_Context"),
    view("contexto", "general-view", "PortaoEletronico", "00_Context"),
    view("fluxoAbertura", "action-flow-view", "PortaoEletronico", "30_Behavior"),
    view("estadosPortao", "state-transition-view", "PortaoEletronico", "30_Behavior"),
    view("requisitos", "general-view", "PortaoEletronico", "60_SystemRequirements"),
    view("ibdPortao", "interconnection-view", "PortaoEletronico", "40_Architecture", "Logical"),
    view("Gate Overview", "general-view"),
  ];

  it("puts every view below its package, not its kind, also the only one of a package", () => {
    assert.deepEqual(outline(buildTree(portao)), [
      "+ PortaoEletronico (6)",
      "  + 00_Context (2)",
      "    - contexto",
      "    - estrutura",
      "  + 30_Behavior (2)",
      "    - estadosPortao",
      "    - fluxoAbertura",
      "  + 40_Architecture › Logical (1)",
      "    - ibdPortao",
      "  + 60_SystemRequirements (1)",
      "    - requisitos",
      // Only a view that no package owns is at the top.
      "- Gate Overview",
    ]);
  });

  it("gives a package a row of its own when it has views besides those of the package in it", () => {
    const views = [view("story", "sequence-view", "Context", "Story"), view("context", "general-view", "Context")];
    assert.deepEqual(outline(buildTree(views)), ["+ Context (2)", "  + Story (1)", "    - story", "  - context"]);
  });

  it("opens every group of a short list, and in a long one those with a single view and those of the view on screen", () => {
    const many = Array.from({ length: 30 }, (_, index) => view(`v${index}`, "general-view", "Many"));
    const current = view("current", "general-view", "Outer", "Inner");
    const views = [...many, current, view("other", "general-view", "Outer", "Inner"), view("top", "general-view", "Outer"), view("alone", "general-view", "Alone")];
    const open = (total: number, on?: ForkViewOption) =>
      buildTree(views).flatMap((node) => (node.type === "package" && opensAtFirst(node, total, on) ? [node.label] : []));
    assert.deepEqual(open(24), ["Alone", "Many", "Outer"]);
    assert.deepEqual(open(views.length), ["Alone"]);
    assert.deepEqual(open(views.length, current), ["Alone", "Outer"]);
  });

  it("merges a chain of packages that hold only the next one", () => {
    const views = [view("a", "general-view", "Root", "Mid", "Leaf"), view("b", "general-view", "Root", "Mid", "Leaf")];
    assert.deepEqual(outline(buildTree(views)), ["+ Root › Mid › Leaf (2)", "  - a", "  - b"]);
    const [group] = buildTree(views);
    assert.equal(group.type === "package" && group.path, "Root::Mid::Leaf");
    assert.deepEqual(ancestorPaths(views[0]), ["Root", "Root::Mid", "Root::Mid::Leaf"]);
  });

  it("identifies groups by qualified name, so equal names in other packages stay apart", () => {
    const views = [
      view("x", "general-view", "A", "Views"),
      view("y", "general-view", "A", "Views"),
      view("z", "general-view", "B", "Views"),
      view("w", "general-view", "B", "Views"),
    ];
    assert.deepEqual(outline(buildTree(views)), ["+ A › Views (2)", "  - x", "  - y", "+ B › Views (2)", "  - w", "  - z"]);
  });

  it("orders numbered packages as numbers", () => {
    const views = ["10_B", "9_A", "100_C"].flatMap((name) => [view(`${name}1`, "general-view", name), view(`${name}2`, "general-view", name)]);
    assert.deepEqual(
      buildTree(views).map((node) => (node.type === "package" ? node.label : "")),
      ["9_A", "10_B", "100_C"],
    );
  });

  it("finds views by name, package and kind, ignoring accents and case", () => {
    const names = (query: string) => searchViews(portao, query).map((match) => match.view.name);
    assert.deepEqual(names("req"), ["requisitos"]);
    // Every word must match: the package, then a word of the name.
    assert.deepEqual(names("portao estados"), ["estadosPortao"]);
    // A name match ranks above a package match: every view here is in PortaoEletronico.
    assert.deepEqual(names("PORTÃO").slice(0, 2), ["ibdPortao", "estadosPortao"]);
    assert.equal(names("PORTÃO").length, 6);
    // A kind by its label or its usual abbreviation.
    assert.deepEqual(names("ibd"), ["ibdPortao"]);
    assert.deepEqual(names("stm"), ["estadosPortao"]);
    assert.deepEqual(names("behavior"), ["estadosPortao", "fluxoAbertura"]);
    assert.deepEqual(names("xyz"), []);
  });

  it("ranks a name's start above a word start above its middle, and scattered letters last", () => {
    const views = [view("cabine", "general-view"), view("ab", "general-view"), view("minhaAbertura", "general-view"), view("arvoreBase", "general-view")];
    assert.deepEqual(
      searchViews(views, "ab").map((match) => match.view.name),
      ["ab", "minhaAbertura", "cabine", "arvoreBase"],
    );
  });

  it("marks the matched letters of the name", () => {
    const fluxo = view("fluxoAbertura", "action-flow-view");
    assert.deepEqual(matchView(fluxo, "abert")?.marks, [[5, 10]]);
    assert.deepEqual(matchView(fluxo, "fab")?.marks, [[0, 1], [5, 7]]);
    // Accents normalize per character, so the marks stay on the authored name.
    assert.deepEqual(matchView(view("visãoGeral", "general-view"), "geral")?.marks, [[5, 10]]);
    assert.equal(matchView(fluxo, "")?.score, 0);
  });

  it("lists the workspace elements a view draws, once each, without library ones", () => {
    const product = {
      documents: [
        { uri: "file:///lib/Actions.sysml", sourceDomain: "standard-library" },
        { uri: "file:///w/model.sysml", sourceDomain: "workspace" },
      ],
      sources: [
        { document: 0, range: [1, 2, 1, 7] },
        { document: 1, range: [10, 4, 10, 9] },
        { document: 1, range: [12, 8, 12, 13] },
      ],
      projection: {
        nodes: [{ source: 0 }, { source: 1 }, { source: 2 }, { source: 1 }],
      },
    } as unknown as DiagramProduct;
    assert.deepEqual(shownElements(product), [
      { uri: "file:///w/model.sysml", range: [10, 4, 10, 9] },
      { uri: "file:///w/model.sysml", range: [12, 8, 12, 13] },
    ]);
  });
});

describe("fork view picker: follow the cursor", () => {
  const uri = "file:///w/model.sysml";
  const index = new ShownIndex();
  // `part def Motor` at line 10, its port `energia` at line 12; `Portao` at line 2.
  index.add(uri, [10, 13, 10, 18], "h:ibd");
  index.add(uri, [10, 13, 10, 18], "h:general");
  index.add(uri, [10, 13, 10, 18], "h:general");
  index.add(uri, [12, 13, 12, 20], "h:ibd");
  index.add("file:///w/other.sysml", [10, 13, 10, 18], "h:other");
  const motor = { name: "Motor", line: 10, start: 13, end: 18 };
  const energia = { name: "energia", line: 12, start: 13, end: 20 };
  const corpo = { name: "corpo", line: 14, start: 8, end: 13 };
  const portao = { name: "Portao", line: 2, start: 9, end: 15 };

  it("follows the innermost declaration a view shows, with every view showing it once", () => {
    assert.deepEqual(followedElement(index, uri, [energia, motor, portao]), { element: "energia", handles: ["h:ibd"] });
    assert.deepEqual(followedElement(index, uri, [motor, portao]), { element: "Motor", handles: ["h:general", "h:ibd"] });
  });

  it("climbs to the enclosing declaration when no view shows the innermost one", () => {
    assert.deepEqual(followedElement(index, uri, [corpo, motor, portao]), { element: "Motor", handles: ["h:general", "h:ibd"] });
  });

  it("names the declaration but lists no views when no view shows any of the chain", () => {
    assert.deepEqual(followedElement(index, uri, [portao]), { element: "Portao", handles: [] });
    assert.deepEqual(followedElement(index, uri, []), { element: null, handles: [] });
  });

  it("matches only the same document, line and name span", () => {
    assert.deepEqual(index.showing(uri, { name: "Motor", line: 10, start: 0, end: 12 }), []);
    assert.deepEqual(index.showing(uri, { name: "Motor", line: 11, start: 13, end: 18 }), []);
    assert.deepEqual(index.showing("file:///w/third.sysml", motor), []);
  });
});
