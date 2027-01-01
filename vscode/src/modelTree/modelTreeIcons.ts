// The icons of the model tree, drawn on a 16 by 16 grid.
//
// A definition and its usages have one shape, filled for the definition. A reference is dashed, as
// in the graphical notation (SysML 8.2.3). The shape is the symbol the notation gives an element,
// where it gives one. The colour is that of the element's family.

export type Form = "definition" | "usage" | "reference";

type Family = "neutral" | "structure" | "value" | "link" | "behaviour" | "requirement" | "case" | "view";

/** One colour for each family, for light and dark themes. */
const PALETTE: Record<Family, { light: string; dark: string }> = {
  neutral: { light: "#5a5a5a", dark: "#c5c5c5" },
  structure: { light: "#0067b8", dark: "#5fb3f9" },
  value: { light: "#8a6500", dark: "#e6c35c" },
  link: { light: "#b3206b", dark: "#f28bb0" },
  behaviour: { light: "#b84d00", dark: "#f0965a" },
  requirement: { light: "#2c7a1f", dark: "#8ccf7e" },
  case: { light: "#6a3fc0", dark: "#b79af0" },
  view: { light: "#00796b", dark: "#4ec9b0" },
};

type Point = readonly [number, number];

/** The sides of a closed shape as dashes, each corner whole. A dash pattern of SVG would break the
 * corners wherever the lengths of the sides put its gaps. */
function dashes(corners: readonly Point[]): string {
  const GAP = 0.65;
  const sides = corners.map(([x, y], index) => {
    const [toX, toY] = corners[(index + 1) % corners.length];
    const length = Math.hypot(toX - x, toY - y);
    // A side is a dash at each corner and `between` more, with gaps of `GAP` dashes.
    const dashWith = (between: number) => length / (2 + between + GAP * (between + 1));
    const between = [0, 1, 2, 3].reduce((best, next) => (Math.abs(dashWith(next) - 2.1) < Math.abs(dashWith(best) - 2.1) ? next : best));
    const dash = dashWith(between);
    const at = (distance: number) => `${round(x + ((toX - x) * distance) / length)} ${round(y + ((toY - y) * distance) / length)}`;
    const starts = Array.from({ length: between }, (_, place) => (place + 1) * dash * (1 + GAP));
    return { first: at(dash), last: at(length - dash), middle: starts.map((start) => `M${at(start)}L${at(start + dash)}`).join("") };
  });
  return corners
    .map((corner, index) => `M${sides.at(index - 1)?.last}L${corner.join(" ")}L${sides[index].first}${sides[index].middle}`)
    .join("");
}

const round = (value: number) => Number(value.toFixed(2));

const fill = (form: Form) => (form === "definition" ? ` fill="currentColor" fill-opacity=".45"` : "");
/** A closed shape with straight sides. */
const polygon = (form: Form, ...corners: Point[]) =>
  form === "reference"
    ? `<path d="${dashes(corners)}" stroke-linecap="butt"/>`
    : `<path d="M${corners.map((corner) => corner.join(" ")).join("L")}z"${fill(form)}/>`;
const box = (form: Form, x: number, y: number, width: number, height: number) =>
  polygon(form, [x, y], [round(x + width), y], [round(x + width), round(y + height)], [x, round(y + height)]);
/** A closed curve, in `dashes` dashes when it is a reference. */
const curve = (form: Form, path: string, dashes: number) =>
  `<path d="${path}"${form === "reference" ? ` pathLength="${dashes * 2}" stroke-dasharray="1.2 .8" stroke-dashoffset=".6" stroke-linecap="butt"` : fill(form)}/>`;
const circle = (x: number, y: number, radius: number, form: Form = "usage") =>
  curve(form, `M${round(x - radius)} ${y}a${radius} ${radius} 0 1 1 ${radius * 2} 0a${radius} ${radius} 0 1 1 ${-radius * 2} 0z`, 10);
const line = (path: string) => `<path d="${path}"/>`;
const solid = (path: string) => `<path d="${path}" fill="currentColor"/>`;
const dot = (x: number, y: number, radius: number) => `<circle cx="${x}" cy="${y}" r="${radius}" fill="currentColor" stroke="none"/>`;

interface Shape {
  family: Family;
  draw(form: Form): string;
}

const shapes = {
  package: { family: "neutral", draw: () => polygon("definition", [1.8, 13.2], [1.8, 3.2], [6.8, 3.2], [6.8, 5.5], [14.2, 5.5], [14.2, 13.2]) + line("M1.8 5.5h5") },
  library: { family: "neutral", draw: () => polygon("definition", [1.8, 13.2], [1.8, 3.2], [6.8, 3.2], [6.8, 5.5], [14.2, 5.5], [14.2, 13.2]) + line("M1.8 5.5h5M5.5 8v3M8 8v3M10.5 8v3") },
  part: { family: "structure", draw: (form) => box(form, 1.8, 3.2, 12.4, 9.6) },
  reference: { family: "structure", draw: () => box("reference", 1.8, 3.2, 12.4, 9.6) },
  item: { family: "structure", draw: (form) => polygon(form, [8, 1.7], [13.5, 4.8], [13.5, 11.2], [8, 14.3], [2.5, 11.2], [2.5, 4.8]) + line("M2.7 4.9L8 7.9l5.3-3M8 7.9v6.2") },
  occurrence: { family: "structure", draw: (form) => box(form, 3, 1.8, 10, 4.6) + line("M8 7.6v1.6M8 10.8v1.6M8 14v.3") },
  attribute: { family: "value", draw: (form) => box(form, 1.5, 4.8, 13, 6.4) + line("M4.6 5v2.4M8 5v3.2M11.4 5v2.4") },
  enumeration: { family: "value", draw: (form) => box(form, 2.2, 2.2, 11.6, 11.6) + dot(5.2, 5.7, 0.85) + dot(5.2, 8, 0.85) + dot(5.2, 10.3, 0.85) + line("M7.6 5.7h3.4M7.6 8h3.4M7.6 10.3h3.4") },
  enumerationValue: { family: "value", draw: () => dot(5, 8, 1.9) + line("M8.6 8h4.4") },
  metadata: { family: "value", draw: (form) => box(form, 2.2, 2.2, 11.6, 11.6) + line("M6.7 5l-.8 6M10.1 5l-.8 6M5 6.9h6.2M4.8 9.2h6.2") },
  port: { family: "link", draw: (form) => line("M4.7 1.6v2.8M4.7 11.6v2.8") + box(form, 1.7, 5, 6, 6) + line("M9.8 8h4.4") },
  interface: { family: "link", draw: (form) => line("M3.9 1.8v3M3.9 11.2v3M12.1 1.8v3M12.1 11.2v3M6.3 8h3.4") + box(form, 1.6, 5.7, 4.6, 4.6) + box(form, 9.8, 5.7, 4.6, 4.6) },
  connection: { family: "link", draw: (form) => box(form, 1.5, 1.8, 5, 5) + box(form, 9.5, 9.2, 5, 5) + line("M4 7v4.7h5.3") },
  bind: { family: "link", draw: () => dot(2.4, 8, 1.3) + dot(13.6, 8, 1.3) + line("M5.2 6.4h5.6M5.2 9.6h5.6") },
  flow: { family: "link", draw: () => line("M1.5 8h7.5") + solid("M9 4.5L14.5 8 9 11.5z") },
  message: { family: "link", draw: () => line("M1.5 8h7.3M9 4.7L14.3 8 9 11.3z") },
  allocation: { family: "link", draw: (form) => box(form, 8.6, 3.4, 5.9, 9.2) + line("M1.4 8h5.2M4.5 5.7L6.8 8l-2.3 2.3") },
  dependency: { family: "link", draw: () => line("M1.6 8h1.7M5.3 8H7M9 8h1.7M10.8 4.7L14.2 8l-3.4 3.3") },
  action: { family: "behaviour", draw: (form) => box(form, 1.8, 2.8, 12.4, 10.4) + solid("M6.6 5.7v4.6l4-2.3z") },
  state: { family: "behaviour", draw: (form) => dot(2.7, 8, 1.5) + line("M4.2 8h1.6") + box(form, 6.1, 3.4, 8.3, 9.2) },
  transition: { family: "behaviour", draw: () => circle(3.5, 11.6, 1.9) + line("M3.5 9.5C3.5 5.7 6.5 4 12 4.3M9.6 1.9l2.7 2.4-2.4 2.7") },
  calculation: { family: "behaviour", draw: (form) => box(form, 2.2, 2.2, 11.6, 11.6) + line("M10.3 4.9C8.6 4.3 8 5 7.8 6.5l-.7 3.7c-.2 1.1-.7 1.5-1.7 1.2M5.8 7.5h4") },
  send: { family: "behaviour", draw: () => polygon("definition", [2, 3.8], [9.6, 3.8], [14, 8], [9.6, 12.2], [2, 12.2]) },
  accept: { family: "behaviour", draw: () => polygon("definition", [2, 3.8], [14, 3.8], [14, 12.2], [2, 12.2], [6, 8]) },
  assignment: { family: "behaviour", draw: () => dot(4, 5.9, 1.05) + dot(4, 10.1, 1.05) + line("M7.2 6.2h5.6M7.2 9.8h5.6") },
  loop: { family: "behaviour", draw: () => line("M12.9 6.3A5.3 5.3 0 1 0 13.3 8.9M13.3 2.9v3.6H9.7") },
  if: { family: "behaviour", draw: () => line("M1.7 8h4.1M5.8 8l4-4.2h3.8M5.8 8l4 4.2h3.8M11.8 2l1.9 1.8-1.9 1.8M11.8 10.4l1.9 1.8-1.9 1.8") },
  decision: { family: "behaviour", draw: () => polygon("definition", [8, 2], [14, 8], [8, 14], [2, 8]) },
  fork: { family: "behaviour", draw: () => `<rect x="1.5" y="6.7" width="13" height="2.6" fill="currentColor" stroke="none"/>` + line("M8 2v4M4.3 10.2v3.8M11.7 10.2v3.8") },
  join: { family: "behaviour", draw: () => `<rect x="1.5" y="6.7" width="13" height="2.6" fill="currentColor" stroke="none"/>` + line("M4.3 2v3.8M11.7 2v3.8M8 10v4") },
  terminate: { family: "behaviour", draw: () => circle(8, 8, 6) + line("M3.9 3.9l8.2 8.2M12.1 3.9l-8.2 8.2") },
  requirement: { family: "requirement", draw: (form) => box(form, 3, 1.7, 10, 12.6) + line("M5.5 5h5M5.4 9.4l1.8 1.8 3.4-3.7") },
  concern: { family: "requirement", draw: (form) => polygon(form, [1.8, 2.5], [14.2, 2.5], [14.2, 10.8], [7.6, 10.8], [4.6, 13.9], [4.6, 10.8], [1.8, 10.8]) + line("M8 4.7v2.3") + dot(8, 8.9, 0.8) },
  constraint: { family: "requirement", draw: (form) => box(form, 1.6, 2.2, 12.8, 11.6) + line("M6.5 4.6c-1.3 0-1.5.5-1.5 1.5S4.7 7.7 3.8 8c.9.3 1.2.9 1.2 1.9s.2 1.5 1.5 1.5M9.5 4.6c1.3 0 1.5.5 1.5 1.5s.3 1.6 1.2 1.9c-.9.3-1.2.9-1.2 1.9s-.2 1.5-1.5 1.5") },
  satisfy: { family: "requirement", draw: () => circle(5.7, 8, 4.5) + line("M3.6 8.2l1.5 1.5 2.7-3.2M10.2 8h4.5M12.5 5.8L14.7 8l-2.2 2.2") },
  objective: { family: "requirement", draw: () => circle(8, 8, 6.1) + circle(8, 8, 3.1) + dot(8, 8, 1) },
  subject: { family: "structure", draw: () => line("M1.8 5V2.2h3M11.2 2.2h3V5M14.2 11v2.8h-3M4.8 13.8h-3V11") + box("definition", 5.3, 5.7, 5.4, 4.6) },
  useCase: { family: "case", draw: (form) => box(form, 1.6, 1.6, 12.8, 12.8) + circle(8, 5, 1.3) + line("M8 6.4v3M5.7 7.6h4.6M6.1 11.8L8 9.4l1.9 2.4") },
  actor: { family: "case", draw: () => circle(8, 3.6, 2) + line("M8 5.7v4.3M4.4 7.4h7.2M4.7 14.3L8 10l3.3 4.3") },
  stakeholder: { family: "case", draw: () => circle(8, 4.7, 2.7) + line("M2.7 14c0-3.2 2.3-4.8 5.3-4.8s5.3 1.6 5.3 4.8z") },
  verification: { family: "case", draw: (form) => circle(8, 8, 6.2, form) + line("M5.1 8.2l2.1 2.1 3.8-4.3") },
  analysis: { family: "case", draw: (form) => box(form, 1.8, 2.2, 12.4, 11.6) + line("M5 10.9V8.6M8 10.9V5M11 10.9V7") },
  case: { family: "case", draw: (form) => box(form, 1.8, 2.2, 12.4, 11.6) + line("M6 11.4V4.8") + solid("M6 4.8l4.8 1.9L6 8.6z") },
  view: { family: "view", draw: (form) => box(form, 1.6, 2.4, 12.8, 11.2) + line("M1.8 5.9h4.4l1.4-1.4V2.6") + dot(5.3, 9.9, 1.15) + dot(10.7, 9.9, 1.15) + line("M6.4 9.9h3.2") },
  viewpoint: { family: "view", draw: (form) => curve(form, "M1.3 8C3 5 5.3 3.6 8 3.6S13 5 14.7 8C13 11 10.7 12.4 8 12.4S3 11 1.3 8z", 12) + circle(8, 8, 1.9) },
  rendering: { family: "view", draw: (form) => box(form, 1.8, 2.8, 12.4, 10.4) + line("M2.5 11.2l3.3-3.7 2.6 2.7 1.9-1.9 3.2 3.2") + dot(10.6, 5.7, 0.95) },
  import: { family: "neutral", draw: () => line("M8 1.8v7.4M5.1 6.6L8 9.5l2.9-2.9M2.3 10v3.7h11.4V10") },
  alias: { family: "neutral", draw: () => line("M2.5 13c0-5 3-7.4 10.5-7.4M9.9 2.3l3.4 3.3-3.4 3.3") },
  comment: { family: "neutral", draw: () => polygon("usage", [2.5, 2], [10.5, 2], [13.5, 5], [13.5, 14], [2.5, 14]) + line("M10.5 2v3h3M5.2 8h5.6M5.2 10.8h3.6") },
  kerml: { family: "neutral", draw: (form) => circle(8, 8, 5, form) },
} satisfies Record<string, Shape>;

export type Glyph = keyof typeof shapes;

export const GLYPHS = Object.keys(shapes) as Glyph[];

/** The icon as an SVG image. */
export function iconSvg(glyph: Glyph, form: Form, theme: "light" | "dark"): string {
  const { family, draw }: Shape = shapes[glyph];
  const colour = PALETTE[family][theme];
  return (
    `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16" width="16" height="16" fill="none" stroke="${colour}" stroke-width="1.25" stroke-linecap="round" stroke-linejoin="miter">` +
    `${draw(form).replace(/currentColor/g, colour)}</svg>`
  );
}
