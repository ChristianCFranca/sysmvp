# SysMVP – SysML v2 modeling for VS Code

Write [SysML v2](https://www.omg.org/sysml/sysmlv2/) and KerML models as text. SysMVP checks them
as you type against the SysML 2.0 and KerML 1.0 specifications, and draws the views the model
declares. Free, open source, and nothing leaves your machine.

<p align="center">
  <img src="https://raw.githubusercontent.com/ChristianCFranca/sysmvp/HEAD/vscode/media/marketplace/validation-light.png" alt="A pump station model with seven errors underlined and listed in the Problems panel" width="880" />
</p>

## Validation first

- **Every file, every keystroke.** Syntax and semantic errors for the whole workspace, with the
  SysML standard library (2026-04) loaded.
- **Rules traced to the specification.** A name that does not resolve, a part typed by an
  attribute def, an interface end that is not a port, a subject out of position. 856 rules were
  mapped from the two specifications, each with its clause and page, and 365 have a test with a
  model that follows the rule and one that breaks it. About 190 diagnostic rules, each with its
  meaning and a typical fix.
- **Judged by the specification.** On 134 invalid/valid pairs written from the specification by
  a session that never saw any tool, SysMVP gets 126 right, against 113 for the OMG pilot and 102
  for the next free tool. It reports one false error on 334 valid models.

<p align="center">
  <img src="https://raw.githubusercontent.com/ChristianCFranca/sysmvp/HEAD/vscode/media/marketplace/conformance-light.png" alt="Seven free SysML v2 validators, the OMG pilot among them, judged by the specification. New battery of 134 pairs: SysMVP 126, OMG pilot 113, Sysmantic 102, Syside 101. Valid files with a false error, of 334: SysMVP 1." width="760" />
</p>

## Views

Declare a view in the model, for example
`view structure : GeneralView { expose MyPackage::**; }`, and run **SysMVP: Open Views**.

<p align="center">
  <img src="https://raw.githubusercontent.com/ChristianCFranca/sysmvp/HEAD/vscode/media/marketplace/interconnection-view-light.png" alt="Interconnection View of a solar pump station, read top to bottom" width="700" />
</p>

| View | Shows |
| --- | --- |
| General View | Definitions, usages and relationships with compartments; use cases with actors and subjects; requirements with doc, subject, constraints, `satisfy` and `verify`. |
| Interconnection View | Parts, ports, connections, interfaces, flows with their items, and bindings. |
| Action Flow View | Actions, successions, control nodes, parameters and swimlanes. |
| State Transition View | Nested and parallel states, transitions with triggers, guards and effects. |
| Grid View | With two `expose` statements, a traceability matrix: rows from the first, columns from the second, gaps left visible. Exports CSV. |

Press `/` in the Views panel to search views by name, package or kind; pin the ones you use, or
let the panel follow the cursor. Turn a view to read top to bottom or left to right, click an element
to open its declaration, and export any view as SVG.

<p align="center">
  <img src="https://raw.githubusercontent.com/ChristianCFranca/sysmvp/HEAD/vscode/media/marketplace/state-transition-view-light.png" alt="Order lifecycle state machine" width="565" />
</p>

<p align="center">
  <img src="https://raw.githubusercontent.com/ChristianCFranca/sysmvp/HEAD/vscode/media/marketplace/grid-view-light.png" alt="Requirements-to-design traceability matrix" width="653" />
</p>

## Editing

| Feature | What it does |
| --- | --- |
| Completion and import fixes | Names from your model and the libraries. Accepting one adds the missing import. |
| Navigation | Go to definition, find references, rename, document symbols and type hierarchy. |
| Hover and Feature Inspector | Documentation, resolved types, inherited features, relationships and values. |
| Formatting and highlighting | A formatter for SysML v2 and KerML, and semantic highlighting. |
| Libraries | The OMG standard library is bundled. Add your own with **SysMVP: Library: Manage Custom Libraries**. |

**Get Started** in the SysMVP side bar walks through the basics.

## Settings

| Setting | What it does |
| --- | --- |
| `spec42.views.theme` | `auto` (follow the editor), `light` or `dark`. |
| `spec42.views.showOriginal` | Also show the original Views panel of upstream Spec42. |
| `spec42.sidebar.showOriginal` | Show the original Help and Library panels in the side bar. |

Settings and commands keep the `spec42.` prefix of the project SysMVP is built on.

## Thanks, source and licence

SysMVP is built on [Spec42](https://github.com/elan8/spec42) by Elan8, whose language server and
semantic engine made it possible; it is not affiliated with Elan8. Source, issues and releases:
[ChristianCFranca/sysmvp](https://github.com/ChristianCFranca/sysmvp). MIT. The bundled SysML
standard library and third-party components keep their own licences (see
`THIRD_PARTY_NOTICES.md` in the repository).
