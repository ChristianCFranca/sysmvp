// The reading direction of a view: left to right or top to bottom. Each view kind lays out in
// its own natural direction (`elk.direction` of its content: an action flow and an
// interconnection view run left to right, a general view and a state machine top to bottom).
// A reader can ask for the other one, for a portrait page for instance: the scene is then
// mirrored across its diagonal before layout. Directions, port sides, port ratios, minimum
// sizes and side-specific spacings swap, so a module's layout rules (an action's equal port
// rows, ports on the sides of a part) turn with the flow instead of being written twice.
import type { SceneContent, SceneNode, ScenePort, Side } from "./scene.ts";

export type Orientation = "horizontal" | "vertical";

/** The orientation an `elk.direction` reads in; ELK's default direction is RIGHT. */
export function orientationOf(direction: string | undefined): Orientation {
  return direction === "DOWN" || direction === "UP" ? "vertical" : "horizontal";
}

const SIDE_ACROSS_DIAGONAL: Record<Side, Side> = { west: "north", north: "west", east: "south", south: "east" };
const DIRECTION_ACROSS_DIAGONAL: Record<string, string> = { RIGHT: "DOWN", DOWN: "RIGHT", LEFT: "UP", UP: "LEFT" };

function mirrorOptions(options: Record<string, string> | undefined): Record<string, string> | undefined {
  if (!options) return options;
  const mirrored: Record<string, string> = {};
  for (const [key, value] of Object.entries(options)) {
    if (key === "elk.direction") mirrored[key] = DIRECTION_ACROSS_DIAGONAL[value] ?? value;
    else if (key === "elk.spacing.portsSurrounding") {
      // `[top=a,left=b,bottom=c,right=d]`: top and left swap, bottom and right swap.
      mirrored[key] = value.replace(/\b(top|left|bottom|right)=/g, (_, side: string) =>
        `${{ top: "left", left: "top", bottom: "right", right: "bottom" }[side]}=`);
    } else mirrored[key] = value;
  }
  return mirrored;
}

/**
 * Ports of a box drawn with others inside, turned with the flow: in on top, out at the bottom.
 * A box that gathers its ports at the start of a side (an action drawn with its flow inside,
 * whose control ports keep clear of its centred name) keeps them at the left end of the side;
 * any other box lets ELK spread them along it, in line with what they connect to. elkjs 0.12
 * fails on such a box with ports on its west or east side across a downward flow, and on a
 * fixed port order there, so the ports keep only their sides.
 */
function containerPortOptions(options: Record<string, string> | undefined, offset: string | undefined): Record<string, string> {
  const { "elk.portConstraints": _constraint, "elk.portAlignment.default": alignment, "elk.spacing.portsSurrounding": _surrounding, ...rest } = options ?? {};
  return {
    ...rest,
    "elk.portConstraints": "FIXED_SIDE",
    ...(alignment ? { "elk.portAlignment.default": alignment } : {}),
    ...(alignment && offset ? { "elk.spacing.portsSurrounding": `[top=0,left=${offset},bottom=0,right=0]` } : {}),
  };
}

function mirrorPort(port: ScenePort): ScenePort {
  // A port without a side goes where its direction puts it (in before out along the flow).
  const side = port.side ?? (port.direction === "in" ? "west" : port.direction === "out" ? "east" : undefined);
  return {
    ...port,
    ...(side ? { side: SIDE_ACROSS_DIAGONAL[side] } : {}),
    ...(port.ratio ? { ratio: { x: port.ratio.y, y: port.ratio.x } } : {}),
  };
}

function mirrorNode(node: SceneNode): SceneNode {
  const container = node.children.length > 0;
  const ports = node.ports.map(mirrorPort);
  // ELK orders FIXED_ORDER ports clockwise; a mirror turns clockwise into counter-clockwise.
  const fixedOrder = node.layoutOptions?.["elk.portConstraints"] === "FIXED_ORDER";
  const offset = node.layoutOptions?.["elk.spacing.portsSurrounding"]?.match(/left=(\d+)/)?.[1];
  const { minWidth, minHeight, ...rest } = node;
  return {
    ...rest,
    ...(minHeight !== undefined ? { minWidth: minHeight } : {}),
    ...(minWidth !== undefined ? { minHeight: minWidth } : {}),
    turned: !node.turned,
    ports: fixedOrder && !container ? ports.reverse() : ports,
    children: node.children.map(mirrorNode),
    layoutOptions: container && ports.length > 0 ? containerPortOptions(node.layoutOptions, offset) : mirrorOptions(node.layoutOptions),
  };
}

/** `content` laid out to read in `orientation`; unchanged when that is its natural one. */
export function orientContent<T extends SceneContent>(content: T, orientation: Orientation | undefined): T & { orientation: Orientation } {
  const natural = orientationOf(content.layoutOptions?.["elk.direction"]);
  if (!orientation || orientation === natural) return { ...content, orientation: natural };
  return {
    ...content,
    nodes: content.nodes.map(mirrorNode),
    edges: content.edges.map((edge) => ({ ...edge, turned: !edge.turned })),
    layoutOptions: { ...mirrorOptions(content.layoutOptions), "elk.direction": orientation === "vertical" ? "DOWN" : "RIGHT" },
    orientation,
  };
}
