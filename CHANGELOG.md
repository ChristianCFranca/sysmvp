# Changelog

All notable changes to SysMVP are documented in this file. SysMVP started from Spec42 0.65.1;
Spec42's history up to that version is in
[docs/history/SPEC42-CHANGELOG.md](docs/history/SPEC42-CHANGELOG.md).

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.16.2] - 2027-01-02

The Model tree opens the views that show an element and adds elements to them, and a usage can have several
types wherever the specification allows it. A model that had no error before can get new ones: see "New
errors and warnings".

### Model tree and views

- Right-click an element of the Model tree and choose **Show in View** to open a view that shows it, with
  the element highlighted.
- **Add to Current View**, in the same menu, writes the `expose` that shows the element in the view on
  screen. Dragging the element to the view with `Shift` held does the same. The
  [guide](docs/user/MODEL-TREE.md) explains both.
- The list of views shows every view inside its package, with nested packages on one line.

### Several types

- An actor, a parameter, the payload of an `accept`, a `succession` and a `binding` can have several types,
  as in `actor x : A, B;`.
- A flow or message reads every type of its item, such as
  `flow of x : Fuel, Inspectable from a.out to b.in;`, and shows them in the diagrams.

### New errors and warnings

These passed without a word before.

- A value written after `:>` is checked: `part x :> engine = ghost;` is an error when `ghost` does not
  exist.
- A name that nothing declares is an error in the type of a `binding` and in the body of a parameter, as in
  `in x : T { ... }`.
- `allocation x :> w = y;` is a syntax error, as `allocation x = y;` was: an allocation has no value.
- An actor bound to a value of an unrelated type gives a warning, such as
  `actor :>> vehicle = chargeVehicle::driver;` when the driver is not a vehicle. An actor bound to an
  attribute is an error, and `actor x = 3;` reports `reference_value_type_mismatch` instead of
  `attribute_value_type_mismatch`.

### Breaking: for programs that use the parser as a library

- `PARSE_AST_VERSION` goes from 323 to 324. `subsets` is the relationship alone on every usage, and
  `FeatureSpecialization::Subsetting` holds one relationship: read the value from the `value` of the usage.
  `PayloadFeature.typing` replaces `type_name` and `type_is_conjugated`. `ActorUsage.declaration` holds the
  whole `UsageDeclaration`. `InOutDecl`, `PayloadClause`, `TransitionEffect`, `FirstStmt`, `SuccessionUsage`
  and `Bind` hold a `TypingRelationship` with every type in place of one type name.

## [0.16.1] - 2027-01-02

The Model tree gets a search, a filter by kind, error marks and a menu. The former name `spec42` is no
longer accepted anywhere, so read the next section if you ever used it.

### Breaking: the name `spec42` is gone

SysMVP no longer brings changes from Spec42, and everything is now called `sysmvp`. Nothing warns about a
former name that is still in use.

- **Command.** Type `sysmvp`; the `spec42` alias is gone.
- **Project file and settings.** Rename `spec42.toml` to `sysmvp.toml`, and settings that start with
  `spec42.` or `sysml-language-server.` to `sysmvp.`.
- **Models that draw a matrix.** The library `Spec42ViewRenderings` is now `SysMVPViewRenderings`. Replace
  the name wherever a model uses it.
- **Environment variables and user folder.** `SPEC42_*` is now `SYSMVP_*`. The data and config folder moved
  from `Elan8/spec42` to `ChristianCFranca/sysmvp`: move your `config.toml` there if you have one.
- **Keyboard shortcuts.** Command ids are now `sysmvp.*`, so bind custom shortcuts again. Side bar views may
  return to their default place once.
- **Generator plugins.** Modules import `sysmvp` and export `sysmvp_*`, and the ABI compatibility token
  changed. Rebuild them.

### Model tree

- Search: click the magnifier or press `Ctrl+F` in the tree to find any element by name, ID, kind or owner.
- Filter: the funnel shows only the kinds you choose, such as requirements, parts or use cases.
- Errors and warnings are marked on the element that has them, up to its package.
- Right-click an item to open it in the Traceability Tree, create a view of it or copy its qualified name.
- Rest the pointer on an item to read its `doc`, such as the text of a requirement.

### Other changes

- The Help links open SysMVP's own documentation.

## [0.16.0] - 2027-01-01

The side bar shows the model as a tree that follows the cursor, and the Action Flow View draws and checks
more of what the specification says.

### Model tree

- The **V** in the activity bar opens the **Model** tree: packages as folders, every element with the icon
  and the colour of its kind, also those without a name. A click goes to the declaration. The
  [guide](docs/user/MODEL-TREE.md) explains the icons, the order and the filter.
- The tree follows the cursor: it selects the element under it in the editor. A button in its title turns
  that off.

### Views

- **Create View...** offers an Action Flow View for a use case, analysis, verification, case or calculation
  that has steps, its own or inherited.
- Action Flow and State Transition Views title the steps and the states that come after other compartments
  (`action flow`, `state transition`).
- The objective of every kind of case is in an `objective` compartment with its text, and no longer among
  the requirements.
- An Action Flow View shows the whole expression of a send, accept or assign action, on more lines when it
  is long, so the receiver stays visible.
- An Action Flow View labels a flow with the type of its payload, and an unnamed flow that has a type with
  `: Type`. It draws a succession from a step to itself, and shows the multiplicity, the default value and
  the redefinition of a parameter.
- An Action Flow View with an `inout` parameter bound across nested actions no longer fails to open.

### New errors

- An `if`, `while` or `until` condition that is surely not Boolean, as in `if 42`.
- A member other than a comment, a `doc` or an annotation in the body of a `fork`, `join`, `merge` or
  `decide`.
- Too many successions at a `fork`, `join`, `merge` or `decide`, now also when `then` writes them.
- `terminate` of something that is not an occurrence, such as an attribute.
- `in attribute`, `out attribute` and `return attribute` with a type that is not a data type.
- The same unnamed `include x;` twice in one body is a repeated name. Name one of them:
  `include use case second references x;`.

### Names and calls

- An unnamed `include x;`, `exhibit x;`, `require x;`, `assume x;`, `frame x;` or `verify x;` takes the name
  of `x`, as `perform x;` did, so `first x then y;` draws its arrow.
- A call of a calculation counts its `in part`, `in item` and `in attribute` parameters.

## [0.15.2] - 2027-01-01

Names that do not exist no longer pass without a word, and an Action Flow View draws use cases. A model
that had no error before can get new errors and warnings.

### New errors and warnings

- The body of an `include` is checked like any other. `actor :>> x` or a value with a name that does not
  exist is an error; it was accepted without a word. The value of an `actor` is checked too, in every use
  case and requirement.
- A name that does not exist is an error in the value of any usage (`action a : A = missing;`,
  `port p : P = missing;`), in the value of the item of a flow
  (`flow of y : Item = missing from a to b`), and in the body of a `stakeholder`, `return`, `succession`,
  `first ... then`, `transition` and `verify`.
- New warnings for an `include` with an actor and no `subject`, and for one whose use case has a subject
  of an incompatible type.
- New warnings for `:>> x` when the type or the included use case has no `x` and the name is found in an
  element around it, and for a value that is the feature itself, such as `actor :>> driver = driver;`.

### Valid models that were refused

- A value is accepted on `state`, `use case`, `analysis`, `verification`, `case`, `constraint`,
  `concern`, `viewpoint` and `stakeholder`, and on `include`, `exhibit`, `assert constraint`,
  `render rendering` and `accept y : Item = x`. It was a syntax error.
- `assign` and `terminate` accept a body, and a `stakeholder` accepts everything that another usage does.
- The body of `satisfy r by x { ... }`, `verify r { ... }` and `entry a { ... }` can use the features of
  `r` and `a`.
- `F::result` and `f.result.x` find a `return` written without a name (`calc def F { return : Item; }`).
  Views, tables and the outline show its name.
- `f.y.k` finds the item of `flow f of y : Item`, and `t.y.k` the item of `action t accept y : Item`.
- A constraint or calculation given as the value of another one (`constraint x : Limit = other;`) is no
  longer reported as a value of the wrong type.
- A package named like a library package (`Actions`, `Cases`, `Calculations`, `Occurrences`, `ISQ`...) no
  longer causes false errors, such as `start` and `done` that do not resolve, in the rest of the project.

### Views

- An Action Flow View of a use case, an analysis, a verification, a case or a calculation draws its steps
  and the arrows between them, and `then include` and `then use case` keep their order.
- A General View shows the type of the item of an `accept`.

## [0.15.1] - 2027-01-01

The editor colours the short name the same way on every element.

### Editor

- The short name of an element, such as `<'UC-01'>`, has the same colour on every kind of element. On a
  use case, a concern, a case or a definition it took the colour of the name, and the name had none.

## [0.15.0] - 2026-12-31

The diagrams show the short name of every element. A generator plugin needs to be rebuilt.

### Views

- Every box, compartment line, port and lifeline in a diagram shows the short name of its element, as in
  `<UC-01> buyTicket : BuyTicket`; only requirements, concerns and connections did.
- In a General View, a use case without an objective of its own shows the text of the one it takes from
  its definition, after `^`. Objectives also stay with **Only names and requirement texts**.
- A click on an arrow of a traceability view opens the line that declares the relationship, also inside
  the objective of a use case, and a click on `«include»` opens the `include`.

### Generator plugins and tools

- **Breaking:** the ABI compatibility token changed, so generator plugins (WASM) must be rebuilt. An
  element of a diagram view has the new fields `objective_is_name` and `objective_is_inherited`, and
  `objective_text` can be an inherited one.

## [0.14.0] - 2026-12-31

Choose the columns of a table with clicks, and turn the trace of an element into a General View. The
Traceability Map is now the Traceability Tree.

### Tables

- The **Columns** button of a table adds, removes, renames and reorders its columns with clicks, and
  writes them in the model in one edit.
- The **Text** column is now called **Doc**. It shows the text of the objective for a use case without a
  `doc` of its own, and a text no longer disappears when another column takes its place without showing it.
- A column can show the text of the objective of a use case (`expose Cases::Case::obj;`), the name of
  each actor (`expose Cases::Case::actors;`), or the `doc` of each element under a title of yours
  (`expose SysML::Element::documentation;`).
- Any view with `render asElementTable` is drawn as a table in the panel, not as a General View.
- A column that selects with a `filter` no longer lists features that only the library declares.
- Taking the sorted column out of a table no longer sorts by another column or leaves the old table on
  screen.

### Traceability

- **Create View...** and a button of the Traceability Tree draw the trace of an element as a General
  View. A window asks how many levels of Why and How it shows, with or without the Related elements, and
  counts them.
- The Traceability Map is now called the Traceability Tree. The panel keeps its place and any shortcut
  you gave it.
- In a traceability matrix, a concern that the `objective` of a use case frames marks the row of the use
  case, not a row named `objective`.

### Views

- **Create View...** always shows the list of views that fit the element, even when there is only one,
  and creates nothing until you choose.
- It also offers the General View of a requirement or a concern, a table of the contents of any package,
  and a traceability matrix with each package that the package traces to. It offers the Sequence View of
  an `occurrence` as soon as it has a part or a port, and no longer a satisfaction matrix that would be
  empty.
- A General View draws the `perform`, `exhibit`, `require` and `assume` arrows to elements that it shows.
- In a Sequence View, a message from a part to itself no longer lies on another message of the same
  event, and a click on a message marks what comes before it, after it or is free, with a legend.
- **Open View in Editor** opens the view that the side bar shows.

### Editing

- A model with a name that is also a package of the built-in libraries, such as `Power` or `Thermal`, can
  be edited again: rename, quick fixes, **Create View...** and the columns of a table were refused.
- A name with an accent that you give to a new view or element is written between quotes, as the language
  requires.

## [0.13.0] - 2026-12-30

A Sequence View now shows on its lifelines which events the model orders, and an exported image says
it too. A generator plugin, or a program that reads the diagram product, needs a change: see
Generator plugins and tools below.

### Sequence View

- The order of the events is drawn on the lifelines, in the panel, in exported images and on the
  command line: follow solid lines and arrows from one event to another, and the order is set;
  otherwise either may come first. A legend under the drawing says so. The rail at the left is gone.
- Click an event to mark what always comes before it, what always comes after it and what is free;
  an exported SVG or PNG keeps the marks.

These solid lines, marks and legend are SysMVP's own, beside the notation of SysML. The
[interpretations of the specification](docs/spec-interpretations.md#what-a-sequence-view-shows-beside-its-notation)
say why, and what the specification allows.

### Views

- A General View draws one line for each flow, with what it carries and an arrowhead where it goes;
  two flows between the same two parts are no longer drawn as one.
- Arrows, triangles and diamonds keep a fixed distance from the bends of their lines, and the triangle
  of a flow always points the way the view reads.
- A button in the Views toolbar hides the grid of dots behind the views; the choice is kept
  (`sysmvp.views.backgroundGrid`).

### Generator plugins and tools

- **Breaking:** the ABI compatibility token changed, so generator plugins (WASM) must be rebuilt.
- **Breaking:** the diagram product is schema 17. In the scene of a Sequence View, read the order from
  `follows` of `events` and `phases`; `unorderedWith` of `rows` and `stretches` are gone.

## [0.12.1] - 2026-12-30

An existing model can get new messages: an error where a redefinition leaves out a direction, and a
warning where a flow runs backwards.

### Views

- **Create View...** works again from the editor's context menu and the Command Palette; it answered
  that no view fits, on any element.
- The Views panel goes to the text where a view is declared: a button in the toolbar and on each view
  of the list, or `F12`.
- Arrowheads, triangles and diamonds in the views stop at the border of the box they point to,
  instead of being painted over it.

### Validation

- A redefinition that leaves out the direction of an `in`, `out` or `inout` feature
  (`ref item :>> back;`) is now an error, as KerML 8.3.3.3.8 requires; write the direction again
  (`in item :>> back;`).
- New warning when a flow runs backwards, leaving an `in` feature or arriving at an `out` one, between
  ports or between actions (modeling guidance; SysML allows it).

## [0.12.0] - 2026-12-29

What you read or type now says `sysmvp`: the command, the settings and the project file. A project or
a settings file with the former names keeps working. A script that downloads the command line from a
release, or that looks for the name of the tool in a report, needs a change: see
Scripts and CI below.

### Names

- The command line is now called `sysmvp`, in its help, the messages and the documentation; `spec42`
  still works as an alias in the archives of a release.
- The settings are now `sysmvp.*` and the project file is `sysmvp.toml`; `spec42.*` settings and
  `spec42.toml` still work where the new name is not used.
- The tools for Copilot chat are now `#sysmvpCheck`, `#sysmvpDoctor`, `#sysmvpModelExport` and
  `#sysmvpExplainDiagnostic`.
- The setting `spec42.workspace.maxFilesPerPattern`, which had no effect, is marked as such.

### Scripts and CI

- **Breaking:** the command-line archives of a release are named `sysmvp-cli-<version>-<platform>`; a
  script that downloads `spec42-<version>-<platform>` needs the new name.
- **Breaking:** SARIF reports name the tool `SysMVP` and JUnit reports `sysmvp`, instead of `spec42`.

## [0.11.2] - 2026-12-28

An existing model can get new messages. A name written at the wrong end of a connector is now an
error, and an `assert constraint` over the ends of a connector, which was never checked, now warns
when the values contradict it.

### Validation

- A connector that redefines or subsets another, as in `interface :>> joint;`, has the ends of that
  one: it is no longer an error, and an Interconnection View draws it as a line.
- `connect a.f to b ::> c.f`, with a name on only one of the ends, is no longer an error and is drawn
  as a line; a name written at the wrong end, as in `connect a.f to a ::> c.f`, now is one.
- An `assert constraint` over the ends of an interface, connection or allocation definition is
  checked at each usage, with the values of what it connects.

### Calculation

- A part bound to a variant that names a usage declared elsewhere, as in `variant heavy;`, has the
  values of that usage.

### Sequence View

- A Sequence View draws the events and `perform` actions that no message reaches, each with its name.

### General View

- The lines between packages that refer to each other are straight, without a slanted line across
  the drawing.
- The arrow of a redefinition is drawn also when other parts in the view inherit the redefined
  feature, and no longer to the copy of another part.
- A derivation is labelled `«#derivation»` also when the view does not expose the connection.
- The arrow of a `not satisfy` says «not satisfy», without the hyphen.

### Interconnection View

- The line of a connector that the exposed part redefines is no longer drawn beside the line of the
  new one.

### Traceability

- A `satisfy` without `by` has its cell in a matrix and its arrow in a General View, from the element
  it is written in; when the requirement is not in the view, a `satisfy requirements` compartment
  names it.
- The Traceability Map names what an element specializes, subsets or redefines, with a click to get
  there, and lists the definitions that specialize a definition under How.

## [0.11.1] - 2026-12-27

### Views

- A part, state or action that specializes another one with `:>` or `:>>` shows the members it
  inherits from it in every view. Before, `part travel :> basic { ... }` showed none of the parts
  that `basic` declares, and `state :>> on { ... }` lost the substates and transitions of `on`.

### Traceability matrix

- A matrix shows again the relationship to an inner part, such as `allocate x to assembly.lens`,
  when its view exposes the part as `Package::Assembly::*`. 0.11.0 lost that cell without a warning.

## [0.11.0] - 2026-12-27

SysMVP draws Sequence Views. An existing model can get new errors: a quantity of the wrong dimension
used to be a warning or pass without a word, and some interfaces, allocations and successions that
the specification rules out are now reported.

### Sequence View

- The Views panel draws an `occurrence` or a use case as an exchange of messages: lifelines, ports,
  events, successions, phases, and messages that cross. Where the model sets no order between two
  messages, the view marks it. The [guide](https://github.com/ChristianCFranca/sysmvp/blob/v0.11.0/docs/user/DIAGRAM-VIEW.md#order-in-a-sequence-view)
  says how to read it.
- Large views stay readable: the lifeline names stay in sight, a phase closes to one bar, a lifeline
  can be isolated, and a click on a message tells which messages the model does not order it with.
- **Create View...** offers a Sequence View for an occurrence or a use case with messages, and
  `spec42 diagram` exports it.
- `then` is read before any occurrence usage in every body, such as `then perform action selfTest;`
  in a part, and the messages of a use case can start and end at events in the body of its `subject`.

### Quantities

SysML 9.8.9.1 rules out the first three cases
([decision](https://github.com/ChristianCFranca/sysmvp/blob/v0.11.0/docs/spec-interpretations.md#quantity-dimensions)).

- A value of another dimension than its attribute, such as `velocity : SpeedValue = 0 [m]`, is an
  error. The message gives both dimensions. `assign` is checked too, and so is a value that writes no
  unit, such as `mass : MassValue = length`.
- Adding, subtracting or comparing quantities of different dimensions is an error.
- `vehicle.mass <= 2000` is an error: a number without a unit is not a mass. Write `2000 [kg]`. A
  comparison with a bare `0` is a warning.
- A unit of another quantity with the same dimension, such as joules for a torque, keeps a warning,
  with its own code `unit_of_another_quantity`.
- A value of dimension 1 for a number, such as `ratio : Real = 5 [rad]`, is a warning, not an error.
- **Fixed:** `energy : EnergyValue = 5 [kW] * 3 [h]` was reported, although the product is an energy,
  and so was a ratio of two quantities given to a number.

### Validation

- Now reported: an interface that joins parts or ports of the wrong type in the short form
  (`connect a.p to b.q`), an allocation with three ends, `if ... then` followed by a declaration
  instead of a name, and `then if ready then store;`, which needs a body in braces.
- **Fixed:** valid models no longer get errors for
  - `private` before `subject`, `require`, `assume`, `frame`, `verify`, `stakeholder`, `entry`, `do`,
    `exit`, `return` or `doc`;
  - `return item ...`, `return calc d : D;` and the other usage keywords after `return`;
  - a body after `actor` or after the target of a succession (`if ready then store { doc ... }`), and
    a `:>>` right after a body;
  - `allocate (a, b);`, named allocation ends, and a named interface end that hides an inherited
    feature;
  - a path in `frame`, `require`, `assume` or `verify`, and a subject typed by its bound value.
- **Fixed:** `assert not constraint` is read as a claim that the constraint is false. It used to warn
  when the claim held.
- The messages for a wrong port, a binding between unrelated types, an action parameter with the wrong
  direction and `verify` outside an `objective` say what is wrong and what to change.

### Calculation

- Now evaluated: calls to your own `calc def`, comparisons of enumerated values, square roots of
  quantities, asserted constraints with parameters, and inherited formulas read through a part, such
  as `designA.total`. A computed unit is simplified, as in `5 [h]`.

### Traceability matrix and tables

- `expose T::*` shows the members `T` inherits, and its private and protected ones, so a relationship
  of an inherited part has its place in the matrix.
- The matrix marks what a `verification` verifies through the objective of its definition.
- A table column declared with `view power ordered :> columnView { expose Station::power; }` shows the
  value the attribute has in each element, also when the element redefines it. A column that exposes a
  feature of a metadata definition, such as `Rationale::text`, shows what the annotations say.
- `render asElementTable` is a table also when its elements are related to each other.
- `spec42 diagram` draws a matrix as the Views panel does, with IDs, verdicts, untraced rows and
  columns, and counts.

### Views

- **Fixed:** connections, flows, bindings, allocations, `satisfy`, successions, transitions and
  messages are drawn on the redefined part they name, and what one part declares no longer shows up in
  another part of the same type.
- A view filter can test a property of the element, such as `not (as SysML::PartUsage).isReference`. A
  filter SysMVP cannot evaluate is reported instead of being ignored.
- An `accept` action in an Action Flow View says what it waits for, such as `after 60 [s]`.
- A State Transition View shows `entry`, `do` and `exit` actions written as `assign`, `send` or
  `accept`, the `doc` of a state, and «parallel» on a `state def`. It no longer draws a dashed line
  between the substates of a parallel state, which SysML does not have.
- A General View writes what each annotation says, such as the text of a `@Rationale`.
- A `variant` is labelled «variant part», or the matching kind, instead of «part».
- The name of a part stays readable when a connection crosses the top of its box, and an
  Interconnection View no longer reports a relationship it cannot resolve when an action of a part has
  a `bind` or a `flow` between its own parameters.
- The `expose`, `filter` and `render` lines above a view can be copied back into the model as they are.

### Generator plugins and tools

- **Breaking:** the ABI compatibility token changed, so generator plugins must be rebuilt. Diagram
  elements gain `is_parallel` and `action_node_text`, and the grid metadata gains `complete`.
- **Breaking:** the diagram product is schema 16. The sequence scene has `lifelines`, `events`,
  `messages`, `successions`, `phases`, `rows`, `stretches` and `contradictions` instead of message
  ordinals and cycle witnesses.
- **Breaking:** the view specification document (`spec42/viewSpecification`) is schema 2: `path` and
  `spelling` carry the written name of each resolved target.
- **Breaking:** in the parser's syntax tree, `NamespaceMember` gains `succession`, and
  `PARSE_AST_VERSION` goes from 322 to 323.

## [0.10.0] - 2026-12-26

The Traceability Map takes the place of the Feature Inspector panel. An existing model can get a new
error: `exhibit` in a part usage with a name that is not declared used to pass without a word.

### Traceability Map

- Place the cursor on an element to follow it up to its need and down to what realizes and verifies
  it, in one tree. The
  [guide](https://github.com/ChristianCFranca/sysmvp/blob/v0.10.0/docs/user/TRACEABILITY-MAP.md)
  says how to read it.
- **Removed:** the Feature Inspector panel. The calculated values a part inherits, which only that
  panel listed, are no longer shown in the editor. `model-export` still has them.

### Validation

- `exhibit` in a part usage names the state it exhibits, and a name that is not declared is reported.
- `frame concern X;` declares a new concern. When a `concern def X` is visible, the new warning
  `framed_concern_hides_definition` says that the definition is not framed and how to frame it.

### Views

- The Grid View marks the concerns each requirement frames, and the General View draws the «frame»
  arrow.
- "Untraced only" in a Grid View says when nothing is untraced, instead of leaving the table as it
  was.
- A view with an arrow into a package that draws another element, such as a `satisfy`, no longer fails.

### Editor

- An element whose quoted name contains an apostrophe is found again by Go to Definition and in the
  views.
- `<` has the same color as `>`, in short names such as `<'REQ-01'>` and in comparisons.

## [0.9.6] - 2026-12-25

An existing model can get new errors: a definition used where SysML asks for a usage, as in
`connect A to B` with `part def A`, and some relationship targets that do not exist used to pass
without a word and are now reported.

### Validation

- `connector_end_not_feature` (error) reports a connection, allocation, succession or transition that
  connects a definition, such as `connect A to B` with `part def A`. Connect usages instead.
- The targets of `redefines` in `use case` and `verification` usages, of `subsets` and `redefines` in
  `enum` usages, and of `references` in cases, concerns, viewpoints and exhibited states are
  resolved, so a target that does not exist is reported as `unresolved_reference`.
- A composite state, requirement, case or view owned by an attribute is reported as
  `attribute_feature_composite`.
- `import`, `alias`, `package`, `dependency` and every definition are accepted inside every
  definition and usage body, such as `port def`, `item def`, `action def` and `state def`. An
  `enum def` still refuses them, as SysML requires.
- Every kind of usage is accepted inside every definition and usage body that SysML allows, such as
  `port` in an `item def`, `state` in an `occurrence def` and `requirement` in an `action def`.
- A usage without a name may open with a spelled relationship, such as `action redefines pump;`,
  `state subsets mode;` or `port defined by FuelPort;`, in every usage kind.
- `state :>> mode { ... }`, a state usage without a name, `allocation allocate a to b;`, an
  allocation without a name, and `bind a = b;` directly in a package are accepted.

### Editor

- Renaming, moving or deleting a model file or its folder no longer leaves the old file in the model,
  which reported imports as `ambiguous_import_target` until the window was reloaded. If the old file
  is still open in a tab, it leaves the model when the tab closes.

### Views

- A `connection` with a keyword, such as `#conflict connection`, is a relationship in the Grid View
  matrix. One that joins three elements or more marks every pair and counts as one.
- The General View draws a connection as SysML does: a line between two elements, or a dot with a
  line to each of three or more, labelled with its keyword and name.
- `render asElementTable` lists what each connection joins under Connects, and shows the `doc` text of
  any element, not only of requirements.
- A Grid View that repeats the same `expose` is a square matrix of how those elements relate to each
  other, such as conflicts between concerns; before, it had no columns. When an `expose` gives no
  rows or no columns, the view says why.

### Generator plugins

- **Breaking:** plugins must be rebuilt against the new generator ABI, whose element table gains the
  `Connects` column kind.

## [0.9.5] - 2026-12-25

### Validation

- New warning when a flow connects items of unrelated types, such as `Fuel` to `NotFuel`, also
  without `of`. It is modeling guidance: SysML allows it.
- `succession flow` is accepted directly in a package.
- `attribute def`, `interface def` and `individual def` are accepted inside a `part`, and
  `individual def` inside a `part def`.
- A library imported only inside a definition or usage, such as
  `part p { private import StateSpaceRepresentation::*; }`, is now loaded.

### Views

- Compartments show the value of each feature, such as `:>> length = 600 [m]`, and list features in
  the order of the model text.
- Inherited features (`^`) and the element's own share one compartment, inherited first.
- `:>`, `::>` and `:>>` stay on a feature line and on an element's name line when the general end is
  not in the view.
- A `port def` no longer lists its implicit conjugate (`~FuelPort`) under `members`.
- In an Interconnection View, a flow with no connection or interface under it is a line of its own,
  with the arrowhead at the end it goes to. Several between the same ports are parallel lines.
- In an Interconnection View, the item type of a flow is always the label next to its arrow, with
  the interface or connection label after it.
- An Interconnection View over a package that declares an `item def` draws its parts instead of
  failing.
- When a view cannot be drawn, the panel names it and says why instead of keeping the previous
  drawing.
- Deleting the model's last view clears the Views panel: its drawing and its name used to stay until
  the window was reloaded.

### Generator plugins

- **Breaking:** plugins must be rebuilt against the new generator ABI, whose diagram elements carry
  `value_part` and `name_is_implied`.

## [0.9.4] - 2026-12-24

### Requirements

- New error `satisfy_by_own_subject` when the name after `by` is the requirement's own subject, as in
  `satisfy heaterPower by heater;` with `subject heater`. It gives the qualified name to write
  instead. Before, the `satisfy` disappeared from the traceability matrix without a warning.

### Documentation

- The Grid View pictures on the Marketplace page, in the README and in Get Started show the matrix
  with only `#derivation`, the way it is read in practice.

## [0.9.3] - 2026-12-24

An existing model can get new errors: names that do not exist inside `:>> x { ... }`, or in the
value of a requirement's subject, used to pass without a word and are now reported.

### Requirements

- SysMVP now says whether each `satisfy` holds for the values in the model. One that the values
  contradict is the warning `requirement_not_satisfied`, with the values, and the verdict appears on
  hover, in the General View and in the Grid View. When a claim cannot be calculated, the hover and
  the Grid View say why, and Problems stays quiet.

### Calculations

- Values convert between units of the same quantity, so `12000 [g] <= 10 [kg]` is evaluated.
- `sum` counts every value of a part with a fixed multiplicity: `sum(wheels.mass)` over `Wheel[4]`
  adds four masses. With an open multiplicity such as `[*]`, the sum is left undecided instead of
  counting one.
- `1 / 2` evaluates to 0.5 instead of 0.
- `a / b ^ 2` and mixes of `and`, `or` and `xor` are evaluated in the order the KerML specification
  gives.

### Validation

- Unknown names inside `:>> x { ... }` and in the value of a requirement's subject are reported.
- `metadata X { ... }` is accepted in every body that accepts `@X { ... }`, such as requirements,
  use cases, verifications, states and ports.
- `:>> engine { ... }`, without a kind keyword, no longer gets a false
  `incompatible_subset_redefine_kind` warning.
- New warning `library_unit_wrong_factor` on each use of `tonne` or `'astronomical unit'`, which the
  OMG library declares with a wrong conversion factor, with the right value to write.

### Views

- The Grid View groups rows and columns by element type, fills each cell with its relationships, and
  isolates `satisfy`, `verify` or `#derivation` with one click; what that relationship misses turns
  yellow.
- The General View labels a `#refinement` dependency, or one with any other prefix keyword, on its
  arrow.

### Generator plugins

- **Breaking:** plugins must be rebuilt against the new generator ABI, whose satisfy nodes carry the
  settled verdict.

## [0.9.2] - 2026-12-21

### Editor

- Highlighting by SysML category: `doc` text is no longer greyed out as a comment, and
  definitions, usages, requirements, metadata, relationships and enum values each get a token
  type you can recolour by name (`sysmlDoc`, `sysmlDefinition`, ...).
- New warning when an interface end points to a port whose items go the other way. It is modeling
  guidance: SysML allows it.
- The type hint of an interface end typed by a conjugated port shows `~Port`.

### Views

- The Interconnection View labels each flow with the type of the item it carries, next to its
  arrow, and shows `«interface» name : Type` on one line.
- The Interconnection View draws each interface's flows on that interface's own line. Two
  interfaces between the same two ports used to put all their flows on the first one and leave
  the other line without any.

### Extension

- The Get Started walkthrough and the diagnostic explanations take the SysML 2.0 and KerML 1.0
  specifications as the reference, no longer the OMG pilot.
- The Marketplace page opens with the SysMVP banner.
- The extension's Details tab shows its images in every VSIX, including test builds.

## [0.9.1] - 2026-12-21

### Views

- The Views panel exports PNG at twice the drawn size, with the editor's background or a
  transparent one.
- View and package filters also see metadata declared in an element's own body with
  `metadata m : M;`. An annotation written outside the element (`@M about X;`) still does not
  count, as the specification requires: filters read the metadata the element owns.
- The original Spec42 views panel and its `spec42.views.showOriginal` setting are removed. The
  SysMVP Views panel covers opening, creating and exporting views.

### Extension

- The Marketplace page has a Changelog tab, shows the kettle model to start with, and its images
  follow each release instead of the main branch.
- Each platform is published to the Marketplace on its own and checked before the next. In 0.9.0
  only the Apple silicon package reached the Marketplace, so Windows, Linux and Intel Mac could
  not install it from there.

## [0.9.0] - 2026-12-21

The first SysMVP release. The version starts again below 1.0: SysMVP is a new extension
(`christiancfranca.sysmvp`), not a continuation of Spec42's numbering.

### Validation

- **The specification is the reference.** 856 normative rules of SysML 2.0 and KerML 1.0 were
  mapped clause by clause; 365 of them have a model that breaks the rule and one that follows it,
  and CI fails a pull request that breaks one. Where the pilot checks nothing and the text needs
  reading, the decision is written down in `docs/spec-interpretations.md`.
- **The OMG pilot as a second opinion.** CI runs the pilot implementation over its Xpect
  validation tests and example corpus and fails a pull request that adds a divergence where the
  specification is clear. 251 of the pilot's 254 errors are errors on the same line (79 in
  Spec42 0.65.0), and 1 of 334 valid files gets a false error.
- On a new battery of 134 pairs written only from the specification and never used to fix the
  tool, SysMVP finds 126; the method and the other tools' results are in
  `docs/testing/TOOL-COMPARISON.md`.
- A name that does not resolve is an error, and so is a specialization target or feature-chain
  segment that does not resolve.
- New errors from the specification: usages typed by the wrong kind of definition and
  specializations across kinds; connection, interface, binding and succession ends and end
  multiplicity; accessibility of private and protected members; indistinguishable member names
  and inherited names reused without `redefines`; empty and non-printable names; composite
  features of attributes; subject and objective position; `frame`, `verify` and `include`
  targets; invocation arity; control nodes; constraints whose result is not Boolean; untyped enums;
  duplicate `entry`/`do`/`exit` in a state; element filter conditions; seven syntax forms the
  grammar does not admit, and `not @M` without parentheses, with the fix named.
- Names now resolve through inherited and redefined members, named connector ends, perform and
  state bodies, send and accept payloads, feature chains through constructors and values, and
  global qualification of a shadowed library root.
- No longer reported: connections between actions or other occurrences, successions to a use
  case's start and done, and metadata bodies that redefine an item.
- The parser is vendored and accepts `X::*[f]` filtered imports and the recovery cases that used
  to report false syntax errors.
- Own documented warnings, never errors: two `import X::*` bringing the same name, a package that
  shadows a library root (top-level packages included), flow items of unrelated types, two root
  packages with the same name, incompatible unit dimensions, and ports connected so that nothing
  can flow (ports with features in both directions included; port delegation is not flagged).

### Views

- A new view renderer draws the views declared in the model with the SysML v2 graphical
  notation, in light and dark themes: General View, Interconnection View (flows with their
  items, interfaces, bindings, border ports), Action Flow View (pins, control nodes, swimlanes),
  State Transition View (nested and parallel states), use cases and requirements.
- A view that exposes a package applies the package's `filter` to what it shows.
- A Grid View with two `expose` statements becomes a traceability matrix, with gaps visible and
  CSV export.
- The Views panel has a view picker (`/`), pinned and recent views, can follow the cursor,
  changes layout direction per view, and exports SVG with fonts embedded.

### Editor

- New name and identity: SysMVP (the most valuable player of SysML v2), subtitled "SysML v2
  modeling for VS Code", with its own icon, file icons and colours. Settings and command
  ids keep the `spec42.` prefix.
- A Get Started walkthrough and a Get Started page in the side bar.
- One VSIX per platform: Windows, Linux, macOS (Apple silicon and Intel).

### Breaking

- The generator protocol adds `element` and `parallel` to state-transition vertices and `origin`
  to state transitions; rebuild generator plugins against the new compatibility token.

### Removed

- Doc42 and ModelApps, the Examples panel, the Zed extension, the GitHub Action and the
  documentation site. Upstream's own Views, Help and Library panels are still there behind
  `spec42.views.showOriginal` and `spec42.sidebar.showOriginal`.

[Unreleased]: https://github.com/ChristianCFranca/sysmvp/compare/v0.10.0...HEAD
[0.10.0]: https://github.com/ChristianCFranca/sysmvp/compare/v0.9.6...v0.10.0
[0.9.6]: https://github.com/ChristianCFranca/sysmvp/compare/v0.9.5...v0.9.6
[0.9.5]: https://github.com/ChristianCFranca/sysmvp/compare/v0.9.4...v0.9.5
[0.9.4]: https://github.com/ChristianCFranca/sysmvp/compare/v0.9.3...v0.9.4
[0.9.3]: https://github.com/ChristianCFranca/sysmvp/compare/v0.9.2...v0.9.3
[0.9.2]: https://github.com/ChristianCFranca/sysmvp/compare/v0.9.1...v0.9.2
[0.9.1]: https://github.com/ChristianCFranca/sysmvp/compare/v0.9.0...v0.9.1
[0.9.0]: https://github.com/ChristianCFranca/sysmvp/releases/tag/v0.9.0
