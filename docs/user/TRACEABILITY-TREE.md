# Traceability Tree

The **Traceability Tree** answers two questions about the element at the cursor: why it exists, and
what realizes it. It lives in the **SysMVP** container of the secondary side bar, below the
[Views](DIAGRAM-VIEW.md).

It needs no `view` in the model. Place the cursor on a part and read the action it performs, the
requirements that action satisfies, with their text, and the chain up to the need and its concern.

![The cursor on requirement SYS-02 of a kettle and the Traceability Tree beside it, with its need and concern under Why and its action, part and test under How](../../vscode/media/marketplace/traceability-map-light.png)

## Reading the tree

- **Why** goes up: where the element comes from.
- **How** goes down: what realizes, satisfies or verifies it.
- **Related** lists links the model gives no reason for, such as a `dependency`.

Each side keeps its direction at every level. A row says the relationship, the element and, when it
has one, its `doc` text. The relationship has the colour it has in the traceability matrix of a
[Grid View](DIAGRAM-VIEW.md#view-kinds).

Below the name of the element, the tree says what the element specializes: `specializes` for a
definition, `subsets`, `redefines` or `references` for a usage. It is not under **Why**, because
specializing says what kind of thing the element is, not why it exists. What the element inherits is
declared there.

| Note | Meaning |
| --- | --- |
| `via BrakeController` | The definition, or the more general element, states the relationship. The element inherits it. |
| `only for car.engine` | The author names an inherited element in one context, as the `engine` of `car`. The relationship holds there, not everywhere the element is used. |
| `chain stops here` | Nothing in the model says why this element exists, and it is neither a concern nor a use case. A definition with usages never gets this note: open a usage under **How** to see why it is there. |
| `nothing satisfies it`, `nothing verifies it` | A requirement with no `satisfy` or no `verify`, neither its own nor in the requirements below it. A member of a requirement that is satisfied or verified never gets this note: it is satisfied or verified with the outer one (7.21.1). |
| `loop: already on this path` | The chain comes back to an element it went through. |
| `already open above` | The same element is open in another row. |
| `not found in the model` | The relationship names an element that does not exist, or a name with more than one meaning. |

## Moving around

| Action | Result |
| --- | --- |
| Move the cursor in the editor | The tree shows the element there. On blank space, it keeps the last one. |
| Click a row | Its declaration opens. The tree stays. |
| Click the type, as `Pump` in `pump : Pump` | The definition opens. A usage with no `doc` of its own shows the text of its definition. |
| Click the relationship, as **satisfies** | The statement that declares it opens. |
| Click what the element specializes | Its declaration opens. Double-click it, or press `Shift+Enter`, to trace from it. |
| Double-click a row, or click its target icon | The tree traces from that element. |
| **Back**, **Forward** | The elements traced before, with the rows you had open. `Alt+Left`, `Alt+Right`. |
| **Filter** | Keeps the rows that match a name, a type, an ID or a text, and the ones that lead to them. |
| **Expand all** | Opens the whole trace, each element once, up to 500 rows a side. |
| **Collapse all** | Closes the rows. Again, closes Why, How and Related. |
| Click **Why**, **How** or **Related** | Closes the group, for the next elements too, until you open it again. |
| **Pin** | The tree stops following the cursor. |

Opening a row shows its own neighbours, all closed. With more than five neighbours of one kind, the
tree shows four and offers the rest. In the list, the arrow keys move, `Enter` opens the
declaration, `F12` opens the definition that types it and `Shift+Enter` traces from the row.

The cursor on a word such as `satisfy` or `#derivation` traces the relationship itself: **Why** is
its one end, **How** is the other.

## Drawing the trace

**Create a view of this trace**, in the toolbar of the tree, draws the trace as a
[General View](DIAGRAM-VIEW.md#a-view-of-an-elements-traceability), for a document or a slide. You
choose how much of Why, How and Related it shows.

## Which side each relationship is on

SysML v2 gives each relationship a direction. It does not say "why" or "how". The last column says
where the side is SysMVP's reading of the specification (SysML 2.0).

| Relationship | Why | How | Source |
| --- | --- | --- | --- |
| `satisfy R by D` | `R` | `D` | 7.21.4 |
| `#derivation connection` | the original requirement | the derived ones | 9.6.2 |
| `frame` | the concern | the requirement | 7.21.1 |
| `verify` | the requirement | the verification case | 7.24.2; the side is SysMVP's reading |
| `allocate A to B` | `A` | `B` | 7.15.1 |
| `#refinement dependency from A to B` | `B` | `A`, the more precise one | 9.3.2 |
| `perform` and `exhibit` in a part | the action or state | the part | 7.17.6, 7.18.4; the side is SysMVP's reading |
| `perform` in an action, `entry`, `do` and `exit` in a state | the action or state that contains it | what it performs | 7.17.6; the side is SysMVP's reading |
| `include` | the use case that includes | the included one | 7.25; the side is SysMVP's reading |
| A `viewpoint` in a view | the viewpoint | the view | 7.26.3 |
| An action in an action, a case in a case, a requirement in a requirement | the outer one | the inner one | 7.17.2, 7.21.2; the side is SysMVP's reading |
| A usage of a definition | | the usages of the definition | 7.6 |
| A definition that specializes another, a usage that subsets or redefines another | | the more specific one, with its own usages below it | 7.6.3 |

The objective of a case stands for the case: a concern it frames is framed by the case. The branches
of an `if` and the body of a loop stand for the action around them.

A keyword of your project follows what it specializes: a `metadata def` that specializes
`DerivationMetadata` marks a derivation, and `@Refinement` in the body of a dependency says the
same as `#refinement`. A `dependency` without such a keyword, and a `connection`
marked with a keyword of your own, as `#conflict connection`, are in **Related** with their keyword.

## Large models

The tree asks the server only for the rows on screen: the element's neighbours, then one level for
each row you open. It asks nothing while it is collapsed or hidden.
