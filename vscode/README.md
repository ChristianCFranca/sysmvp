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

## Views

A view is part of the model. Declare one, for example
`view wiring : InterconnectionView { expose Design::kettle; }`, and run **SysMVP: Open Views**. Most
views turn, to read top to bottom or left to right. Click an element to open its declaration, and export
the view as SVG or PNG for your slides and reports. Press `/` to search every view by name, package or
kind, pin the ones you use, or let the panel follow the cursor.

Every picture in this section comes from one model, [an electric kettle](https://github.com/ChristianCFranca/sysmvp/blob/main/docs/pictures/ElectricKettle.sysml).
The lines at the top of each picture are the view as the model declares it.

### General View

What the system is made of: definitions, usages, and what relates them, from specialization and
composition to typing, with attributes, ports and values in compartments.

<p align="center">
  <img src="https://raw.githubusercontent.com/ChristianCFranca/sysmvp/HEAD/vscode/media/marketplace/general-view-light.png" alt="General View of an electric kettle: Kettle is made of a control panel, a power base and a jug, the jug of a thermostat, a heater and a sensor, each typed by its definition, and GlassKettle specializes Kettle" width="740" />
</p>

The same kind of view shows **requirements**. The need `N-01` frames a concern and leads to the
requirement `SYS-01`; a test verifies it, and the prototype satisfies it. SysMVP checks that last claim
against the values in the model: 150 s is within the limit of 180 s, so it `holds`.

<p align="center">
  <img src="https://raw.githubusercontent.com/ChristianCFranca/sysmvp/HEAD/vscode/media/marketplace/requirements-view-light.png" alt="Requirements of the kettle: the need N-01 frames the concern of waiting and leads to the requirement SYS-01, a boiling time of at most 180 s, which boilTest verifies and the prototype satisfies, marked as holds" width="640" />
</p>

It also draws use cases, with their actors, subjects, objectives and `include`.

### Interconnection View

How the parts are wired: ports, connections, interfaces and the items that flow through them, nested
as in the model. An arrowhead on a line says what goes through it and which way.

<p align="center">
  <img src="https://raw.githubusercontent.com/ChristianCFranca/sysmvp/HEAD/vscode/media/marketplace/interconnection-view-light.png" alt="Interconnection View of the kettle, read top to bottom: the panel and the base exchange commands and status over an interface, power goes from the mains through the base and the thermostat to the heater, and the temperature comes back from the sensor" width="680" />
</p>

### Action Flow View

What the system does, and in which order: actions with their parameters, forks and joins, guarded
decisions, and what each action passes to the next.

<p align="center">
  <img src="https://raw.githubusercontent.com/ChristianCFranca/sysmvp/HEAD/vscode/media/marketplace/action-flow-view-light.png" alt="Action Flow View of boiling water: an accept action, a fork into measuring and heating, a join, a decision on keeping the water warm, a merge and a send action, with the water and the temperature passed between parameters" width="680" />
</p>

### State Transition View

The modes of the system: nested and parallel states, entry and exit actions, and transitions with
their trigger, guard and effect. A trigger can also be time, as in `after 30 [min]`.

<p align="center">
  <img src="https://raw.githubusercontent.com/ChristianCFranca/sysmvp/HEAD/vscode/media/marketplace/state-transition-view-light.png" alt="State Transition View of the kettle: off and on, with a guard and an effect on Start, a parallel state inside on, and a transition after 30 minutes" width="650" />
</p>

### Sequence View

Who sends what to whom, and when. Each part has a lifeline, and so does each port with events of its
own; messages carry their items, and time runs down the page. The order comes from the model alone, and
an exported image says it too: follow the solid lines and the arrows from one event to another, and the
order is set; if none lead there, either may come first. Here, `heating` may reach the panel before or
after the water boils. Click an event to mark what always comes before it, what always comes after it
and what is free. When a scenario gets long, close a phase or isolate a lifeline.

<p align="center">
  <img src="https://raw.githubusercontent.com/ChristianCFranca/sysmvp/HEAD/vscode/media/marketplace/sequence-view-light.png" alt="Sequence View of one boil: the user presses start, the panel commands the base, the base powers the jug and reports, the jug reports that the water boils, the base cuts the power and the panel rings" width="860" />
</p>

### Grid View: the traceability matrix

Two `expose` statements make a matrix: the first gives the rows, the second the columns. The gaps are
the point, so they are in yellow. When a matrix mixes relationships, one click on `satisfy`, `verify`
or `#derivation` leaves a single question. These are the same five requirements, asked three.

**Where does each requirement come from?** No need asks for `SYS-05`, and no requirement answers
`N-04` yet.

<p align="center">
  <img src="https://raw.githubusercontent.com/ChristianCFranca/sysmvp/HEAD/vscode/media/marketplace/grid-view-light.png" alt="Matrix of five requirements against four needs with only #derivation shown: the requirement SYS-05 and the need N-04 are yellow because nothing relates them" width="420" />
</p>

**Who satisfies it, and do the numbers agree?** `✓` when the values in the model back the claim, `?`
when they do not decide it, and `✗` in red when they contradict it: the jug weighs 1.15 kg and the limit
is 1 kg.

<p align="center">
  <img src="https://raw.githubusercontent.com/ChristianCFranca/sysmvp/HEAD/vscode/media/marketplace/grid-view-satisfy-light.png" alt="Matrix of the same requirements against the prototype and its parts with only satisfy shown: two claims hold, one cannot be decided, the mass of the jug fails in red, and SYS-05 is yellow" width="420" />
</p>

**What verifies it?** `SYS-03` and `SYS-05` have no test.

<p align="center">
  <img src="https://raw.githubusercontent.com/ChristianCFranca/sysmvp/HEAD/vscode/media/marketplace/grid-view-verify-light.png" alt="Matrix of the same requirements against the tests with only verify shown: SYS-03 and SYS-05 are yellow because no test verifies them" width="390" />
</p>

### Grid View: a table with the columns you pick

`render Views::asElementTable` turns the view into a list of its elements, with the ID, the name and the
`doc` of each. **Columns** opens a window under the table where you add, remove and reorder columns with
clicks. The table follows each click, and **Apply** writes the choice in the model, as SysML.

<p align="center">
  <img src="https://raw.githubusercontent.com/ChristianCFranca/sysmvp/HEAD/vscode/media/marketplace/columns-window-light.png" alt="Table of the five requirements of the kettle with their ID, name, text and subject, and the Columns window under it: the columns in the table at the left, the available ones at the right. SYS-05 has no subject yet" width="760" />
</p>

A matrix or a table exports as CSV too. [The guide](https://github.com/ChristianCFranca/sysmvp/blob/main/docs/user/DIAGRAM-VIEW.md) covers every view in detail.

## Model tree

Click the **V** in the activity bar and read the project by its packages, not by its files. Every
element has the icon and the colour of its kind, also the `connect`, `flow` and `satisfy` that have no
name. Click one and the editor goes to its declaration. Move the cursor and the tree goes to the
element under it. Rest the pointer on a requirement to read its text, and press `Ctrl+F` to find any
element by its name, ID, kind or owner. Filter the tree to see only requirements, parts or use cases.
Errors are marked up to the package they are in.

Right-click an element and **Show in View** opens a diagram that draws it, with the element highlighted.
To put it in the diagram on screen, drag it there with `Shift` held and SysMVP writes the `expose`. The
same menu opens its Traceability Tree, creates a view of it or copies its qualified name.

<p align="center">
  <img src="https://raw.githubusercontent.com/ChristianCFranca/sysmvp/HEAD/vscode/media/marketplace/model-tree-light.png" alt="The Model tree of a kettle beside its source. The package Design is open and lists the bindings, connections and flows of the part kettle. The connection clicked is at the cursor in the editor" width="880" />
</p>

[The guide](https://github.com/ChristianCFranca/sysmvp/blob/main/docs/user/MODEL-TREE.md) explains the icons, the order, the filter and the search.

## Traceability Tree

Put the cursor on an element and the tree answers two questions. **Why** is it there: up to the
requirement, the need and the concern behind it. **How** is it done: down to what satisfies it,
performs it and verifies it. The tree follows the cursor, shows the `doc` text of what it lists, and
says where the chain stops: a requirement that nothing satisfies or verifies, a part that nothing
gives a reason for.

<p align="center">
  <img src="https://raw.githubusercontent.com/ChristianCFranca/sysmvp/HEAD/vscode/media/marketplace/traceability-map-light.png" alt="The cursor on requirement SYS-02 of a kettle and the Traceability Tree beside it. Why: derived from the need N-02, which frames the concern of boiling dry. How: satisfied by the action switchOff, performed by the thermostat, and verified by shutOffTest" width="880" />
</p>

It needs no `view` in the model. When you want the trace in a report, **Create a view of this trace**, beside the
pin, draws it as a General View. You choose how many levels of Why and How it shows, and SysMVP writes the view for you.

<p align="center">
  <img src="https://raw.githubusercontent.com/ChristianCFranca/sysmvp/HEAD/vscode/media/marketplace/traceability-view-light.png" alt="The same trace as a General View, read from the reasons down: the concern of boiling dry, the need N-02, the requirement SYS-02, and below it the action switchOff, the thermostat that performs it and the test shutOffTest" width="340" />
</p>

Click a row to open its declaration, click its type to open the
definition, and double-click to trace from there. [The guide](https://github.com/ChristianCFranca/sysmvp/blob/main/docs/user/TRACEABILITY-TREE.md)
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

2. Click the **V** in the activity bar: the tree shows what you wrote. Press **Open View** on the
   row of `wiring`. That is your first view.
3. Now break it on purpose: change `item def Power;` to `attribute def Power;`. The port line
   turns red, because an item must be typed by an item definition. Hover the mark to see why,
   then put it back.

**Get started with SysMVP**, on the page **Help → Welcome**, walks you through the rest. The language server and the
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
| `sysmlRequirement` | The name of a requirement or concern, definition or usage. |
| `sysmlMetadata` | `metadata def`, `@Safety`, `#refinement` and metadata usages. |
| `sysmlRelationship` | `:`, `:>`, `:>>`, `specializes`, `subsets`, `redefines`, `satisfy`, `verify`... |
| `sysmlEnumValue` | The name of an enumerated value. |

Type references keep the standard `type` token, and keywords the standard `keyword` token.
A short name, such as `<'UC-01'>`, keeps the standard `string` token on every kind of element.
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

| What is measured | SysMVP |
| --- | ---: |
| Rules of the specification with a test, enforced today | **361** of 365 |
| Errors in the OMG's own validation tests, reported on the same line | **251** of 254 |
| False errors in the OMG example files that break no rule of the specification | **0** in 243 |

Every change to SysMVP is checked against these tests before it goes in. How they work is in the
[repository README](https://github.com/ChristianCFranca/sysmvp#the-numbers).

## Settings

| Setting | What it does |
| --- | --- |
| `sysmvp.views.theme` | `auto` (follow the editor), `light` or `dark`. |
| `sysmvp.views.backgroundGrid` | Show the grid of dots behind the views (on by default). |
| `sysmvp.sidebar.showOriginal` | Show the original Help and Library panels in the side bar. |

## Thanks, source and licence

SysMVP is built on [Spec42](https://github.com/elan8/spec42) by Elan8, whose language server and
semantic engine made it possible; it is not affiliated with Elan8. Source, issues and releases:
[ChristianCFranca/sysmvp](https://github.com/ChristianCFranca/sysmvp). MIT. The bundled SysML
standard library and third-party components keep their own licences (see
`THIRD_PARTY_NOTICES.md` in the repository).
