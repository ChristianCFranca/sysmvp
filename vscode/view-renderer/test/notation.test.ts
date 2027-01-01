import { describe, expect, it } from "vitest";
import { buildScene, createDefaultRegistry, renderView, type PlacedEdge, type PlacedNode, type SceneNode } from "../src/index.ts";
import { walkNodes } from "../src/scene.ts";
import { STATE_SHAPES } from "../src/kinds/state-transition.ts";
import { TOKENS } from "../src/tokens.ts";
import { fixture, measurer } from "./support.ts";

const registry = createDefaultRegistry();
const text = (line: { text: string }[]) => line.map((part) => part.text).join("");
const scenes = (name: string) => {
  const scene = buildScene(fixture(name), registry);
  return { scene, all: [...walkNodes(scene.nodes)] };
};
const headed = (nodes: SceneNode[], line: string) => nodes.find((node) => node.header.some((each) => text(each) === line))!;

describe("accept action nodes (8.2.3.17 accept-action-expression)", () => {
  const { all } = scenes("station-accepts");
  it("write what they wait for as the declaration does, whatever its form", () => {
    const expression = (name: string) => headed(all, name).header.map(text).at(-1);
    expect(expression("pause")).toBe("after 60 [s]");
    expect(expression("daily")).toBe("at noon");
    expect(expression("gust")).toBe("when wind > limit");
    expect(expression("receive")).toBe("reading : Reading via station.readings");
    // `accept Reading;` names a type, not a parameter (7.17.8).
    expect(expression("listen")).toBe("Reading");
    expect(headed(all, "after 5 [min]").header.map(text)).toEqual(["«accept action»", "after 5 [min]"]);
  });
  it("leave every other action as it was", () => {
    expect(headed(all, "publish : Publish").header.map(text)).toEqual(["«action»", "publish : Publish"]);
  });
});

describe("states (8.2.3.18)", () => {
  const { all } = scenes("station-modes");
  const compartments = (name: string) => headed(all, name).compartments.map(({ title, lines }) => [title, lines.map(text)]);
  it("list entry, do and exit actions of every form, and no line for an empty one", () => {
    expect(compartments("measuring")).toEqual([
      ["doc", ["Every reading is valid."]],
      [undefined, ["entry assign samples := 0", "do sampling : Watch", "exit action notify send new Report() via station.reports"]],
    ]);
    expect(compartments("degraded")).toEqual([[undefined, ["entry action", "do accept Reading"]]]);
    expect(compartments("idle")).toEqual([]);
  });
  it("show the text of their documentation, wrapped, and never as a member", async () => {
    expect(compartments("Modes")).toEqual([
      ["doc", ["The modes of the station, from switch-on to the first report. Only one is active at a time."]],
      ["attributes", ["samples : Integer"]],
      ["parts", ["ref station : Station"]],
      ["state transition", []],
    ]);
    const { svg } = await renderView(fixture("station-modes"), { registry, theme: "light", measure: measurer });
    expect(svg).toContain(">The modes of the station, from switch-on to the first<");
    expect(svg).toContain(">report. Only one is active at a time.<");
  });
  it("mark a parallel definition as they mark a parallel usage, and no other", () => {
    const monitoring = scenes("station-monitoring").scene.nodes[0];
    expect(monitoring.shape).toBe(STATE_SHAPES.stateDefinition);
    expect(monitoring.header.map(text)).toEqual(["«state def»", "Monitoring", "«parallel»"]);
    expect(headed(all, "Modes").header.map(text)).toEqual(["«state def»", "Modes"]);
    expect(headed(all, "Modes").shape).toBe(STATE_SHAPES.stateDefinition);
  });
});

describe("variants (Table 4 `«variant part»`)", () => {
  const { all } = scenes("station-choices");
  it("say so in the keyword line, and only where `variant` is written", () => {
    expect(headed(all, "cup : Sensor").header.map(text)[0]).toBe("«variant part»");
    expect(headed(all, "ultrasonic : UltrasonicSensor").header.map(text)[0]).toBe("«variant part»");
    expect(headed(all, "wind : Sensor").header.map(text)[0]).toBe("«variation part»");
    expect(headed(all, "rain : Sensor").header.map(text)[0]).toBe("«part»");
    // An enumerated value is a variant that may not write the keyword (7.8.2).
    expect(headed(all, "Site").compartments[0].lines.map(text)).toEqual(["airfield", "harbour"]);
  });
});

describe("the interior of a part that performs an action", () => {
  const { scene, all } = scenes("station-interior");
  it("keeps the connectors between ports and leaves out those between the action's parameters", () => {
    expect(all.map((node) => text(node.header[1]))).toEqual(["Station", "sensor : Sensor"]);
    expect(scene.edges).toHaveLength(1);
    expect(scene.notices ?? []).toEqual([]);
    expect(scene.frame.warnings).toEqual([]);
  });
});

describe("a line that crosses a box's header", () => {
  const placed = async (name: string, orientation?: "vertical") =>
    (await renderView(fixture(name), { registry, theme: "light", measure: measurer, orientation })).layout;
  /** The x interval of the widest header line, and the lines that cross the header's text. */
  const crossings = (node: PlacedNode, edges: readonly PlacedEdge[]) => {
    const width = Math.max(...node.node.header.map((line) => measurer.lineWidth(line)));
    const centre = node.headerCentre ?? node.box.x + node.box.width / 2;
    const bottom = node.box.y + node.node.header.reduce((sum, line) => sum + measurer.lineHeightOf(line), TOKENS.space.nodePadY);
    return edges.filter(({ points }) =>
      points.slice(1).some((point, index) => {
        const before = points[index];
        const top = Math.min(point.y, before.y);
        return top < bottom && Math.max(point.y, before.y) > node.box.y + TOKENS.space.nodePadY && Math.min(point.x, before.x) < centre + width / 2 && Math.max(point.x, before.x) > centre - width / 2;
      }),
    );
  };
  it("runs beside its name, in a box with room and in one without", async () => {
    // The pump station has several lines from its top ports; the station has one, in the middle.
    for (const name of ["solar-pump-station", "station-interior"]) {
      const layout = await placed(name, "vertical");
      for (const node of layout.nodes) {
        if (node.children.length > 0) expect(crossings(node, layout.edges), name).toEqual([]);
        if (node.headerCentre !== undefined) {
          const half = Math.max(...node.node.header.map((line) => measurer.lineWidth(line))) / 2;
          expect(node.headerCentre - half).toBeGreaterThan(node.box.x);
          expect(node.headerCentre + half).toBeLessThan(node.box.x + node.box.width);
        }
      }
    }
    expect((await placed("station-interior", "vertical")).nodes[0].headerCentre).toBeDefined();
  });
  it("leaves the name in the middle when no line crosses it", async () => {
    expect((await placed("station-interior")).nodes[0].headerCentre).toBeUndefined();
  });
});
