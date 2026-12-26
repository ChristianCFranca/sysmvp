<img src="https://raw.githubusercontent.com/ChristianCFranca/sysmvp/HEAD/vscode/media/marketplace/banner-light.png" alt="SysMVP: SysML v2 modeling for VS Code. Catch modeling errors as you type, checked against the spec. See your model as diagrams in the standard notation." width="100%">

A big part of systems engineering is understanding a system ever more deeply: the needs it
serves, what it has to do, what it is made of and how its parts interact.
[SysML v2](https://www.omg.org/sysml/sysmlv2/) lets you write that understanding down as text, as
one model from which every diagram is generated. SysMVP is here so you can practise it with a
tool you can trust: it tells you as you type which lines the SysML 2.0 and KerML 1.0
specifications reject, stays quiet when the model is valid, and draws the views your model
declares as clean diagrams. Free, open source, and nothing leaves your machine.

## What it feels like

Write a few lines, fix what is red, look at the view, ask yourself whether that is really the
system you mean. Each underlined line comes with why it is wrong and the usual fix.

<p align="center">
  <img src="https://raw.githubusercontent.com/ChristianCFranca/sysmvp/HEAD/vscode/media/marketplace/validation-light.png" alt="A pump station model with seven errors underlined and listed in the Problems panel" width="880" />
</p>

<p align="center">
  <img src="https://raw.githubusercontent.com/ChristianCFranca/sysmvp/HEAD/vscode/media/marketplace/interconnection-view-light.png" alt="Interconnection View of a solar pump station, read top to bottom" width="700" />
</p>

## Views

A view is part of the model. Declare one, for example
`view structure : StandardViewDefinitions::GeneralView { expose MyPackage::**; }`, and run
**SysMVP: Open Views**.

| View | Shows |
| --- | --- |
| General View | Definitions, usages and relationships with compartments; use cases with actors and subjects; requirements with doc, subject, constraints, `satisfy` and `verify`. |
| Interconnection View | Parts, ports, connections, interfaces, flows with their items, and bindings. |
| Action Flow View | Actions, successions, control nodes, parameters and swimlanes. |
| State Transition View | Nested and parallel states, transitions with triggers, guards and effects. |
| Grid View | With two `expose` statements, a traceability matrix: rows from the first, columns from the second, grouped by element type, gaps left visible. One click isolates `satisfy`, `verify` or `#derivation`. Exports CSV. |

Press `/` in the Views panel to search views by name, package or kind; pin the ones you use, or
let the panel follow the cursor. Turn a view to read top to bottom or left to right, click an element
to open its declaration, and export any view as SVG or PNG for your slides and reports.

<p align="center">
  <img src="https://raw.githubusercontent.com/ChristianCFranca/sysmvp/HEAD/vscode/media/marketplace/state-transition-view-light.png" alt="Order lifecycle state machine" width="565" />
</p>

<p align="center">
  <img src="https://raw.githubusercontent.com/ChristianCFranca/sysmvp/HEAD/vscode/media/marketplace/grid-view-light.png" alt="Traceability matrix of a kettle with only #derivation shown: which need each requirement comes from, with the requirement and the need that have no derivation in yellow" width="750" />
</p>

## Traceability Map

Put the cursor on an element and the map answers two questions. **Why** is it there: up to the
requirement, the need and the concern behind it. **How** is it done: down to what satisfies it,
performs it and verifies it. The map follows the cursor, shows the `doc` text of what it lists, and
says where the chain stops: a requirement that nothing satisfies or verifies, a part that nothing
gives a reason for.

<p align="center">
  <img src="https://raw.githubusercontent.com/ChristianCFranca/sysmvp/HEAD/vscode/media/marketplace/traceability-map-light.png" alt="The cursor on requirement SYS-02 of a kettle and the Traceability Map beside it. Why: derived from the need N-02, which frames the concern of boiling dry. How: satisfied by the action switchOff, performed by the thermostat, and verified by shutOffTest" width="880" />
</p>

It needs no `view` in the model. Click a row to open its declaration, click its type to open the
definition, and double-click to trace from there. [The guide](https://github.com/ChristianCFranca/sysmvp/blob/main/docs/user/TRACEABILITY-MAP.md)
says which side each relationship is on.

## Start in two minutes

1. Open an empty folder, create `kettle.sysml` and paste this small electric kettle:

   ```sysml
   package ElectricKettle {
       private import StandardViewDefinitions::*;

       item def Power;
       port def PowerPort { out item power : Power; }

       part def Thermostat {
           port supply : ~PowerPort;
           port switched : PowerPort;
       }
       part def Heater { port supply : ~PowerPort; }

       part def Kettle {
           port mains : ~PowerPort;
           part thermostat : Thermostat;
           part heater : Heater;

           bind mains = thermostat.supply;
           connect thermostat.switched to heater.supply;
           flow of Power from thermostat.switched.power to heater.supply.power;
       }

       view wiring : InterconnectionView { expose Kettle; }
   }
   ```

2. Click the **V** in the activity bar, or run **SysMVP: Open Views**, and open `wiring`. That is
   your first view.
3. Now break it on purpose: change `item def Power;` to `attribute def Power;`. The port line
   turns red, because an item must be typed by an item definition. Hover the mark to see why,
   then put it back.

**Get Started** in the SysMVP side bar walks you through the rest. The language server and the
SysML standard library are inside the extension: nothing to install or configure.

## Editing

| Feature | What it does |
| --- | --- |
| Completion and import fixes | Names from your model and the libraries. Accepting one adds the missing import. |
| Navigation | Go to definition, find references, rename, document symbols and type hierarchy. |
| Hover | Documentation, resolved types and values. |
| Formatting and highlighting | A formatter for SysML v2 and KerML, and highlighting by SysML category (below). |
| Libraries | The OMG standard library is bundled. Add your own with **SysMVP: Library: Manage Custom Libraries**. |

## Colours by SysML category

The language server tells VS Code what each piece of text *is* in the model, not just how it is
spelled. `doc` text is documentation, not a comment, so it is no longer greyed out. Each
category has its own token type with a fallback colour, so any theme paints it without setup:

| Token type | What it marks |
| --- | --- |
| `sysmlDoc` | The text of a `doc` element. `//` notes and `comment` elements stay comments. |
| `sysmlDefinition` | The name of a definition: `part def Engine`, `action def Drive`. |
| `sysmlUsage` | The name of a usage: `part engine`, `attribute mass`, `in speed`. |
| `sysmlRequirement` | The name of a requirement or concern, definition or usage, short name included. |
| `sysmlMetadata` | `metadata def`, `@Safety`, `#refinement` and metadata usages. |
| `sysmlRelationship` | `:`, `:>`, `:>>`, `specializes`, `subsets`, `redefines`, `satisfy`, `verify`... |
| `sysmlEnumValue` | The name of an enumerated value. |

Type references keep the standard `type` token, and keywords the standard `keyword` token.
To choose your own colours, add rules by name to your `settings.json`. Leave out the
`[Theme Name]` level to apply them to every theme:

```json
"editor.semanticTokenColorCustomizations": {
  "[Monokai Pro]": {
    "rules": {
      "sysmlDoc": { "foreground": "#A9DC76", "italic": false },
      "sysmlRequirement": { "foreground": "#FFD866", "bold": true },
      "sysmlRelationship": "#AB9DF2"
    }
  }
}
```

Run **Developer: Inspect Editor Tokens and Scopes** on any word to see its token type.

## The spec is the law

- **Every file, every keystroke.** Syntax and semantic errors for the whole workspace, with the
  SysML standard library (2026-04) loaded. About 190 diagnostic rules, each with its meaning and a
  typical fix.
- **Rules traced to the specification.** A name that does not resolve, a part typed by an
  attribute def, an interface end that is not a port, a subject out of position. 856 rules were
  mapped from the two specifications, each with its clause and page, and 365 have a test with a
  model that follows the rule and one that breaks it.
- **Few false alarms.** One false error on 334 valid models. A tool that cries wolf teaches you
  to ignore it.

## The numbers

On 134 invalid/valid pairs written from the specification by a session that never saw any tool,
SysMVP gets 126 right, against 113 for the OMG pilot and 102 for the next free tool. Method and
full table in the
[repository README](https://github.com/ChristianCFranca/sysmvp#the-numbers).

<p align="center">
  <img src="https://raw.githubusercontent.com/ChristianCFranca/sysmvp/HEAD/vscode/media/marketplace/conformance-light.png" alt="Seven free SysML v2 validators, the OMG pilot among them, judged by the specification. New battery of 134 pairs: SysMVP 126, OMG pilot 113, Sysmantic 102, Syside 101. Valid files with a false error, of 334: SysMVP 1." width="760" />
</p>

## Settings

| Setting | What it does |
| --- | --- |
| `spec42.views.theme` | `auto` (follow the editor), `light` or `dark`. |
| `spec42.sidebar.showOriginal` | Show the original Help and Library panels in the side bar. |

Settings and commands keep the `spec42.` prefix of the project SysMVP is built on.

## Thanks, source and licence

SysMVP is built on [Spec42](https://github.com/elan8/spec42) by Elan8, whose language server and
semantic engine made it possible; it is not affiliated with Elan8. Source, issues and releases:
[ChristianCFranca/sysmvp](https://github.com/ChristianCFranca/sysmvp). MIT. The bundled SysML
standard library and third-party components keep their own licences (see
`THIRD_PARTY_NOTICES.md` in the repository).
