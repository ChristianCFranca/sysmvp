<img src="brand/readme-banner-light.png" alt="SysMVP: SysML v2 modeling for VS Code. Catch modeling errors as you type, checked against the spec. See your model as diagrams in the standard notation." width="100%">

<p align="center">A SysML v2 editor for VS Code that keeps your model honest and shows it back to you as
clean diagrams, so you can spend your time modeling the system.</p>

<p align="center">
  <a href="#why">Why</a> ·
  <a href="#what-it-feels-like">What it feels like</a> ·
  <a href="#views">Views</a> ·
  <a href="#model-tree">Model tree</a> ·
  <a href="#traceability-tree">Traceability Tree</a> ·
  <a href="#start-in-two-minutes">Start in two minutes</a> ·
  <a href="#the-spec-is-the-law">The spec is the law</a> ·
  <a href="#the-numbers">The numbers</a>
</p>

## Why

Systems engineering starts from what people need and follows the system through its whole life:
the mission it serves, what it has to do, what it is made of, how its parts interact with each
other and with the environment around them, and how you will know it works. INCOSE puts it this
way: your requirements and models are only as good as your understanding of the system, and that
understanding gets deeper step by step, as you work
([Systems Engineering Principles](https://www.incose.org/systems-engineering-principles/),
Principle 6).

SysML v2 lets you write that understanding down as a model, in plain text, next to your code and
under version control. A model is never the real system, and nobody pretends it is. But a good
one lets you check your own thinking, and catch the gaps, long before hardware or a test campaign
does it for you. The best way to learn that is to model real things, a lot.

To practise like that you need two things from a tool. You need to trust it: when it says a line
is wrong, the specification agrees, and when it stays quiet, the model is really valid. And you
need to see what you wrote. In model-based systems engineering the model is the single source of
truth and every diagram is a view generated from it, never a drawing kept in sync by hand (INCOSE
Systems Engineering Handbook, 5th ed., §3.2.1). Those views should be good enough to put in a
review or a report as they are.

SysMVP is built for exactly that. It is free, it runs inside VS Code, and nothing leaves your
machine.

## What it feels like

You write. SysMVP tells you, as you type, which lines the specification rejects, why, and what
the usual fix is. You declare a view, and the diagram is there.

<p align="center">
  <img src="vscode/media/marketplace/validation-light.png" alt="A pump station model in the editor with seven errors underlined and listed in the Problems panel" width="880">
</p>

<p align="center"><sub>Real output on a small pump station model. Each underlined line breaks a rule of the
specification, and the OMG pilot reports an error on every one of them too.</sub></p>

The loop is short on purpose: write a few lines, fix what is red, look at the view, ask yourself
whether that is really the system you mean. Repeat. That loop is where the learning happens.

## Views

A view is part of the model. Declare one, for example
`view wiring : InterconnectionView { expose Design::kettle; }`, and SysMVP draws it in the SysML v2
graphical notation, in a light or dark theme. Most views turn, to read top to bottom or left to right.
Click an element to open its declaration, and export the view as SVG or PNG for your slides and
reports.

[General](#general-view) · [Interconnection](#interconnection-view) ·
[Action Flow](#action-flow-view) · [State Transition](#state-transition-view) ·
[Sequence](#sequence-view) · [Grid](#grid-view-the-traceability-matrix)

Every picture in this section comes from one model, [an electric kettle](docs/pictures/ElectricKettle.sysml).
The lines at the top of each picture are the view as the model declares it.

### General View

What the system is made of: definitions, usages, and what relates them, from specialization and
composition to typing, with attributes, ports and values in compartments.

<p align="center">
  <img src="vscode/media/marketplace/general-view-light.png" alt="General View of an electric kettle: Kettle is made of a control panel, a power base and a jug, the jug of a thermostat, a heater and a sensor, each typed by its definition, and GlassKettle specializes Kettle" width="740">
</p>

The same kind of view shows **requirements**. The need `N-01` frames a concern and leads to the
requirement `SYS-01`; a test verifies it, and the prototype satisfies it. SysMVP checks that last claim
against the values in the model: 150 s is within the limit of 180 s, so it `holds`.

<p align="center">
  <img src="vscode/media/marketplace/requirements-view-light.png" alt="Requirements of the kettle: the need N-01 frames the concern of waiting and leads to the requirement SYS-01, a boiling time of at most 180 s, which boilTest verifies and the prototype satisfies, marked as holds" width="640">
</p>

And **use cases**, with their actors, subjects, objectives and `include`.

<p align="center">
  <img src="vscode/media/marketplace/use-case-view-light.png" alt="Use cases of the kettle: making tea is a case of boiling water and includes choosing the temperature, with the user as actor and the kettle as subject" width="620">
</p>

### Interconnection View

How the parts are wired: ports, connections, interfaces and the items that flow through them, nested
as in the model. An arrowhead on a line says what goes through it and which way.

<p align="center">
  <img src="vscode/media/marketplace/interconnection-view-light.png" alt="Interconnection View of the kettle, read top to bottom: the panel and the base exchange commands and status over an interface, power goes from the mains through the base and the thermostat to the heater, and the temperature comes back from the sensor" width="680">
</p>

### Action Flow View

What the system does, and in which order: actions with their parameters, forks and joins, guarded
decisions, and what each action passes to the next.

<p align="center">
  <img src="vscode/media/marketplace/action-flow-view-light.png" alt="Action Flow View of boiling water: an accept action, a fork into measuring and heating, a join, a decision on keeping the water warm, a merge and a send action, with the water and the temperature passed between parameters" width="680">
</p>

### State Transition View

The modes of the system: nested and parallel states, entry and exit actions, and transitions with
their trigger, guard and effect. A trigger can also be time, as in `after 30 [min]`.

<p align="center">
  <img src="vscode/media/marketplace/state-transition-view-light.png" alt="State Transition View of the kettle: off and on, with a guard and an effect on Start, a parallel state inside on, and a transition after 30 minutes" width="650">
</p>

### Sequence View

Who sends what to whom, and when. Each part has a lifeline, and so does each port with events of its
own; messages carry their items, and time runs down the page. The order comes from the model alone, and
an exported image says it too: follow the solid lines and the arrows from one event to another, and the
order is set; if none lead there, either may come first. Here, `heating` may reach the panel before or
after the water boils. Click an event to mark what always comes before it, what always comes after it
and what is free. When a scenario gets long, close a phase or isolate a lifeline.

<p align="center">
  <img src="vscode/media/marketplace/sequence-view-light.png" alt="Sequence View of one boil: the user presses start, the panel commands the base, the base powers the jug and reports, the jug reports that the water boils, the base cuts the power and the panel rings" width="860">
</p>

### Grid View: the traceability matrix

Two `expose` statements make a matrix: the first gives the rows, the second the columns. The gaps are
the point, so they are in yellow. When a matrix mixes relationships, one click on `satisfy`, `verify`
or `#derivation` leaves a single question. These are the same five requirements, asked three.

**Where does each requirement come from?** No need asks for `SYS-05`, and no requirement answers
`N-04` yet.

<p align="center">
  <img src="vscode/media/marketplace/grid-view-light.png" alt="Matrix of five requirements against four needs with only #derivation shown: the requirement SYS-05 and the need N-04 are yellow because nothing relates them" width="420">
</p>

**Who satisfies it, and do the numbers agree?** `✓` when the values in the model back the claim, `?`
when they do not decide it, and `✗` in red when they contradict it: the jug weighs 1.15 kg and the limit
is 1 kg.

<p align="center">
  <img src="vscode/media/marketplace/grid-view-satisfy-light.png" alt="Matrix of the same requirements against the prototype and its parts with only satisfy shown: two claims hold, one cannot be decided, the mass of the jug fails in red, and SYS-05 is yellow" width="420">
</p>

**What verifies it?** `SYS-03` and `SYS-05` have no test.

<p align="center">
  <img src="vscode/media/marketplace/grid-view-verify-light.png" alt="Matrix of the same requirements against the tests with only verify shown: SYS-03 and SYS-05 are yellow because no test verifies them" width="390">
</p>

### Grid View: a table with the columns you pick

`render Views::asElementTable` turns the view into a list of its elements, with the ID, the name and the
`doc` of each. **Columns** opens a window under the table where you add, remove and reorder columns with
clicks. The table follows each click, and **Apply** writes the choice in the model, as SysML.

<p align="center">
  <img src="vscode/media/marketplace/columns-window-light.png" alt="Table of the five requirements of the kettle with their ID, name, text and subject, and the Columns window under it: the columns in the table at the left, the available ones at the right. SYS-05 has no subject yet" width="760">
</p>

A matrix or a table exports as CSV too. [The guide](docs/user/DIAGRAM-VIEW.md) covers every view in detail.

Press `/` in the Views panel to search every view by name, package or kind, pin the ones you use, or
let the panel follow the cursor.

## Model tree

Click the **V** in the activity bar and read the project by its packages, not by its files. Every
element has the icon and the colour of its kind, also the `connect`, `flow` and `satisfy` that have no
name. Click one and the editor goes to its declaration. Move the cursor and the tree goes to the
element under it.

<p align="center">
  <img src="vscode/media/marketplace/model-tree-light.png" alt="The Model tree of a kettle beside its source. The package Design is open and lists the bindings, connections and flows of the part kettle. The connection clicked is at the cursor in the editor" width="880">
</p>

[The guide](docs/user/MODEL-TREE.md) explains the icons, the order and the filter.

## Traceability Tree

Put the cursor on an element and the tree answers two questions. **Why** is it there: up to the
requirement, the need and the concern behind it. **How** is it done: down to what satisfies it,
performs it and verifies it. The tree follows the cursor, shows the `doc` text of what it lists, and
says where the chain stops: a requirement that nothing satisfies or verifies, a part that nothing
gives a reason for.

<p align="center">
  <img src="vscode/media/marketplace/traceability-map-light.png" alt="The cursor on requirement SYS-02 of a kettle and the Traceability Tree beside it. Why: derived from the need N-02, which frames the concern of boiling dry. How: satisfied by the action switchOff, performed by the thermostat, and verified by shutOffTest" width="880">
</p>

<p align="center"><sub>The cursor is on <code>SYS-02</code>. Up, the need it derives from and the concern behind
that need. Down, the action that satisfies it, the part that performs the action, and the test.</sub></p>

It needs no `view` in the model. When you want the trace in a report, **Create a view of this trace**, beside the
pin, draws it as a General View. You choose how many levels of Why and How it shows, and SysMVP writes the view for you.

<p align="center">
  <img src="vscode/media/marketplace/traceability-view-light.png" alt="The same trace as a General View, read from the reasons down: the concern of boiling dry, the need N-02, the requirement SYS-02, and below it the action switchOff, the thermostat that performs it and the test shutOffTest" width="340">
</p>

Click a row to open its declaration, click its type to open the
definition, and double-click to trace from there. [The guide](docs/user/TRACEABILITY-TREE.md)
says which side each relationship is on, with its clause.

## Start in two minutes

1. Download the `.vsix` for your system from the
   [latest release](https://github.com/ChristianCFranca/sysmvp/releases/latest): `win32-x64`
   for Windows, `linux-x64` for Linux, `darwin-arm64` for a Mac with Apple silicon, `darwin-x64`
   for an Intel Mac.
2. In VS Code open **Extensions**, click **···** at the top, choose **Install from VSIX...** and
   pick the file. Or in a terminal: `code --install-extension sysmvp-<version>-<platform>.vsix`.
3. Open an empty folder, create `kettle.sysml` and paste this small electric kettle:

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

4. Click the **V** in the activity bar: the tree shows what you wrote. Press **Open View** on the
   row of `wiring`. That is your first view.
5. Now break it on purpose: change `item def Power;` to `attribute def Power;`. The port line
   turns red, because an item must be typed by an item definition. It reads fine and is still
   wrong, which is exactly the kind of mistake you want a tool to catch. Hover the mark to see
   why, then put it back.

From there, model something you know well: your bike, a coffee machine, the project you are
working on. **Get started with SysMVP**, on the page **Help → Welcome**, walks you through the rest, and
[the kettle of the pictures](docs/pictures/ElectricKettle.sysml) is there to open and change.

Nothing to configure: the language server and the SysML standard library come inside the
package, and nothing leaves your machine.

## The spec is the law

A diagram is only as good as the model behind it, and a SysML v2 model can look right and still
be wrong. So SysMVP takes one side in every argument: the specification's. The reference is the
text itself, SysML 2.0 (formal/26-03-02) and KerML 1.0 (formal/26-03-01), not any tool, the
reference implementation included.

- **Every file, every keystroke.** Syntax and semantic errors for the whole workspace, with the
  standard library (2026-04) loaded. About 190 diagnostic rules, each with its meaning and a
  typical fix.
- **Rules traced to the text.** The rules come from the specification: OCL constraints, "must"
  and "shall" sentences, and grammar productions, each recorded with its clause and page. Every
  rule a model can break has a test with a model that follows it and a model that breaks it.
- **When the pilot is silent, the text decides.** Where the OMG pilot implementation does not
  check a rule, the decision comes from the specification text and is recorded in [`docs/spec-interpretations.md`](docs/spec-interpretations.md): an error when the
  text says the model is invalid, a warning when the model is valid but very likely a mistake.
- **Few false alarms.** On the pilot's own corpus of 255 files, SysMVP reports no false error. The
  12 files it does reject break a rule of the specification, and each is listed with a rewrite that
  conforms in [`conformance/spec_rules.json`](conformance/spec_rules.json). A tool that cries wolf
  teaches you to ignore it.
- **Its own advice, labelled as such.** A handful of extra warnings that the specification does
  not require (a unit of another quantity, a flow whose ports can only receive, a package that
  shadows a library root) are documented in [`conformance/own_rules.json`](conformance/own_rules.json)
  and never raised as errors.

How well that works is measured, not claimed: see [the numbers](#the-numbers) at the end.

## Command line

The same engine runs outside the editor, for CI or scripts, as the command `sysmvp`:

```sh
sysmvp check path/to/model        # diagnostics for a folder, exit code 1 on errors
sysmvp diagram path/to/model --view Package::structureView -o structure.svg
```

Each release ships it on its own for every platform (`sysmvp-cli-<version>-<platform>`). Up to 0.11.2
the command was called `spec42`, and that name still works as an alias.

## The numbers

For when you want to check before you trust. Everything below is reproducible from this
repository.

### How the specification is mapped

Both specifications were read clause by clause for every rule a model can break. Each rule was
written down with its clause, page and quotation, and given a minimal pair of models: one that
breaks it and one that does not. The OMG pilot implementation was run on every pair as a second
reader.

| SysML 2.0 and KerML 1.0 | Rules |
| --- | ---: |
| Normative rules found (OCL constraints, "must"/"shall" sentences, grammar restrictions) | 856 |
| … with a conforming and a violating test model | 365 |
| … that SysMVP enforces today | **361** |
| … that the OMG pilot does not check, so the decision comes from the text | 54 |

Six of those 54 rules concern a composite `item` or `part` inside an attribute. The pilot 0.64.0 is
silent there because it already follows the SysML 2.1 beta, which makes such a feature referential
(SYSML21-19). In SysML 2.0, the version SysMVP checks, it is an error.

The 365 pairs live in the snapshot corpus
([`tests/snapshots/validation/spec_rules/`](tests/snapshots/validation/spec_rules/)), and CI fails
a pull request that breaks one. A rule SysMVP does not enforce yet stays visible as `BLOCKED`, with
an issue that says what is missing. The 623 OCL constraints are inventoried from the official XMI in
[`specifications/constraint_manifest.toml`](specifications/constraint_manifest.toml); the rules
stated in prose or in the grammar are in
[`specifications/normative_statements.toml`](specifications/normative_statements.toml). The other
491 rules explain or permit rather than forbid, describe relationships the tool adds itself, or
are left unchecked by a recorded decision.

### Second opinion: the OMG pilot

The OMG pilot implementation is the reference implementation of the specification. SysMVP runs
it on its own validation tests and example corpus as a second opinion, and a pull request that
makes SysMVP disagree with it where the specification is clear fails.

| Measured against the OMG pilot (2026-10) | SysMVP | Spec42 0.65.0 |
| --- | ---: | ---: |
| Pilot errors in the Xpect validation tests reported as errors on the same line | **251** of 254 | 79 of 254 |
| … reported only as warnings | 0 | 110 |
| … missed | 3 | 65 |
| False errors in the corpus files that break no rule of the specification | **0** in 243 | 13 in 250 |

Spec42 0.65.0 is the release SysMVP started from, measured with the same suite. The numbers
come from [`conformance/`](conformance/README.md): CI runs the pilot, compares every pull request
with the versioned baseline, and a pull request that adds a divergence fails. What is left, and the few cases where the pilot itself is wrong, is in
[`planning/FORK_PHASE_1.md`](planning/FORK_PHASE_1.md).

### Compared with other free SysML v2 tools

Seven free validators, the OMG pilot among them, were run on 2026-12-20 on four sources. The
judge is the specification, not any tool: a finding counts when it is an error on the expected
line (±1).

<p align="center">
  <img src="vscode/media/marketplace/conformance-light.png" alt="Seven free SysML v2 validators judged by the specification. New battery of 134 pairs: SysMVP 126, OMG pilot 113, Sysmantic 102, Syside 101, Aliot 86, SysML v2.0 Language Support 28, Spec42 26. Specification rules, 365 pairs: SysMVP 365, pilot 309, Syside 271, Sysmantic 264, Aliot 225, Language Support 156, Spec42 144. OMG Xpect tests, 254 errors: pilot 254, SysMVP 251, Sysmantic 194, Syside 180, Aliot 157, Spec42 79, Language Support 48. Valid files with a false error, of 334: pilot 0, SysMVP 1, Sysmantic 3, Aliot 5, Language Support 8, Spec42 9, Syside 27." width="880">
</p>

| Tool | New battery (of 134) | Specification rules (of 365) | … decided by our interpretation (of 54) | OMG Xpect tests (of 254) | Valid files with a false error (of 334) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **SysMVP** (main) | **126** | **365** | **54** | 251 | 1 |
| OMG pilot 0.64.0 | 113 | 309 | 1 | **254** | **0** |
| Sysmantic 0.6.0 | 102 | 264 | 14 | 194 | 3 |
| Syside Editor 0.11.3 ¹ | 101 | 271 | 5 | 180 | 27 |
| Aliot SysML v2 0.60.1 | 86 | 225 | 10 | 157 | 5 |
| SysML v2.0 Language Support (LSP 0.51.0) | 28 | 156 | 4 | 48 | 8 |
| Spec42 0.65.1 | 26 | 144 | 1 | 79 | 9 |

Each column has a different bias, from the cleanest to the most favourable to one tool:

- **New battery.** 134 invalid/valid pairs written from the specification by an isolated session
  that read neither SysMVP nor any other tool, frozen by hash before any run, and never used to fix
  anything. One valid twin broke a distinguishability rule (`join done;` in an action, where
  `done` is inherited); its author confirmed it against the text and renamed it (v1.1) after the
  first run, which gave SysMVP and Sysmantic one pair each.
- **Specification rules.** One pair per mapped rule. SysMVP was fixed against all of them, so its
  365 measures coverage, not generalization. In 54 rules (hatched in the chart) the pilot checks
  nothing and the decision is ours, written down in
  [`docs/spec-interpretations.md`](docs/spec-interpretations.md): we wrote the test, the answer and
  the tool, so the other tools lose those points by construction.
- **OMG Xpect tests.** The OMG's own validation tests, the pilot's test suite: the pilot passes
  them by construction, and SysMVP was tuned against them.
- **Valid files.** The OMG corpus without the 5 files known at the time to break a rule of the
  specification, and 84 private models.

¹ Syside's language server ran without a licence key and applies some rules more strictly than the
specification. Method, the 8 pairs of the new battery that SysMVP still misses, and the earlier
rounds judged by the pilot (blind battery, mutants):
[docs/testing/TOOL-COMPARISON.md](docs/testing/TOOL-COMPARISON.md).

## Repository

| Path | What it is |
| --- | --- |
| [`FORK.md`](FORK.md) | How SysMVP differs from upstream Spec42, how it syncs, rules for pull requests. |
| `crates/` | The Rust language server, CLI and semantic engine, plus the `views` crate. |
| `vscode/` | The VS Code extension. `vscode/view-renderer` draws the views, `vscode/src/forkView` hosts them. |
| [`specifications/`](specifications/README.md) | The pinned SysML 2.0 and KerML 1.0 rules: OCL constraints from the XMI and statements from the text. |
| [`docs/spec-interpretations.md`](docs/spec-interpretations.md) | Rules the OMG pilot does not check, and the decision taken for each from the specification. |
| `tests/snapshots/` | The snapshot corpus, including one test per mapped rule in `validation/spec_rules/`. |
| `conformance/` | The differential suite against the OMG pilot and its baselines. |
| `vendor/sysml-v2-parser` | The parser, vendored so parser fixes ship with the checks that need them. |
| [`brand/`](brand/README.md) | Logo, icon, colours and how to use them. |
| `planning/` | Open work. |
| `docs/` | Upstream's user and reference documentation; differences are in `FORK.md`. |

To build from source, see [DEVELOPMENT.md](DEVELOPMENT.md).

## Thanks

SysMVP stands on [Spec42](https://github.com/elan8/spec42) by Elan8. Its language server,
semantic engine and command line are the foundation everything here is built on, and most of
the code in this repository is theirs. Thank you for building it in the open and under a licence
that made this project possible. SysMVP follows upstream by merge (see `FORK.md`), is a personal
project, and is not affiliated with Elan8.

The OMG [SysML v2 pilot implementation](https://github.com/Systems-Modeling/SysML-v2-Pilot-Implementation)
is the second reader every check here is compared with. It is downloaded and run only as a test
oracle; none of its code is in this repository.

## Licence

MIT, see [LICENSE](LICENSE). The embedded SysML standard library and the bundled third-party
components keep their own licences; see [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
