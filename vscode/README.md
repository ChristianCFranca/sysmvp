# Spec42 Fork – SysML v2 Editor & Views

Write [SysML v2](https://www.omg.org/sysml/sysmlv2/) and KerML models as text, see the views they
declare, and check them as you type. This extension is a fork of
[Spec42](https://github.com/elan8/spec42) by Elan8: it keeps Spec42's language server and
validation engine and adds its own view renderer, a traceability Grid View and conformance checks
against the OMG pilot implementation. It is not affiliated with Elan8.

<p align="center">
  <img src="https://raw.githubusercontent.com/ChristianCFranca/spec42/HEAD/vscode/media/marketplace/interconnection-view.png" alt="Interconnection view of a web shop: parts, ports and connections" />
</p>

## Views

Run **Spec42: Open Views** to open the **Views** panel. It draws every view declared in the
model, with the SysML v2 graphical notation, in a light or dark theme.

- **View picker.** Press `/` or the picker button to search views by name, package or kind. Pin
  the ones you use; the panel can also follow the cursor to the view that shows it.
- **Export.** Save the current view as SVG, with fonts embedded. Grid Views also export CSV.
- **Go to source.** Click an element to open its declaration.

| View | Shows |
| --- | --- |
| General View | Definitions, usages and relationships, with compartments; use cases with actors and subjects; requirements with doc, subject and constraints. |
| Interconnection View | Parts, ports, connections, flows and bindings. |
| Action Flow View | Actions, successions, control nodes, parameters and swimlanes. |
| State Transition View | States, nested states and transitions with triggers, guards and effects. |
| Grid View | With two `expose` statements, a traceability matrix: rows from the first, columns from the second, relationships in the cells and gaps left visible. |

| State Transition View | Grid View |
| --- | --- |
| ![Order lifecycle state machine](https://raw.githubusercontent.com/ChristianCFranca/spec42/HEAD/vscode/media/marketplace/state-transition-view.png) | ![Requirements-to-design traceability matrix](https://raw.githubusercontent.com/ChristianCFranca/spec42/HEAD/vscode/media/marketplace/grid-view.png) |

To add a view, declare it in the model, for example
`view structure : GeneralView { expose MyPackage::**; }`.

## Editing

| Feature | What it does |
| --- | --- |
| Live diagnostics | Syntax and semantic errors as you type, across all files in the workspace. Names that do not resolve are errors, as in the OMG pilot. |
| Completion and import fixes | Names from your model and the libraries. Accepting one adds the missing import. |
| Navigation | Go to definition, find references, rename, document symbols and hierarchy. |
| Hover and Feature Inspector | Documentation, resolved types, inherited features, relationships and values. |
| Formatting and highlighting | A formatter for SysML v2 and KerML, and semantic highlighting. |
| Libraries | The OMG standard library (2026-04) is bundled. Add your own with **Spec42: Manage Custom Libraries**. |

The `spec42` command line tool (`spec42 check`, `spec42 diagram`) runs the same engine outside the
editor.

## Settings added by the fork

| Setting | What it does |
| --- | --- |
| `spec42.views.theme` | `auto` (follow the editor), `light` or `dark`. |
| `spec42.views.showOriginal` | Also show upstream Spec42's Views panel. |
| `spec42.sidebar.showOriginal` | Show upstream Spec42's Help and Library panels in the side bar. |

## Source and license

Source, issues and releases: [ChristianCFranca/spec42](https://github.com/ChristianCFranca/spec42).
MIT. Spec42 is © Elan8; the bundled SysML standard library and third-party components keep their
own licenses (see `THIRD_PARTY_NOTICES.md` in the repository).
