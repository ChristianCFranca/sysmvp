// Renders a view input (`spec42 diagram <model> --view <name> --format view-input`) to SVG.
//   node src/cli.ts <view-input.json> [--theme light|dark] [--orientation horizontal|vertical] [--embed-fonts] [--csv] [--event-names] [--event name] [-o out.svg]
// A Grid View, or any view that `asElementTable` renders, is a table: it is written as an SVG of the table, or with --csv as CSV. The names of
// all the events of a Sequence View come with --event-names, and --event marks the others against
// one of them: before it, after it or free.
import { readFileSync, writeFileSync } from "node:fs";
import { buildGrid, buildSequence, createMeasurer, createDefaultRegistry, DEFAULT_SEQUENCE_OPTIONS, drawSequence, gridToCsv, gridToSvg, isTable, parseViewInput, renderView, TOKENS, type ThemeName } from "./index.ts";
import { fontFaceCss, loadFontBuffers } from "./fonts-node.ts";

const args = process.argv.slice(2);
const option = (name: string) => {
  const index = args.indexOf(name);
  return index >= 0 ? args[index + 1] : undefined;
};
const file = args.find((arg, index) => !arg.startsWith("-") && !["--theme", "--orientation", "--event", "-o"].includes(args[index - 1] ?? ""));
if (!file) {
  console.error("usage: node src/cli.ts <view-input.json> [--theme light|dark] [--orientation horizontal|vertical] [--embed-fonts] [--csv] [--event-names] [--event name] [-o out.svg]");
  process.exit(2);
}
const theme = (option("--theme") ?? "light") as ThemeName;
if (theme !== "light" && theme !== "dark") {
  console.error(`unknown theme ${theme}`);
  process.exit(2);
}
const orientation = option("--orientation");
if (orientation !== undefined && orientation !== "horizontal" && orientation !== "vertical") {
  console.error(`unknown orientation ${orientation}`);
  process.exit(2);
}
const input = parseViewInput(JSON.parse(readFileSync(file, "utf8")));
const output = option("-o");
const write = (text: string) => (output ? writeFileSync(output, text) : process.stdout.write(text));
const measure = createMeasurer(TOKENS, loadFontBuffers());
const embedded = args.includes("--embed-fonts") ? fontFaceCss(TOKENS) : undefined;
if (isTable(input)) {
  const grid = buildGrid(input);
  write(args.includes("--csv") ? gridToCsv(grid) : gridToSvg(grid, { measure, theme, fontFaceCss: embedded }));
} else if (input.product.projection.kind === "sequence-view") {
  const model = buildSequence(input);
  const name = option("--event");
  const { nodes } = input.product.projection;
  // A lifeline is written `<P-1> pump` on the diagram, and named `pump` here.
  const qualified = ({ name, lifeline }: { name: string; lifeline: number }) => `${nodes[model.lifelines[lifeline].node].name || model.lifelines[lifeline].name}.${name}`;
  const chosen = model.events.filter((event) => name !== undefined && [event.name, qualified(event)].includes(name));
  if (name !== undefined && chosen.length !== 1) {
    console.error(chosen.length === 0 ? `no event ${name}` : `more than one event ${name}: name its lifeline too, as in ${qualified(chosen[0])}`);
    process.exit(2);
  }
  const view = { ...DEFAULT_SEQUENCE_OPTIONS, names: args.includes("--event-names") ? "all" : "telling", event: chosen[0]?.key ?? null } as const;
  write(drawSequence(model, { measure, theme, fontFaceCss: embedded, view, repeatNames: true }).svg);
} else {
  write((await renderView(input, { registry: createDefaultRegistry(), measure, theme, orientation, fontFaceCss: embedded })).svg);
}
