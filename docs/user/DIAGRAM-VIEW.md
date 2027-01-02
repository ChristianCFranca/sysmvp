# Diagram views

The **Views** panel draws the views your model declares in the SysML v2 graphical notation. It
lives in the **SysMVP** container of the secondary side bar (right side of VS Code), above the
[Traceability Tree](TRACEABILITY-TREE.md).

Views are projected from the same analysis publication the editor and CI use, then laid out and
drawn by the view renderer. The diagram is a presentation of the resolved model, never a second
place to define semantics.

## Opening the view

- Click the **V** in the activity bar and then **Open View** on a view of the
  [Model tree](MODEL-TREE.md), or
- run **SysMVP: Open Views** from the Command Palette (**SysMVP: Open Views (side bar)** does the
  same), or
- open the secondary side bar (**View → Secondary Side Bar**) and select **Views**.

## Choosing a view

Views come from `view` usages typed by a standard view definition (for example `GeneralView`,
`InterconnectionView`) with `expose` clauses that name the model elements to include.

Click the view name in the toolbar, or press `/`, to search every view by name, package or kind.
Each view is inside the package that owns it. Packages that hold nothing but the next one share a
line, as in `Vehicle › Views › Structure`, and a package with a single view is already open. Pin the ones you use with the star; the last
ones you opened are listed first. **Follow** opens the views that show the element at the
editor's cursor.

From the [Model tree](MODEL-TREE.md#finding-an-element-in-the-views), **Show in View** opens a view that
shows an element, with the element highlighted.

To read or change a view's text, use the **Go to declaration** button in the toolbar, or press `F12`:
the editor opens where the view is declared, with its name selected. Each view in the list has the
same button, and `F12` works on the highlighted one. The view on screen stays.

A model that declares no view the panel can draw says so. Declare one in the text, or use
**Create View...** below.

### Creating a view of an element

Put the cursor in a package, requirement, concern, part, state, action, calculation or any kind of
case, or in an occurrence with parts or ports, and choose **Create View...** from the editor's
context menu. The
cursor can be on the element's name, keyword or type, or anywhere inside its body: SysMVP picks the innermost element a view fits,
and the list names it. The list opens even when one view alone fits, and nothing is written until you
choose. The light bulb offers the same on the line that declares the element. SysMVP offers the views
that fit:

| Element | Views |
| --- | --- |
| Package that holds requirements | Requirements table; satisfaction matrix, if elements of the package itself satisfy them |
| Package without requirements | Table of its contents |
| Package whose elements trace to others | Traceability matrix with each package they trace to |
| Package | General View of its contents |
| Requirement definition or usage | General View of the requirement |
| Concern definition or usage | General View of the concern |
| Part definition or usage | Interconnection View; General View of its structure |
| State definition or usage, including `exhibit state` | State Transition View |
| Action definition or usage, including `perform action` | Action Flow View |
| Use case definition or usage | General View of the use case with its actors and subject; Action Flow View, if it has steps; Sequence View, if it has messages |
| Calculation, case, analysis or verification, definition or usage, with steps of its own or inherited | Action Flow View |
| Occurrence definition or usage with parts or ports, also before it has messages | Sequence View |
| Any element with something above or below it, or related to it, in the [Traceability Tree](TRACEABILITY-TREE.md) | [General View of its traceability](#a-view-of-an-elements-traceability) |

A traceability matrix has the package you are in on the rows and the other one on the columns. SysMVP
offers one for each package that a `frame`, `#derivation`, `satisfy`, `verify`, `allocate`,
`dependency` or connection with a keyword leads to or comes from, and one of the package with itself
where it relates its own elements. A package without such relationships has no matrix to offer: it
would be empty. The matrix lists the members of each package, and also what they hold
(`expose Needs::**`) where a relationship ends there, such as at a requirement inside another one.

The new view is declared right after the element, named after it (`carConnections`,
`requirementsTable`), and opens in the Views panel. A view is a package member, so the view of an
element nested in a definition, such as `part power : Power;` inside `part def Drone`, is declared
after `Drone` in its package and exposes `Drone::power`. It is plain SysML that you can edit like any
other view. Where a view already shows the element that way, **Open View** opens it instead.

### A view of an element's traceability

**General View of its traceability...**, in **Create View...**, draws the trace that the
[Traceability Tree](TRACEABILITY-TREE.md) lists: where an element comes from and what realizes it, in
one drawing. The tree has a button for the same. A window asks what the view shows:

| Choice | Meaning | At first |
| --- | --- | --- |
| **Why** | Where the element comes from, above it | Everything |
| **How** | What realizes and verifies it, below it | Exactly 2 levels |
| **Related** | Its other direct links, such as a `dependency`, beside it. Not the Why or How of those elements | Off, unless it is all there is |
| **Only names and requirement texts** | Leaves out attributes, ports, parts and the other compartments. The objective of a use case is a requirement, so its text stays | On |

**Everything** takes a side to its end, and **Exactly** takes the number of levels you give. The window
counts the elements as you choose. It also estimates, from the shape of the trace, whether names are
legible with the view at full screen (1920 × 1080). There is no limit: a view that needs zoom is
created all the same. Where fewer levels of How would make it readable, a button offers that number.

SysMVP writes the choice as plain SysML, in the package of the element:

```sysml
view shutOffTraceability : StandardViewDefinitions::GeneralView {
    doc /* Traceability of shutOff. Why: everything. How: 2 levels. Related: none. */
    expose shutOff;
    expose boil;
    expose base;
    render Views::asTreeDiagram {
        attribute showCompartments = false;
    }
}
```

- **The view does not follow the model.** It has one `expose` for each element, so an element you
  add to the trace later is not in it. No `filter` of the language can say "all that leads to this
  element". The `doc` keeps your choice, to create the view again. The tree is always current.
- **An element without a name** cannot be exposed. The window says how many there are.
- **A level is not always one row.** An element goes below everything it realizes, so one that is
  linked to two levels goes below both. In a loop, some elements of Why can end up below.
- **A related element** that has other links in the view is placed by those, above or below.

The tree arrangement is of the views that declare `showCompartments` in `asTreeDiagram`, as above. With
`true`, the boxes show every compartment. A view with a plain `render Views::asTreeDiagram;` is drawn
as any other General View. The attribute is SysMVP's own; other tools read it as an attribute of your
rendering.

### Views that cannot be drawn

A view is drawn as the standard view definition that types it, directly or through
specialization. A view typed only by a view definition of your own that specializes none of
them, such as `view def TreeView;`, has no view kind to draw it. Type it by a standard view
definition, or make your definition specialize one (`view def PartsTreeView :> GeneralView;`).
`sysmvp diagram` lists such views as `not-drawable` with the reason.

## Staying in sync

The view re-generates on its own whenever the model changes — there is no manual refresh button.
The language server emits a notification after each workspace publication rebuild and the view
reconciles against it. A backoff reconcile loop runs whenever the view is visible and its render
does not match the current publication, so a slow index, a missed notification, a language-server
restart, or a stalled webview all recover with no user action.

## Toolbar

| Button | Action |
| --- | --- |
| View name, or `/` | Search and open a view. |
| **Follow** | Open the views that show the element at the editor's cursor. |
| **Go to declaration**, or `F12` | Open the text where the view is declared. |
| **Fit** | Fit the whole view to the panel; the width of a Sequence View. |
| **1:1** | Show the view at its actual size. |
| Direction | Read the view left to right or top to bottom; remembered per view. |
| **Event names** | On a Sequence View: show the names of all the events, or only those that tell something. |
| **Collapse all**, **Expand all** | On a Sequence View with phases: close or open all of them. |
| **Isolate lifeline** | On a Sequence View: show only the messages of the lifeline you clicked. |
| Background grid | Show or hide the dots behind the view (`sysmvp.views.backgroundGrid`); exports never have them. |
| Theme | Draw the view light or dark (`sysmvp.views.theme`: `auto` follows the editor). |
| **CSV** | A Grid View's table or matrix as CSV, as you see it. |
| **SVG** | The view as a standalone SVG with its fonts embedded. |
| **PNG** | The view at twice its size, with its background or with a transparent one; element fills and frames are kept. |

Exports use the theme the view is drawn in. Click an element to open its declaration.

The [Traceability Tree](TRACEABILITY-TREE.md) follows: it shows why the element you clicked exists and
what realizes it.

## Reading a compartment

A compartment lists members in the order of the model text, each written as it was declared:

| Line | Meaning |
| --- | --- |
| `length : LengthValue` | A feature and its type. |
| `:>> length = 600 [m]` | A redefinition without a name of its own, with its value. |
| `strip :>> designator` | A redefinition that gives the feature a new name. |
| `^width : LengthValue` | An inherited feature. Inherited features come first, and only when the general type is not in the view. |

A `satisfy` whose requirement is not in the view is a line under `satisfy requirements`: `maxMass`,
`not maxMass` for a `not satisfy`, or `maxMass by rotor` when it names another element. With the
requirement in the view, it is an arrow from the element that satisfies it, with or without `by`.

A `port def` does not list the conjugate (`~FuelPort`) that it declares implicitly; `~` appears where a
port uses it, as in `inlet : ~FuelPort`.

A long value is cut with `…`; click the element to read it in the text. When a type or feature that
an element specializes is not in the view, the element's name line says it: `GrassStrip :> Runway`.

## View kinds

A view's kind comes from the standard view definition that types it. The panel draws these:

| View kind | Shows |
| --- | --- |
| **General View** | Definitions, usages and the relationships between them, with compartments; packages as folders; use cases with actors and subjects; requirements with doc, subject, constraints, `satisfy`, `verify` and `frame`; arrows for `perform`, `exhibit`, `require` and `assume` to an element that the view shows; what each annotation says, in a `metadata` compartment. |
| **Interconnection View** | Parts, ports on the part boundary, connections, interfaces, flows with their items, and bindings. What an action binds or passes between its own parameters is drawn in an Action Flow View. Flows that share their ends with a connection or interface are arrowheads on its line; a flow with no connection under it is a line of its own. |
| **Action Flow View** | Actions, successions, control nodes, parameters and swimlanes. An `accept` action says what it waits for: a payload, `after 60 [s]`, `at noon`, `when level > limit`. |
| **State Transition View** | Nested and parallel states, each with its `doc` text and its entry, do and exit actions, and transitions labelled by their trigger, guard and effect. |
| **Sequence View** | An `occurrence` or a use case as an exchange of messages: a lifeline for each part, and for each port that has events of its own; messages with their items; events, successions and `perform` actions; a titled area for each `timeslice`. See [below](#order-in-a-sequence-view). |
| **Grid View** | With two `expose` statements, a traceability matrix: rows from the first, columns from the second, grouped by element type. Otherwise a table of the exposed elements. With `render asElementTable;`, a table of each element's ID, name and `doc` text (for a case without one, its objective's); connections also list what they connect. A view of another kind with that rendering is a table too. A rendering can declare [more columns](#columns-of-a-table). |

An element's short name comes before its name wherever a diagram writes it: `<UC-01> buyTicket : BuyTicket`.

Other standard view kinds (Browser, Geometry) are not drawn yet.

### Order in a Sequence View

Time runs down the page. Two things in the model set the order: a succession (`then`,
`first a then b`) and each message, which is sent before it is received. Where the model says
nothing, the messages stand in the order you wrote them, and the view does not pretend that this
order means something. To compare two events, follow the solid lines and the arrows down the page:

- If they lead from one event to the other, on any lifeline, the first always comes before the second.
- If they do not, either may come first, whatever their height in the drawing.

A legend under the drawing says the same, so an exported image can be read without the panel.

- A lifeline is solid between two events that the model orders, and dashed elsewhere. When the order
  passes over an event that is free, a solid line goes round it. A line that is cut by a gap goes
  under the one that crosses it: the two do not meet.
- A message is slanted when something else happens between its two ends, as when two messages cross in
  transit.
- A succession between two lifelines is a dashed arrow. One within a lifeline is the solid line
  between its events. An arrow from one phase to the next says that everything in the first comes
  before everything in the second.
- When the successions contradict each other, the view still draws every message. The events that
  the model orders in a circle are red, with the messages between them and the `then` that closes
  the circle: no run can follow all of it. The legend says so, and in the panel a notice names what
  the circle goes through, also when it is phases or occurrences that are not drawn.

An event is named where its name tells something, such as an event without a message or with a
multiplicity. **Event names** in the toolbar shows all of them.

An `event occurrence` or a `perform` action that no message reaches is a point on the lifeline when
the occurrence or use case itself declares it, in one of its parts, or orders it with a succession.
What a part only has from its definition is left out, since the definition also serves other
scenarios. An event outside every part has no lifeline to stand on, and is not drawn.

Click an event to compare all the others with it. It gets a ring. A triangle that points up marks
what always comes before it, one that points down what always comes after it, and a hollow circle
what is free. Click a message to compare the events with it in the same way: its line is thicker, and
its two events have the ring. An event is free when the model leaves its order open with the sending
or with the receipt, and the line under the drawing names the messages this concerns. The exported
SVG and PNG keep the marks and their legend, for a slide about that one event or message. Click it
again, or an empty place, to clear them. When the model contradicts itself, the marks leave
out the `then` that closes the circle. The same event on two lifelines (`event bell;` in two parts)
is marked as free, although it is one moment.

The solid lines, the marks and the legend are SysMVP's own, not SysML notation: they show the order
that the text of the model already sets, and add nothing to it. The [interpretations of the
specification](../spec-interpretations.md#what-a-sequence-view-shows-beside-its-notation) say why,
and what the specification allows.

### Large Sequence Views

A view with many lifelines opens at its own size when it would be too small to read. As you drag it,
the boxes of the lifelines stay at the top, and the name of a message moves along its line to stay in
sight. Three things make it smaller:

- **Phases.** Click the title of a `timeslice` to close it to one bar, which says how many messages and
  lifelines it holds, and again to open it. **Collapse all** and **Expand all** do it for every phase.
  The lifelines that no open phase uses are left out while some phase is open. To open the declaration
  of a phase, click its name.
- **Isolate lifeline.** Click the box of a lifeline to see its messages stand out, then **Isolate
  lifeline** to hide the others. **Show all lifelines** brings them back.
- **Fit** fits the width, since time runs down the page.

An exported SVG or PNG shows what you see: closed phases stay closed. It repeats the names of the
lifelines at the start of each open phase, since a page has no boxes that follow you down.

### Use cases in a General View

SysMVP uses the shorthand notation in SysML v2 Table 23 and §8.2.3.25. Definitions use square-cornered boxes and usages use rounded boxes. An actor appears as a stick figure and a subject appears in a separate box labelled `subject`. Plain lines join the parameters to the case. A solid line with an open arrowhead labelled `«include»` points from the including case to the included case. A case can appear on its own when the view shows neither a subject nor actors. A case shows the text of its objective. One that it takes from its definition starts with `^`, and is left to the definition when the view shows that too.

The view's exposes and filters determine which nodes appear. A parameter line or include arrow appears only when the view shows both ends. The [ticket-machine model](https://github.com/ChristianCFranca/sysmvp/blob/main/tests/fixtures/use_case_general_view.sysml) contains two General Views you can compare. [OMG SysML v2, Part 1](https://www.omg.org/spec/SysML/2.0/Language/PDF)

Where a view cannot be drawn completely, the panel reports the reason instead of guessing. Coverage
per release is tracked in the [conformance matrix](../reference/CONFORMANCE-MATRIX.md), and how
each drawn symbol compares with the specification's notation in the
[diagram notation assessment](../reference/DIAGRAM-NOTATION-ASSESSMENT.md).

## Diagrams are read-only

The Views panel draws the model; the SysML text is the one place you change it. Rename an element,
add a part or a `satisfy`, or declare a new view in the editor, and every view, table and matrix
that shows it refreshes once analysis of the changed text finishes. Views are laid out
automatically each time they are drawn.

To show one more element in the view on screen, you can leave the `expose` to SysMVP: choose **Add to
Current View** on the element in the [Model tree](MODEL-TREE.md#adding-an-element-to-a-view), or drag it
from there to the drawing with `Shift` held.

## Reading a traceability matrix

A Grid View with two `expose` statements puts the first on the rows and the second on the columns.
Both are grouped by element type, and a cell shows one block per relationship:

- The small triangle points at the end the relationship points at: left for the row, up for the
  column.
- `sat` is a `satisfy` and `not sat`, drawn as an outline, a `not satisfy`. The other blocks are
  `ver` (`verify`), `der` (`#derivation`), `ref` (`#refinement`), `frame`, `alloc` (`allocate`) and
  `dep` (`dependency`).
- A `dependency` or `connection` with a keyword of your own, such as `#conflict`, shows the first
  letters of the keyword (`conf`). A connection has no direction, so its block has no triangle. A
  connection without a keyword is not in the matrix.
- A sign after `sat` or `not sat` says whether the model's values back that statement: `✓` when
  they do, `✗` on solid red when they contradict it, and `?` when they do not decide it. `not sat ✓`
  is therefore a correct statement about a requirement that is not met.

**All** shows every relationship. Click one, such as `verify`, to see only that relationship and the
element types it relates; click it again to go back, or hold Ctrl (Cmd on a Mac) to combine several.
Yellow marks the rows and columns without any relationship shown: under **All** they trace to
nothing, under `verify` they are the requirements nothing verifies.

**Untraced only** keeps just the yellow rows and columns. It combines with the relationship you
clicked: under `verify`, it also lists a requirement that is satisfied but not verified. When nothing
is missing, a message says so in place of the table. The SVG, PNG and CSV exports follow what the
panel shows, that message included.

An element that both statements expose is on both axes. Repeat the same `expose` to see how the
elements of one group relate to each other, such as conflicts between concerns:

```sysml
metadata def <conflict> ConflictMarker {
    :> annotatedElement : SysML::ConnectionUsage;
}
#conflict connection <'C-01'> speedSafetyPrice
    connect (Concerns::fastBoiling, Concerns::childSafety, Concerns::lowPrice) {
    doc /* A hotter surface needs insulation, which costs money. */
}

view concernConflicts : GridView {
    expose Concerns::*;
    expose Concerns::*;
}
```

Each relationship then appears twice, in the row of each of its ends, with the triangle at the same
end both times. A connection between three elements or more fills the cell of every pair of them. The
filters, the trace counts and the total in the corner count each relationship once.

The same conflicts can be read in two other ways:

```sysml
view conflictMap : GeneralView {
    expose Concerns::*;
}
view conflictList : GridView {
    expose Conflicts::*;
    render Views::asElementTable;
}
```

The General View draws a connection as the specification does: a line between two elements, or a dot
with a line to each of three or more. A connection with a keyword is drawn whenever the view shows the
elements it connects, and its label says the keyword. The table lists one connection per row, with the
elements it joins under **Connects** and its `doc` under **Doc**.

A `dependency` is a dashed arrow with its name, if you gave it one (`dependency formatFromStandard from
pictureFormat to JpegStandard;`), under its keyword, if it has one (`«#refinement»`). Two dependencies
between the same elements are two arrows when their names or keywords differ.

To choose the elements instead, filter the `expose` statements:

```sysml
view requirementsToParts : GridView {
    expose Specification::*[@SysML::RequirementUsage];
    expose Design::*[@SysML::PartUsage];
}
```

### Columns of a table

A rendering that specializes `asElementTable` declares the columns to add, one `columnView` each, and
the view renders it:

```sysml
private import Views::*;
private import ModelingMetadata::*;

rendering designColumns :> asElementTable {
    view powerDemand ordered :> columnView { expose Station::powerDemand; }
    view yearlyCost ordered :> columnView { expose Station::yearlyCost; }
    view rationale ordered :> columnView { expose Rationale::text; }
}
view designFigures : GridView {
    expose Design::*[@SysML::PartUsage];
    render designColumns;
}
```

The columns come in the order they are declared, each under its name. `ordered` is there because
`columnView` is ordered, and a feature that subsets an ordered one must be ordered too.

- **An attribute.** Each cell is the value the attribute has in the element of the row, whether the
  element writes it, inherits it or redefines it. A formula is evaluated with the values of that
  element; where a value is missing, the cell shows the formula. The cell is empty when the
  attribute has no value or the element does not have the attribute.
- **A requirement or the objective of a case.** Each cell is its text: its `doc`, or the `doc` of its
  definition when it has none.
- **A feature of the library that collects others**, such as the actors of a case. Each cell names the
  ones the element of the row declares or inherits. The cell is empty when it has none.
- **A feature of a metadata definition.** Each cell is what the annotations of the element say:
  `Rationale::text` and `Issue::text` give the text of each `@Rationale` and `@Issue`, one line for
  each annotation. `Risk::totalRisk` gives its `probability` and `impact`.
- **Several features.** A column that exposes features of different names lists them,
  `mass = 2.5, power = 130`. A column without an `expose` lists the features of the element that its
  `filter` selects.

When only one view needs the columns, declare them in its `render`:

```sysml
view useCases : GridView {
    expose Ticketing::*;
    filter @SysML::UseCaseDefinition;
    render Views::asElementTable {
        view Subject ordered :> columnView { expose Cases::Case::subj; }
        view Actors ordered :> columnView { expose Cases::Case::actors; }
        view Objective ordered :> columnView { expose Cases::Case::obj; }
    }
}
```

These exposures work for any model, because they name the library's own features:

| Column | `expose` |
| --- | --- |
| Subject of a case | `Cases::Case::subj` |
| Actors of a case | `Cases::Case::actors` |
| Text of the objective of a case | `Cases::Case::obj` |
| Subject of a requirement | `Requirements::RequirementCheck::subj` |
| Concerns a requirement frames | `Requirements::RequirementCheck::concerns` |
| `doc` of any element | `SysML::Element::documentation` |
| Text of a requirement | `SysML::RequirementUsage::text`, `SysML::RequirementDefinition::text` |

Every table has a **Doc** column without declaring it. It shows the `doc` of each element. For a case
that has no `doc` of its own, it shows the `doc` of the objective. When a column you declare shows one
of these texts, **Doc** leaves that cell empty, and when your columns show all of them the table has no
**Doc** column. To give it another title, declare a column with one of the last two exposures.

#### Choose the columns with clicks

**Columns**, in the toolbar of a table, opens a window under it that writes these declarations for
you.

![The Columns window](../pictures/columns-window.png)

- **In the table** lists the columns there are. Type to change a title, drag or use the arrows to
  change the order, and take a column off with the cross. **ID** and **Name** are always there, and
  so is **Doc** until your columns show every text in it.
- **Available** lists what the elements in the rows can show: the subject, the actors and the text of
  the objective of a case, their attributes, the metadata written on them. Beside each one is the
  number of rows that have a value.
- **SysML** shows the lines the change writes and removes.

The table follows each choice at once. The model changes when you press **Apply**, in one edit: one
`Ctrl+Z` in the editor takes all of it back. The file is left unsaved, like any other edit.

What you wrote by hand stays: a column the window cannot describe keeps its text and its comments,
and you can still move it, rename it or take it off. The `</>` beside a column goes to its line in
the model.

When several views use the same `rendering`, the window asks what to change. **Change only this
view** copies the columns into the view and leaves the rendering as it is. A rendering of a library
is never changed: the columns are copied into the view.

A traceability matrix has no columns to choose: its columns are the elements of the second `expose`.

#### Metadata in a General View

A General View needs no column for metadata: it writes what the annotations say in the element's
`metadata` compartment.

### Which requirement frames which concern

A `frame` relates a requirement to the concern it addresses. Put the requirements on the rows and the
concerns on the columns: a yellow column is a concern that no requirement frames. A use case frames
concerns through its `objective`, so its row carries those marks.

```sysml
package Needs {
    concern def BrakingConcern;
    requirement safeStop {
        frame concern braking : BrakingConcern;
    }
}

view needsToConcerns : GridView {
    expose Needs::*[@SysML::RequirementUsage];
    expose Needs::*[@SysML::ConcernDefinition];
}
```

The columns can also be concern usages, framed as `frame safety;` or `frame concern c :> safety;`. When
the view shows only the definitions, such a frame marks the definition of the usage. A requirement also
has the frames it inherits from its definition.

Give the framed concern a type. `frame concern BrakingConcern;` declares a new concern that has nothing
to do with the definition, so its cell stays empty; SysMVP
[warns about it](VALIDATION.md#frames-that-miss-their-concern-def).

A General View draws an arrow labelled `«frame»` from the requirement to a concern usage that the view
shows, when the requirement frames that usage itself:

```sysml
concern braking : BrakingConcern;
requirement safeStop {
    frame braking;
}
```

The specification draws this arrow to a concern usage, not to a `concern def`. So
`frame concern braking : BrakingConcern;`, which declares its own concern, stays a line in the `frames`
compartment of the requirement.

## Requirement traceability matrices

The matrix renderings ship with SysMVP in the `SysMVPViewRenderings` library, so no library
path or import is needed. In a Grid view, expose the requirements and the related elements,
then select a rendering from `SysMVPViewRenderings`, or let **Create View** write the satisfaction
matrix of a package that holds both. Where another package satisfies the requirements, **Create
View** offers the traceability matrix with it.

| Rendering | Rows | Columns |
| --- | --- | --- |
| `asSatisfactionMatrix` | Requirements | Satisfying features |
| `asVerificationMatrix` | Requirements | Verification cases |
| `asDerivationMatrix` | Original requirements | Derived requirements |

You can define a custom rendering by specializing `asRelationshipMatrix`, one of
`satisfactionLinks`, `verificationLinks`, or `derivationLinks`, and either `sourceRows`
or `targetRows` in a library of your own. See [custom library paths](LIBRARIES.md#custom-libraries).

### Reading a satisfaction matrix

A satisfaction matrix lists every exposed requirement as a row and every other exposed element as
a column. A filled cell is a `satisfy` of that requirement by that element; empty cells show what
is not yet claimed. To add or remove one, write or delete the `satisfy` in the text.

Its sign says whether the claim holds with the values in the model. A requirement written only in
words has nothing to evaluate, so its mark has no sign. Point at a mark to read the values behind
it. The General View writes the same verdict, `holds` or `does not hold`, under `«satisfy»`; it is
an addition of this panel, not part of the SysML notation. See
[Requirement satisfaction](VALIDATION.md#requirement-satisfaction).
