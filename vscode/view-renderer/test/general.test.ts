import { describe, expect, it } from "vitest";
import { buildScene, createDefaultRegistry, renderView, type SceneNode } from "../src/index.ts";
import { walkNodes } from "../src/scene.ts";
import { DECOMPOSITION_DEPTH } from "../src/kinds/general.ts";
import { fixture, measurer } from "./support.ts";

const registry = createDefaultRegistry();
const text = (line: { text: string }[]) => line.map((part) => part.text).join("");

function sceneOf(name: string) {
  const input = fixture(name);
  const scene = buildScene(input, registry);
  const nodes = input.product.projection.nodes;
  const byName = (name: string, metaclass?: string): SceneNode => {
    const found = [...walkNodes(scene.nodes)].filter((node) => {
      const product = nodes[node.ref!.node!];
      return product.name === name && (!metaclass || product.metaclass === metaclass);
    });
    expect(found, name).toHaveLength(1);
    return found[0];
  };
  const edgesBetween = (source: SceneNode, target: SceneNode) => scene.edges.filter((edge) => edge.source === source.id && edge.target === target.id);
  return { scene, byName, edgesBetween, nodes };
}

describe("the general view", () => {
  it("draws composite and reference part usages under their owner with diamonds", () => {
    const { byName, edgesBetween } = sceneOf("general-structure");
    const vehicle = byName("Vehicle");
    expect(edgesBetween(vehicle, byName("wheels")).map((edge) => edge.style)).toEqual(["composite-membership"]);
    expect(edgesBetween(vehicle, byName("engine")).map((edge) => edge.style)).toEqual(["composite-membership"]);
    expect(edgesBetween(vehicle, byName("driver")).map((edge) => edge.style)).toEqual(["noncomposite-membership"]);
    // Decomposed usages leave the owner's compartments; attributes stay as lines.
    const titles = vehicle.compartments.map((compartment) => compartment.title);
    expect(titles).toEqual(["attributes"]);
    expect(vehicle.compartments[0].lines.map(text)).toEqual(["mass : Mass", "gear : Gear"]);
  });

  it("draws each type relationship of 8.2.3.6 with its own glyph, between drawn nodes only", () => {
    const { byName, edgesBetween, scene } = sceneOf("general-packages");
    expect(edgesBetween(byName("Car"), byName("Vehicle")).map((edge) => edge.style)).toEqual(["subclassification"]);
    expect(edgesBetween(byName("engine"), byName("Engine")).map((edge) => edge.style)).toEqual(["feature-typing"]);
    expect(edgesBetween(byName("chauffeur"), byName("owner")).map((edge) => edge.style)).toEqual(["reference-subsetting"]);
    expect(edgesBetween(byName("myCar"), byName("Car")).map((edge) => edge.style)).toEqual(["feature-typing"]);
    // Inherited copies are not drawn, so their typing edges are not either: one edge per pair.
    const keys = scene.edges.map((edge) => `${edge.style}:${edge.source}>${edge.target}`);
    expect(new Set(keys).size).toBe(keys.length);
  });

  it("writes subsetting and redefinition in the feature line when an end is not drawn", () => {
    const { byName } = sceneOf("general-structure");
    const car = byName("Car");
    expect(car.compartments.flatMap((compartment) => compartment.lines).map(text)).toEqual([":>> mass"]);
    expect(text(byName("frontWheels").header[1])).toBe("frontWheels [2] :> wheels");
  });

  it("shows inherited members on the drawn general type instead of repeating them", () => {
    const { byName } = sceneOf("general-structure");
    // Car specializes the drawn Vehicle: no inherited (^) lines.
    expect(byName("Car").compartments.flatMap((compartment) => compartment.lines).some((line) => line[0]?.text === "^")).toBe(false);
    // frontWheels subsets a feature that is not drawn: its inherited members are listed with ^.
    const inherited = byName("frontWheels").compartments.flatMap((compartment) => compartment.lines).map(text);
    expect(inherited).toEqual(["^diameter : Real", "^hub : Hub"]);
  });

  it("writes a feature line as it was declared: name, relationships and value, in the order of the text", () => {
    const { byName } = sceneOf("features-airfield");
    const [attributes] = byName("GrassStrip").compartments;
    expect(attributes.lines.map(text)).toEqual([
      "zone : String",
      ":>> surface = SurfaceKind::grass",
      ":>> length = 600 [m]",
      'strip :>> designator = "09  27"',
      ":>> isLit default false",
      ":>> wear := 0.0",
      "mass :> ISQBase::mass default = 12000 [kg]",
      "usableLength : LengthValue = if isLit ? length - 60 [m] else length - 120…",
    ]);
    expect(byName("Runway").compartments[0].lines.map(text)).toEqual([
      "designator : String",
      "length : LengthValue",
      "width : LengthValue",
      "surface : SurfaceKind",
      "isLit : Boolean",
      "wear : Real",
    ]);
  });

  it("lists inherited features first in the one compartment of their kind when the general type is not drawn", () => {
    const { byName } = sceneOf("features-strip");
    const strip = byName("GrassStrip");
    expect(text(strip.header[1])).toBe("GrassStrip :> Runway");
    expect(strip.compartments.map((compartment) => compartment.title)).toEqual(["attributes", "ports", "actions"]);
    const [attributes, ports, actions] = strip.compartments.map((compartment) => compartment.lines.map(text));
    expect(attributes.slice(0, 3)).toEqual(["^width : LengthValue", "zone : String", ":>> surface = SurfaceKind::grass"]);
    expect(ports).toEqual(["^supply : PowerPort", "backup : ~PowerPort", ":>> radio : PowerPort"]);
    expect(actions).toEqual(["^inspect", "mow"]);
  });

  it("leaves the implicit conjugate of a port definition out of its compartments", () => {
    const { byName, nodes } = sceneOf("features-airfield");
    expect(nodes.some((node) => node.name === "~PowerPort")).toBe(true);
    expect(byName("PowerPort").compartments.map((compartment) => compartment.title)).toEqual(["items"]);
  });

  it("titles enumeration literals `enums` and leaves annotations out of compartments", () => {
    const { byName, scene } = sceneOf("general-structure");
    const gear = byName("Gear");
    expect(gear.compartments.map((compartment) => compartment.title)).toEqual(["enums"]);
    expect(gear.compartments[0].lines.map(text)).toEqual(["park", "drive", "reverse"]);
    for (const node of walkNodes(scene.nodes)) {
      for (const line of node.compartments.flatMap((compartment) => compartment.lines)) expect(text(line)).not.toMatch(/^\^?(doc|comment|metadata)$/);
    }
  });

  it("says in a `metadata` compartment what the annotations of a part say (7.27.1, Table 26)", () => {
    const { byName } = sceneOf("station-metadata");
    const metadata = (name: string) => byName(name).compartments.find((compartment) => compartment.title === "metadata")?.lines.map(text);
    expect(metadata("chosen")).toEqual(["Rationale", '  text = "The certified sensor keeps the review short, and its price fits the budget of the airfield."']);
    // A marker has only its name to say.
    expect(metadata("spare")).toEqual(["Issue", '  text = "Its supplier has not confirmed the delivery."', "Marker"]);
  });

  it("nests package members in a package with its name in the tab, without import boxes", () => {
    const { byName, scene, nodes } = sceneOf("general-packages");
    const fleet = byName("Fleet");
    expect(fleet.shape).toBe("package-with-name-in-tab");
    expect(fleet.header.map(text)).toEqual(["Fleet"]);
    expect(fleet.children.map((child) => nodes[child.ref!.node!].name)).toEqual(["myCar", "owner", "chauffeur"]);
    expect([...walkNodes(scene.nodes)].some((node) => nodes[node.ref!.node!].metaclass.endsWith("Import"))).toBe(false);
    expect(scene.layoutOptions["elk.hierarchyHandling"]).toBe("INCLUDE_CHILDREN");
  });

  it("keeps the lines that enter a package off the name in its tab", async () => {
    for (const name of ["general-packages", "packages-both-ways", "packages-dot-elsewhere", "requirement-frame-into-package"]) {
      const { layout } = await renderView(fixture(name), { registry, measure: measurer, theme: "light" });
      const packages = layout.nodes.filter((placed) => placed.node.shape === "package-with-name-in-tab");
      expect(packages.length, name).toBeGreaterThan(0);
      for (const { box, node } of packages) {
        const right = box.x + measurer.lineWidth(node.header[0]);
        for (const { points } of layout.edges) {
          const crossed = points.slice(1).some((point, index) => {
            const before = points[index];
            return Math.max(point.x, before.x) >= box.x && Math.min(point.x, before.x) <= right && Math.min(point.y, before.y) < box.y + 10 && Math.max(point.y, before.y) > box.y + 10;
          });
          expect(crossed, `${name} ${text(node.header[0])}`).toBe(false);
        }
      }
    }
  });

  it("draws the redefinition of a feature that other parts in the view inherit (7.6.5, Table 4)", () => {
    // `front` and `rear` have the pedals of `Bike` too. `Unicycle` redefines those of `Bike`.
    const drawn = sceneOf("redefinition-drawn");
    const [redefining, redefined] = ["Unicycle", "Bike"].map((owner) => {
      const membership = drawn.scene.edges.find((edge) => edge.style === "composite-membership" && edge.source === drawn.byName(owner).id)!;
      return [...walkNodes(drawn.scene.nodes)].find((node) => node.id === membership.target)!;
    });
    expect(text(redefining.header[1])).toBe("pedals [1]");
    expect(text(redefined.header[1])).toBe("pedals : Pedal [1..2]");
    expect(drawn.edgesBetween(redefining, redefined).map((edge) => edge.style)).toEqual(["redefinition"]);
    // Without `Bike` in the view, neither of the inherited pedals is the one that is redefined.
    const outside = sceneOf("redefinition-outside");
    expect(text(outside.byName("pedals").header[1])).toBe("pedals [1] :>> pedals");
    expect(outside.scene.edges.some((edge) => edge.style === "redefinition")).toBe(false);
  });

  it("draws one labelled line per flow, however many run between the same two boxes (8.2.3.16)", async () => {
    const { byName, edgesBetween, scene } = sceneOf("general-flows");
    const between = (source: string, target: string) => edgesBetween(byName(source), byName(target)).map((edge) => [edge.style, ...edge.labels.map((label) => text(label.line))]);
    expect(between("controller", "gardener")).toEqual([["flow", "Reading"], ["flow", "Warning"]]);
    expect(between("controller", "siren")).toEqual([["succession-flow", "alarm of Warning"]]);
    expect(between("sky", "controller")).toEqual([["flow", "Light"]]);
    expect(scene.edges.filter((edge) => ["flow", "succession-flow"].includes(edge.style))).toHaveLength(6);
  });

  it("ends every flow in a filled head at the box it goes to", async () => {
    for (const orientation of ["vertical", "horizontal"] as const) {
      const { layout, svg } = await renderView(fixture("general-flows"), { registry, measure: measurer, theme: "light", orientation });
      for (const { edge, points } of layout.edges.filter((placed) => ["flow", "succession-flow"].includes(placed.edge.style))) {
        const group = svg.split('<g class="vr-edge ').find((part) => part.includes(`data-id="${edge.id}"`))!;
        const [, x, y] = group.match(/<path d="M(-?[\d.]+),(-?[\d.]+) [^"]*Z"/)!;
        const end = points[points.length - 1];
        expect(Math.hypot(Number(x) - end.x, Number(y) - end.y), `${orientation} ${edge.id}`).toBeLessThan(2);
      }
    }
  });

  it("stops decomposing below the depth limit", () => {
    const { byName, edgesBetween } = sceneOf("general-structure");
    expect(DECOMPOSITION_DEPTH).toBe(2);
    // Wheel (root) -> hub (level 1) is drawn.
    expect(edgesBetween(byName("Wheel"), byName("hub")).map((edge) => edge.style)).toEqual(["composite-membership"]);
  });

  it("paints the glyphs of every relationship style it uses", async () => {
    const { svg } = await renderView(fixture("general-packages"), { registry, measure: measurer, theme: "light" });
    for (const style of ["subclassification", "feature-typing", "reference-subsetting", "redefinition", "composite-membership", "noncomposite-membership"]) {
      if (style === "redefinition") continue; // drawn as text: its ends are compartment lines here
      expect(svg, style).toContain(`vr-edge-${style}`);
    }
    // Two dots for typing, four for reference subsetting.
    const group = (style: string) => svg.split(`vr-edge-${style}`)[1].split("</g>")[0];
    expect(group("feature-typing").match(/<circle/g)).toHaveLength(2);
    expect(group("reference-subsetting").match(/<circle/g)).toHaveLength(4);
  });
});

describe("a transparent export", () => {
  it("leaves the canvas unpainted and keeps every element", async () => {
    const input = fixture("general-structure");
    const painted = (await renderView(input, { registry, measure: measurer, theme: "light" })).svg;
    const transparent = (await renderView(input, { registry, measure: measurer, theme: "light", transparent: true })).svg;
    expect(painted).toContain('class="vr-canvas"');
    expect(transparent).not.toContain('class="vr-canvas"');
    expect(transparent.replace(/\n+/g, "\n")).toBe(painted.replace(/<rect class="vr-canvas"[^>]*\/>/, "").replace(/\n+/g, "\n"));
  });
});
