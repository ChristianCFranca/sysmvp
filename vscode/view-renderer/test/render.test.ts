import { existsSync, readFileSync, writeFileSync } from "node:fs";
import path from "node:path";
import { describe, expect, it } from "vitest";
import { createDefaultRegistry, renderView, THEMES, TOKENS, type PlacedNode } from "../src/index.ts";
import { arrowOnRoute, cornerClearance } from "../src/paint/svg.ts";
import { fixture, fixtureNames, GOLDEN_DIR, measurer } from "./support.ts";

const registry = createDefaultRegistry();
/** Fixtures whose dark rendering is also pinned. */
const DARK_GOLDENS = new Set(["webshop-connections", "kettle-requirements", "satisfy-verdicts"]);
const render = (name: string, theme: "light" | "dark") => renderView(fixture(name), { registry, measure: measurer, theme });

const inside = (inner: { x: number; y: number; width: number; height: number }, outer: typeof inner, slack = 0.5) =>
  inner.x >= outer.x - slack && inner.y >= outer.y - slack && inner.x + inner.width <= outer.x + outer.width + slack && inner.y + inner.height <= outer.y + outer.height + slack;

describe("rendering", () => {
  it("is deterministic and writes only finite numbers", async () => {
    for (const name of fixtureNames()) {
      const first = await render(name, "light");
      const second = await render(name, "light");
      expect(second.svg, name).toBe(first.svg);
      expect(first.svg, name).not.toMatch(/NaN|Infinity|undefined/);
    }
  });

  it("keeps every node inside the frame and every child inside its owner", async () => {
    for (const name of fixtureNames()) {
      const { layout } = await render(name, "light");
      const check = (node: PlacedNode, owner: PlacedNode | undefined) => {
        expect(inside(node.box, owner?.box ?? layout.frame), `${name} ${node.node.id}`).toBe(true);
        if (owner) expect(node.box.y, `${name} ${node.node.id} below its owner's header`).toBeGreaterThanOrEqual(owner.box.y + owner.contentHeight - 0.5);
        node.children.forEach((child) => check(child, node));
      };
      layout.nodes.forEach((node) => check(node, undefined));
      expect(layout.nodes.every((node) => node.box.y >= layout.frame.y + layout.frameHeaderHeight), name).toBe(true);
    }
  });

  it("sits every port on its owner's border", async () => {
    const { layout } = await render("webshop-connections", "light");
    const ports: [PlacedNode, PlacedNode["ports"][number]][] = [];
    const walk = (node: PlacedNode) => {
      node.ports.forEach((port) => ports.push([node, port]));
      node.children.forEach(walk);
    };
    layout.nodes.forEach(walk);
    expect(ports).toHaveLength(30);
    for (const [owner, port] of ports) {
      const cx = port.box.x + port.box.width / 2;
      const cy = port.box.y + port.box.height / 2;
      const onVertical = Math.min(Math.abs(cx - owner.box.x), Math.abs(cx - owner.box.x - owner.box.width)) <= port.box.width;
      const onHorizontal = Math.min(Math.abs(cy - owner.box.y), Math.abs(cy - owner.box.y - owner.box.height)) <= port.box.height;
      expect(onVertical || onHorizontal, port.port.id).toBe(true);
      expect(port.labelBox, port.port.id).toBeDefined();
    }
  });

  it("routes every drawn edge", async () => {
    for (const name of fixtureNames()) {
      const { layout, scene } = await render(name, "light");
      expect(layout.edges).toHaveLength(scene.edges.length);
      for (const edge of layout.edges) expect(edge.points.length, `${name} ${edge.edge.id}`).toBeGreaterThanOrEqual(2);
    }
  });

  it("routes every edge along the axes, without a jump where it crosses the border of a box", async () => {
    for (const name of fixtureNames()) {
      for (const orientation of ["vertical", "horizontal"] as const) {
        const { layout } = await renderView(fixture(name), { registry, measure: measurer, theme: "light", orientation });
        for (const { edge, points } of layout.edges) {
          points.slice(1).forEach((point, index) => {
            const offAxis = Math.min(Math.abs(point.x - points[index].x), Math.abs(point.y - points[index].y));
            expect(offAxis, `${name} ${orientation} ${edge.id}`).toBeLessThanOrEqual(1);
          });
        }
      }
    }
  });

  it("stops every arrowhead and diamond at the border it meets, without painting over it", async () => {
    // A route ends on the middle of a border; a succession, on its anchor one pixel outside it.
    const touching = (TOKENS.stroke.edge + TOKENS.stroke.usage) / 2;
    const met = new Set<string>();
    for (const name of fixtureNames()) {
      const { layout, svg } = await render(name, "light");
      for (const { edge, points } of layout.edges) {
        const group = svg.split('<g class="vr-edge ').find((part) => part.includes(`data-id="${edge.id}"`)) ?? "";
        const glyphs = [...group.split("</g>")[0].matchAll(/<path d="([^"]*)"/g)].slice(1);
        const ends = [points[0], points[points.length - 1]];
        const distances = glyphs.flatMap(([, d]) => [...d.matchAll(/(-?[\d.]+),(-?[\d.]+)/g)].flatMap(([, x, y]) => ends.map((end) => Math.hypot(Number(x) - end.x, Number(y) - end.y))));
        if (distances.length === 0) continue;
        const expected = edge.style === "af-succession" ? touching - 1 : touching;
        expect(Math.min(...distances), `${name} ${edge.id}`).toBeGreaterThanOrEqual(expected - 0.02);
        if (Math.min(...distances) <= expected + 0.02) met.add(edge.style);
      }
    }
    expect([...met].sort()).toEqual(expect.arrayContaining(["af-flow", "af-succession", "composite-membership", "dependency", "feature-typing", "transition"]));
  });

  it("keeps every arrowhead, triangle and diamond on a straight stretch, clear of the bends of its line", async () => {
    const met = new Set<string>();
    for (const name of fixtureNames()) {
      for (const orientation of ["vertical", "horizontal"] as const) {
        const { svg } = await renderView(fixture(name), { registry, measure: measurer, theme: "light", orientation });
        for (const group of svg.split('<g class="vr-edge ').slice(1)) {
          const paths = [...group.matchAll(/<path [^>]*?d="([^"]*)"/g)].map(([, d]) => d);
          const line = paths.find((d) => d.includes("Q"));
          if (!line) continue;
          // Each rounded corner, by the two points where its curve starts and ends.
          const curves = [...line.matchAll(/L(-?[\d.]+),(-?[\d.]+) Q\S+ (-?[\d.]+),(-?[\d.]+)/g)].map((match) => match.slice(1).map(Number));
          for (const d of paths.filter((path) => !path.includes("Q"))) {
            const points = [...d.matchAll(/(-?[\d.]+),(-?[\d.]+)/g)].map(([, x, y]) => ({ x: Number(x), y: Number(y) }));
            if (points.length < 3) continue;
            const [xs, ys] = [points.map(({ x }) => x), points.map(({ y }) => y)];
            for (const [ax, ay, bx, by] of curves) {
              // The gap between the glyph's box and the curve's box.
              const gapX = Math.max(0, Math.min(ax, bx) - Math.max(...xs), Math.min(...xs) - Math.max(ax, bx));
              const gapY = Math.max(0, Math.min(ay, by) - Math.max(...ys), Math.min(...ys) - Math.max(ay, by));
              expect(Math.max(gapX, gapY), `${name} ${orientation} ${group.slice(0, 80)}`).toBeGreaterThanOrEqual(TOKENS.space.arrowBendGap - 0.02);
              met.add(group.slice("vr-edge-".length, group.indexOf('"')));
            }
          }
        }
      }
    }
    expect([...met].sort()).toEqual(expect.arrayContaining(["af-succession", "composite-membership", "dependency", "feature-typing", "flow", "succession-flow", "transition"]));
  });

  it("points the triangle of a flow the way the view reads, never along a jog", async () => {
    for (const orientation of ["vertical", "horizontal"] as const) {
      const { layout, svg } = await renderView(fixture("general-flows"), { registry, measure: measurer, theme: "light", orientation });
      const flows = layout.edges.filter(({ edge }) => ["flow", "succession-flow"].includes(edge.style));
      expect(flows).toHaveLength(5);
      expect(flows.some(({ points }) => points.length > 2)).toBe(true);
      for (const { edge } of flows) {
        const group = svg.split('<g class="vr-edge ').find((part) => part.includes(`data-id="${edge.id}"`))!;
        const triangle = [...group.matchAll(/<path d="M(-?[\d.]+),(-?[\d.]+) L(-?[\d.]+),(-?[\d.]+) L(-?[\d.]+),(-?[\d.]+) Z"/g)][0].slice(1).map(Number);
        const [tipX, tipY, ax, ay, bx, by] = triangle;
        const [dx, dy] = [tipX - (ax + bx) / 2, tipY - (ay + by) / 2];
        expect(orientation === "horizontal" ? dx : dy, `${orientation} ${edge.id}`).toBeCloseTo(TOKENS.arrow.filled.length, 1);
      }
    }
  });

  it("changes only colours between themes", async () => {
    const light = await render("webshop-connections", "light");
    const dark = await render("webshop-connections", "dark");
    const strip = (svg: string) => svg.replace(/#[0-9A-Fa-f]{6}|rgba\([^)]*\)|data-theme="\w+"/g, "");
    expect(strip(dark.svg)).toBe(strip(light.svg));
    expect(dark.svg).toContain(TOKENS.themes.dark.canvas);
  });

  it("matches the reviewed goldens", async () => {
    for (const name of fixtureNames()) {
      for (const theme of THEMES) {
        if (theme === "dark" && !DARK_GOLDENS.has(name)) continue;
        const { svg } = await render(name, theme);
        const golden = path.join(GOLDEN_DIR, `${name}.${theme}.svg`);
        if (process.env.UPDATE_GOLDENS === "1" || !existsSync(golden)) {
          if (process.env.CI === "true") throw new Error(`missing golden ${golden}`);
          writeFileSync(golden, svg);
        }
        expect(svg, golden).toBe(readFileSync(golden, "utf8"));
      }
    }
  });
});

describe("an arrow on a line", () => {
  const context = { tokens: TOKENS, measure: measurer };
  const length = TOKENS.arrow.filled.length;
  const place = (...points: [number, number][]) => arrowOnRoute(points.map(([x, y]) => ({ x, y })), length, context);
  const right = { x: 1, y: 0 };

  it("sits in the middle of a straight line", () => {
    expect(place([0, 0], [100, 0])).toEqual({ point: { x: 50, y: 0 }, direction: right });
  });

  it("moves past a short jog in the middle, towards the target", () => {
    const { point, direction } = place([0, 0], [50, 0], [50, 3], [100, 3]);
    expect(direction).toEqual(right);
    expect(point).toEqual({ x: 50 + cornerClearance(length, context), y: 3 });
  });

  it("stops before a bend its place in the middle would touch", () => {
    const { point, direction } = place([0, 0], [100, 0], [100, 60], [140, 60]);
    expect(direction).toEqual(right);
    expect(point).toEqual({ x: 100 - cornerClearance(length, context), y: 0 });
  });

  it("takes the longest stretch of a line with no room for it", () => {
    expect(place([0, 0], [10, 0], [10, 20], [20, 20])).toEqual({ point: { x: 10, y: 10 }, direction: { x: 0, y: 1 } });
  });
});

describe("tokens", () => {
  it("give both themes the same keys", () => {
    const keys = (value: unknown, prefix = ""): string[] =>
      typeof value === "object" && value !== null ? Object.entries(value).flatMap(([key, inner]) => keys(inner, `${prefix}${key}.`)) : [prefix];
    expect(keys(TOKENS.themes.dark)).toEqual(keys(TOKENS.themes.light));
  });
});
