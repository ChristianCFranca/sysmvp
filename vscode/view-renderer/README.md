# view-renderer

The fork's view renderer. It draws one SysML v2 view from two server outputs and nothing else:

- the **diagram product** of the view (`sysmvp/diagramPresentation`, or `sysmvp diagram --format json`):
  the canonical projection of the exposed elements, with typing, compartments, edges and sources;
- the **view specification** (`sysmvp/viewSpecification`, crate `views`): what the view usage
  exposes, filters and renders, and what the filters excluded or could not decide.

`sysmvp diagram <path> --view <Pkg::view> --format view-input` writes both as one file.

The renderer lays out and paints. It never evaluates a filter, resolves a name or decides
membership: the product and the specification are already the semantic answer (`AGENTS.md`,
"Rendering and presentation ... must not rediscover model semantics"). When a module needs a fact
the product does not carry, extend the product (or the `views` crate) and its contract instead.

## Pipeline

```
ViewInput ─► buildScene ─► Scene ─► layoutScene (elkjs) ─► PlacedScene ─► paintScene ─► SVG
            kind module +           text measured with                    shape, port and
            notations + frame       the embedded fonts                    edge painters + tokens
```

| File | Owns |
|---|---|
| `src/input.ts` | `ViewInput`, schema checks, `nodeSource` for navigation |
| `src/scene.ts` | the scene: nodes (header, compartments, children, ports), edges, frame |
| `src/registry.ts` | **the extension points** (below) |
| `src/generic.ts` | the generic scene every kind starts from: roots, nesting to a depth, ports, compartments, edges re-attached to the nearest drawn owner |
| `src/sequence/*` | the Sequence View, with a model, a layout and a painter of its own (below) |
| `src/frame.ts` | the `«view»` frame: title, `expose`/`filter`/`render` lines, selection summary, warnings |
| `src/layout/elk.ts` | ELK options and the conversion to absolute geometry |
| `src/layout/beside.ts` | the boxes drawn beside another one, outside the layers of ELK |
| `src/paint/*` | SVG painters: core shapes, ports, edge styles, the frame |
| `src/tokens.json` | design tokens: fonts, text roles, spacing, strokes, light and dark palettes |
| `src/core.ts` | core module: generic kinds and the default edge notation |
| `src/modules.ts` | `createDefaultRegistry()`: core first, then the six diagram modules |

### Sequence View

A Sequence View (SysML v2 8.2.3.9) is not a graph to lay out: a column is a lifeline and a row is
a moment. So it does not go through the scene and ELK:

```
ViewInput ─► buildSequence ─► SequenceModel ─► layoutSequence ─► SequenceLayout ─► drawSequence ─► SVG
```

The rows, their order and the contradictions come from the product (`sequence` in the projection);
the layout only gives them heights and gives the lifelines columns. `SequenceOptions` holds what the
reader chooses: the names of all the events, the closed phases and the isolated lifeline, both by the
`presentationKey` of their product node. `focusSequence` makes a smaller model of what is left, so the
layout knows nothing of what is hidden. An element carries its product node in
`data-node`, as in the other views, and a succession carries the source of its declaration in
`data-declared`.

## Extension points for the diagram work streams

Each work stream owns one file and registers a `RendererModule`. Nothing outside your file
switches on your view kind or metaclass, so streams do not conflict.

| Work stream | File | Registers |
|---|---|---|
| R1 General View | `src/kinds/general.ts` | `kinds` for `general-view`; the 8.2.3.6 type-relationship and membership edge styles; the package-with-name-in-tab shape |
| R2 Interconnection View (IBD) | `src/kinds/interconnection.ts` | `kinds` for `interconnection-view`, port painters |
| R3 Action Flow View | `src/kinds/action-flow.ts` | `kinds` for `action-flow-view`, control-node shapes |
| R4 State Transition View | `src/kinds/state-transition.ts` | `kinds` for `state-transition-view`, pseudostate shapes |
| R5 Use cases | `src/notations/use-case.ts` | `elements`/`edges`/`shapes` for use case, actor, subject, include |
| R6 Requirements | `src/notations/requirement.ts` | `elements`/`edges`/`shapes` for requirement, concern, satisfy/verify/derive |
| Connections | `src/notations/connection.ts` | `edges`/`shapes`/`ports` for connections in a General View: a labelled line, or a dot for three ends or more |

The contracts, all in `src/registry.ts`:

- `ViewKindModule.build(context) → SceneContent`: the nodes and edges of one view kind. Start
  from `genericContent(context, options)` and change what your notation needs.
- `ElementNotation.appliesTo/decorate`: rewrites the drafted `SceneNode` of a product node (shape
  id, header lines, compartments). Later registrations are asked first, so a notation module
  overrides the core in every view kind that draws that element.
- `ElementNotation.placement`: `beside` draws a member as a box of its own next to its owner
  (at the owner's level) instead of nesting it or listing it in a compartment, for shorthand
  notations that link a member to its owner with an edge (a use case's actors and subject).
- `ScenePort.ratio` and `SceneNode.minHeight`: a leaf node can pin its ports at fractions of its
  size (ELK `FIXED_RATIO`, kept when the node grows) and ask for a height its shape does not
  measure, as the action flow's equal port rows do. elkjs cannot keep ratios on a node with
  children, so such a node ignores them.
- Orientation (`src/orientation.ts`, `RenderOptions.orientation`): a view reads in its kind's own
  direction (`elk.direction` of the module's content) unless the reader asks for the other one;
  the scene is then mirrored across its diagonal before layout (directions, port sides, port
  ratios, minimum sizes, `portsSurrounding`; `SceneNode.turned` tells a shape with a direction of
  its own, like a fork bar, to turn). Write a module for its natural direction only.
- `EdgeNotation.appliesTo/decorate`: picks an edge's style and labels, or returns `null` to leave
  a relationship out of the drawing when a node already shows it.
- `ShapePainter { id, measure, paint }`, `PortPainter`, `EdgePainter`: SVG for one shape id,
  port shape or edge style. `measure` returns the header extent and child inset; `paint` gets the
  placed geometry and the theme. Use `nodeGroup` (it sets `data-node`, which the editor uses to
  open the declaration) and the helpers in `src/paint/svg.ts`.

Rules:

- Colours, fonts and sizes come from `tokens.json`. Add a token (to both themes; a test checks
  that they have the same keys) rather than a literal in a painter.
- A route ends on the middle of the border it meets. Pull a glyph's tip back by `tipClearance`
  (`src/paint/svg.ts`), or its stroke is painted over the border and into the box.
- A glyph never sits on a bend. An edge painter says in `glyphStretch` how much of the route its
  glyph takes up next to a box, and the layout keeps the first bend past it by `space.arrowBendGap`.
- Text is measured with `context.measure`; never estimate widths from character counts.
- Keep the output deterministic: no `Math.random`, dates or iteration over unordered sets.
- Cite the SysML v2 clause (8.2.3.x, 9.2.20.x) for each notation you add, in the module header.
- Do not copy code, CSS or icons from other SysML tools.

## Grid View: a table, not a drawing

SysML v2 9.2.20.2.5 defines the Grid View as "exposed model elements and their relationships,
arranged in a rectangular grid" (tabular view, data value tabular view, relationship matrix view)
and gives it no graphical notation. The fork shows it as a table, so it skips the scene and ELK:

| File | Owns |
|---|---|
| `src/grid/model.ts` | `buildGrid(input)`: the product's grid metadata as rows, columns and marked cells (a relationship matrix), or its `elementTable` (`render asElementTable`) |
| `src/grid/layout.ts` | how a matrix is arranged for reading, shared by the panel and the exports: axes grouped by element type, the relationship filters and the types that take part in one |
| `src/grid/export.ts` | `gridToCsv` and `gridToSvg` of what the reader sees (`GridSelection`: rows, columns and relationship kinds, in screen order) |
| `../src/forkView/gridTable.ts` | the panel's table: sticky headers, search, sort, one-click relationship filters, "untraced only", row and column hover, click to open a declaration |

The core decides the axes (`grid_trace_matrix` in `crates/generator_api`): a Grid View with two
`expose` members and no rendering lists every element of the first expose on the rows and of the
second on the columns, related or not, so an empty row or column is an element without a trace. A
feature chain end (`satisfy R by kettle.heater`) lands on the chain under its exposed root, and a
dependency carries its prefix metadata (`#refinement`), which turns its mark into a refinement.
With another number of exposes the matrix keeps upstream's axes (the ends of the relationships
present), and the panel says that gaps cannot be read from it. A mark's triangle points at the
relationship's target: up to the column when the row is the source, left to the row when the
column is (`→` and `←` in the CSV). `markFace` decides how a mark looks, for the panel and the SVG.

## Tests, fixtures and goldens

```
npm ci
npm run typecheck        # renderer, tests and the VS Code webview
npm test                 # determinism, geometry invariants, theme parity, golden SVGs
npm run update-goldens   # after an intended visual change; review every changed SVG
npm run update-fixtures  # after a product or specification change (needs target/debug/sysmvp)
npm run render -- test/fixtures/webshop-connections.view-input.json --theme dark -o out.svg
npm run render -- test/fixtures/grid/kettle-needs.view-input.json --csv   # a Grid View as CSV
```

Fixtures are `sysmvp diagram --format view-input` outputs of `examples/` models and of
`test/models/`, with machine paths replaced by `file:///sysmvp/...` and `file:///stdlib/...`.
Add a fixture for each case your module handles (`scripts/update-fixtures.mjs`, `FIXTURES`), and
its golden. In CI a missing golden fails the run.

## Editor

`vscode/src/forkView/` hosts the renderer in a webview (command **SysMVP: Open View (Fork
Renderer)**). The extension host asks the server for the product and the specification; the
webview lays out, paints, follows the editor's light or dark theme, opens a declaration on click
and exports a self-contained SVG with the fonts embedded. `npm run build:fork-view-webview` in
`vscode/` bundles it into `media/fork-view/` with the font and library licenses.

## Licenses of bundled dependencies

elkjs (EPL-2.0 OR GPL-3.0-or-later), opentype.js (MIT), IBM Plex fonts (SIL Open Font License
1.1). The webview build copies their license texts next to the bundle.
