# Diagram view query contract

The immutable resolved publication owns diagram-view selection and meaning. The generator ABI
exposes one catalog and one view-specific projection operation. A catalog handle is scoped to the
publication identity; it is opaque to guests and is rejected when stale or foreign. Renderers may
lay out and style a projection, but may not infer relationships, membership, geometry, direction,
or ordering from labels. Projected node `typing` is the authored FeatureTyping family on every
view that carries element nodes, not the effective-type closure: compact labels must not dump
implied library types inherited through `Parts::parts`, `Items::items`, and the rest of the
kernel chain.

Every catalog entry shares a typed public semantic reference, standard view kind, authored display
name, source URI/range, and completeness. Named elements use a document-scoped qualified name;
authoritative tooling/library IDs may be used when published; unnamed elements use an explicit
source/ownership anchor. Publication-scoped `SymbolId` handles and opaque `SymbolToken` encodings
never cross into diagram JSON. Every projection repeats its public reference and carries ordered
elements, relationships, typed view metadata, provenance, and typed incomplete reasons. Ordering
is semantic-ID order unless a view owns a stronger authored order. Diagram JSON schema version 13
is the sole renderer product for this contract.

Each projected element carries an opaque `presentationKey`, a domain-separated SHA-256 encoding
of its canonical contextual occurrence key. The generator boundary owns this encoding; semantic
handles/tokens remain private. Equal keys identify the same structural occurrence for presentation
transfer, including the exposed-root path for inherited declarations. They are not model lookup
handles or evidence of unchanged semantic facts. Renames, reparenting and structural-identity changes
may reset state. Anonymous declarations follow the authority's positional structural identity.
Keys must be nonempty and unique within a product. Editors remap disclosure by exact key equality
only within the same selected view, dropping missing/ambiguous matches. They retain the last mounted
state through cancelled or failed renders, while all draw requests retain the new publication's
identity. Viewport transforms are presentation state and may survive the same view's refresh.

Projected element `name` is the publication's canonical effective name (SysML 7.6.5), so an
unnamed redefinition displays the name it inherits from its first redefined feature. This does
not replace the syntax-owned authored identification or its naming provenance. An absent or
unresolved effective name stays absent; consumers do not reconstruct it from qualified names,
redefinition edges, source text, or product-local layout keys. `nameIsImplied` is `true` on a
declaration that writes no name of its own, so a compartment can show it as it was declared
(`:>> attribute5`, SysML Table 5).
`valuePart` is the authored value of a usage with its operator (`= 600 [m]`, `:= 0`,
`default = 5`), on one line and without notes: the `ValuePart` of a compartment element
(`usage-cp`, 8.2.3.6). It is authored text, never an evaluated value.
A compartment lists its members in the order they are declared.
For an anonymous required constraint in a General View, the optional `requiredConstraintText`
field carries the authored result expression used for `«require constraint»` notation.

For General Views, the use-case shorthand uses `case-actor`, `case-subject`, and
`include-use-case` edges. Actor and subject lines start at the parameter and end at the case.
The query reads the parameter's effective membership role and preserves the node's semantic
owner. An include arrow joins two projected occurrences using the resolved include relationship
or the inline include declaration. All endpoints are subject to the view's exposure and filters.

A custom view definition inherits the most specific standard diagram kinds reachable through its
canonical subclassification closure: `ActionFlowView` and `StateTransitionView` specialize
`InterconnectionView`, so a view typed by either is not also an interconnection view. Multiple
paths to one kind yield one catalog entry. Effective view
conditions include inherited conditions; metaclass tests include specializing kinds, and Boolean
negation preserves unresolved, ambiguous and unsupported predicate outcomes.

## View inputs and projections

| View | Authoritative semantic inputs | Projection |
| --- | --- | --- |
| General | Resolved exposed roots; owned declarations; containment; published relationships and authored FeatureTyping; relationship provenance; source locations | Exposed roots plus their owned semantic scope as typed nodes; containment edges; and, between two projected elements, an edge for each authored subclassification, subsetting, redefinition, or feature typing (SysML 8.2.3.6). An end that the view draws more than once is the occurrence around the relationship, or else the declaration, never a copy that another element inherits. Implied library subsetting is a query-only fact, not part of the product; an unresolved, ambiguous, or out-of-view end yields no edge |
| Interconnection | Exposed parts; ports; nested ownership; connector declarations and resolved connector ends; authored direction/conjugation when published; the direction a port's directed features give it (`featureDirection`), derived and kept apart from the authored one; provenance | Nested part nodes with ports on the node boundary and connector edges (SysML 8.2.3.11). Ports and connector usages are not peer boxes. Missing or unsupported connector ends/direction remain typed incomplete facts |
| Action flow | Exposed action definitions/usages and control nodes; resolved successions/flows, including the source the lowering settles for a `then` shorthand (SysML 7.17.4); the inherited `start`/`done` where a succession begins or ends at them; directed features (parameters) with their authored direction; the guard of a conditional succession as written, or `else` (`successionGuard`); effects when published | Action/control nodes, start and done nodes, parameters on the boundary of their action, and ordered flow edges. A consumer does not work out the source of a `then` from member order. Unsupported guards or effects are explicit reasons |
| State transition | Exposed state definitions; states and the states they own; final nodes; initial/succession and transition endpoints; trigger/guard/effect facts; the entry, do and exit action of a state with its role (`stateSubaction`); provenance | State/control nodes, a state's nested states inside it, its state actions, and transition edges with typed trigger, guard, effect, source, and completeness |
| Sequence | Exposed participants/lifelines, ports included; events, messages and successions; phases; what each event and each phase follows | Lifeline columns, message lines, phases, and the order on the lifelines. No order is fabricated: an open one is drawn as open |
| Browser | Resolved exposure plus canonical membership facts (owned and inherited) and source identities | Collapsible membership tree rooted at the exposed scope (SysML 9.2.20.2.2): each row's owned members and, for a usage, the members it inherits from its types, siblings in declaration order. The exposed roots' members are projected; deeper branches are projected when the client names them by row key (`sysmvp/diagram` `expanded`). Each row records its membership (`owned`/`inherited`) and whether its members are `loaded`, `unloaded` or `none`; inherited rows are drawn with the `^` prefix (8.2.3.6). Lowering structure (flow ends and their descendants, value expressions) is not a member to browse. Authored anonymous features remain members; an absent name does not identify lowering structure |
| Grid | Explicit exposed elements; authored relationships between two exposed elements (allocation, dependency, binding, and the General View's specialization family), including relationship usages owned outside the exposed scope | SysML 9.2.20.2.5: a relationship matrix. Rows are the exposed elements at the source ends of those relationships, columns those at the target ends, both in declaration order, and each relationship is a cell naming its edge; an exposed element with no such relationship is neither. The members of exposed elements are not rows. Without any such relationship the grid is an element table with one row per exposed element. With two exposures and no rendering, the exposures are the two axes: the matrix lists every element of each, related or not (`complete`). Labels never create a cell or column |
| Geometry | Authored or evaluated geometry facts and their source/provenance | Provisional 2D primitives only for authoritative coordinates. Otherwise the exposed elements remain present with typed geometry incompleteness |

## Explicit degraded states

The VS Code viewer requests `sysmvp/diagramPresentation`. The backend reads the owning
session's lifecycle and captures one immutable publication and one generator adapter. It selects
the requested canonical view reference and produces its catalog and diagram together. Rendering
does not open source documents. Opening a source belongs exclusively to navigation.

The response distinguishes `updating`, `failed`, `cancelled`, `unavailable`, `superseded`,
`empty`, `unchanged`, and `ready`. Settled replies carry the session version as a decimal string
so JavaScript cannot truncate it. Completed work is delivered only while its captured owner and
publication token remain current. A retained product can be reused only when its model digest,
canonical view selection, and expanded browser rows match the current request. Fallback selection
clears expansion keys from the previous view, and replies report the applied keys.

The client subscribes to `sysmvp/analysisStatusChanged` before its initial request. That notification
is a wake to read current owner state, including same-digest completions and failures; its payload
is not a second freshness authority. Readiness is settled before this wake is sent, independently
of diagnostic fanout. The client coalesces wakes received during a request, rejects superseded
selection responses, and keeps its existing frame visible while updating. Source navigation from
a retained frame waits until a current response is accepted. It uses no publication
polling timer, guessed retry delay, or error-message matching. A selected view that cannot be
projected answers `view-failed` with the catalog, the selection and the reason, so the editor names
that view and drops the previous drawing. Webview loading and server restart
recovery remain separate fault/lifecycle concerns. The older catalog and diagram RPCs remain
available for existing clients.

`cargo run -p lsp_server --example diagram_presentation_bindings` generates the editor's shared
request/result declarations from the Rust DTOs; mini-CI checks these bindings for drift.

Unresolved and ambiguous exposure, unsupported syntax or features, parser recovery, non-converged
publication, absent authoritative geometry, and incomplete relationship endpoints are distinct
typed reasons. An empty resolved exposure is a valid complete empty projection when the view kind
permits it. Elements outside the transitive semantic scope of resolved exposures are never added.
An empty drawing explains that no elements are selected and directs the reader to the view's
exposes and filters. It does not turn an empty selection into an incomplete result or render
elements excluded by the view's filters.

Unsupported-syntax reasons retain canonical unsupported-construct diagnostics for contributing
documents, independently of diagnostic reporting scope, with stable codes, messages, and exact source ranges. These may refer to
another declaration in a document the view draws from. The viewer links to those constructs;
it does not substitute the view definition for the cause or infer support from the drawing.

Projection completeness includes the publication's parser-recovery, unsupported-syntax, and
non-convergence obstacles: an incomplete publication cannot establish that its selected content
is exhaustive. Query-specific reasons remain scoped to the selected exposure. A resolved exposure of a
typed usage traverses the publication's canonical effective-feature query, preserving authored
versus implied containment provenance.
The semantic evaluation layer applies all effective view conditions before projection. Conditions
from separate filter memberships are conjunctive, while Boolean composition within a condition
retains its authored meaning. Candidate classification uses canonical semantic kinds and resolved
metadata relationships, never display names. An unresolved, ambiguous, or unsupported predicate
excludes that candidate and publishes the corresponding typed filter-incompleteness reason; no
consumer guesses or independently reevaluates a filter.

The semantic projection selects the view's owned `render` membership when present and
otherwise resolves the inherited membership. The rendering target is classified by
feature specialization to the standard-library declarations `Views::asElementTable`,
`Views::asInterconnectionDiagram`, `Views::asTreeDiagram`, and `Views::asTextualNotation`.
The original target remains available even when it specializes one of those declarations.
The selected rendering leaves the view's exposed and filtered content intact.

The optional top-level `rendering` fact selects the presentation. Its absence uses the view kind's
default notation. A resolved fact records the rendering target as an interned semantic reference,
the recognized kind, and whether the pairing is supported. A custom rendering with no recognized
specialization has a null kind. Element tables and textual rendering work on every view kind.
Pairings outside the supported combinations and ambiguous or unresolved selections produce a typed completeness
reason and a drawing diagnostic in the viewer or SVG export. The JSON product remains available.

Schema 15 adds `elementTable` for `asElementTable` and its specializations. Each exposed element
that passes the view's filters gets one row. The original projection retains the view kind and
its content. SysMVP supplies Identifier (short name) and Name as leading columns, and
Documentation when the table contains requirements or a `doc` that no declared column shows in the
same row. A rendering's views that specialize the
standard `columnView` contribute the remaining columns in semantic membership order. SysMVP applies
a column view that exposes features to what each of them is in the row's element: the feature, one
that redefines it, or, for a feature of a metadata definition, the entries that redefine it in the
element's annotations. The cell gives the value alone, or `name = value` when the column exposes
features of different names. A column view without an exposure applies its filter to the row's members
and gives `name = value` for each. A cell without a value is null. Each row retains the exposed element's semantic reference and
source location.

General and Grid views consume the semantic requirement traceability facts. Satisfaction
edges point from the satisfying feature to the requirement. Without `by`, that is the definition or
usage the satisfy is written in, and an element that only inherits the satisfy has no edge for it.
Negative claims have kind `not-satisfy`, and their node ends its `declarationPrefix` with `not`. Verification edges point from the enclosing verification case to the
verified requirement. Derivation edges point from the original requirement to each derived
requirement, and the connection carries its prefix keywords (`#derivation`) whether or not the
view exposes it. The view's filters apply to the relationship and its endpoints. Grid views use
the same edges for cells between exposed rows and columns. A feature chain must match a
projected occurrence path, so a connection through one usage does not attach to another
usage of the same type.

The opt-in `SysMVPViewRenderings` library defines relationship matrix renderings for Grid
views. The projection recognizes specializations of the library's `asRelationshipMatrix`
usage and requires one relationship choice and one row orientation. The matrix metadata
selects cells of that relationship family. Target rows transpose the matrix while retaining
the original direction and identity of each edge. Grid views with default rendering still
use their existing layout.

General views support `asTreeDiagram`. Their ownership edges feed a top-down decomposition
layout while the complete semantic graph remains in the projection. When the view's rendering
declares `showCompartments`, the view specification also carries `tree`: the exposed elements that
trace to each other and, for each pair, which is above. The renderer arranges them by it and does
not work out directions itself. For `asTextualNotation`,
the projection selects the authored source ranges of exposed roots and excludes owned
declarations rejected by the view's filters. The product formats those excerpts from the
same immutable source revision resolved by the model. The `textualNotation` field carries
the result for rendering and export.

Interconnection notation works on interconnection views and on general views whose exposed
roots are parts or part definitions. In the latter case the product retains the general
projection and supplies `interconnectionMetadata` over the same occurrences. The drawing
uses the typed interconnection metadata, connector edges and port families. A nonstructural
exposed root produces the typed unsupported-rendering reason.

The JSON product contains `schemaVersion`, dependency-complete `modelDigest`, `selectedView`,
`documents`, `sources`, `references`, `completeness`, and `projection`. Documents, source ranges,
and public semantic references are interned once. All integer references are zero-based foreign
keys local to that one product: they are not semantic identities, selection handles, or values that
may be persisted independently. Nodes/elements, edges/relationships, rows, columns, cells, and
diagnostics are canonically ordered before indexes are assigned. `selectedView` contains reference
and source indexes, kind, and name; every projected fact retains a typed public reference and
provenance through the normalized tables.

The product's `relationships` are the projection's **authored** relationships. A projection also
publishes the relationships the library implies for each element (`Parts::parts` subsetting, type
featuring, inherited redefinitions); those stay available through the semantic query and
inspection, but the product leaves them out. No drawing reads them, and with the references,
sources and library documents they pulled in they were most of every product's bytes (schema 6;
see the CHANGELOG). The language server sends the product as compact JSON; `sysmvp diagram
--format json` and checked-in products are pretty-printed. Both are the same JSON value.

Graph endpoints and view-specific metadata use node or relationship indexes rather than repeating
qualified names. The renderer expands those local joins once into layout keys such as `n:17`; this
is presentation adaptation, not semantic reconstruction. A future incremental product must use a
base `modelDigest` and public semantic references, never indexes from an earlier product.

Interconnection containment distinguishes noncomposite memberships just as General View does.
The renderer keeps item occurrences that own shown parts as item containers, including items
reached through boundary ports. A nested port uses its supplied identity and owner chain to attach
to the nearest drawn structural node with a qualified boundary label. This display attachment
does not change semantic ownership or connector endpoints. Closing a structural node hides its
complete item/part subtree; a descendant never becomes a loose root because its owner is an item.

## Generated consumer contract

The schema-17 wire shape is declared in `crates/diagram_product/src/wire.rs`. Unsupported-syntax
reasons carry `diagnostics`, each with a `code`, `message`, and interned `source` index.
Its `projection` is a discriminated union keyed by the view kind, so each view carries only its own metadata and scene
shape. The Rust publisher validates every product against this contract before returning it.

`cargo run -p diagram_product --bin diagram_bindings` generates the checked-in TypeScript types in
`vscode/src/generated/diagram-product`. Both the VS Code product parser and the diagram renderer
import these generated declarations. `scripts/minici.sh lint` runs the generator in check mode and
fails when the Rust contract and checked-in TypeScript files differ.

Schema 6 kept the schema-5 field names and shapes and changed what `relationships` contains (see
above). Schema 7 adds the browser `metadata.rows` (row key, membership, member state) and changes
the grid metadata: a `layout` (`relationship-matrix` or `element-table`), node-index `columns`, and
cells naming their row and column nodes and the `edge` they show. Schema 8 adds sequence cycle
witnesses and omitted-content reasons, distinguishes messages blocked downstream of a cycle, and
makes an anonymous message's label null. Schema 9 adds the interconnection `metadata.portFamilies`:
connectors grouped by the family of related port definitions their ends share. A connector's port
type is the most specific port definition every end's typing specializes, reflexively and with
conjugation ignored, excluding standard-library definitions; port types related by specialization
within the view form one family, listed in family-name order with its most general (`general`) and
all (`types`) port types and its connector nodes. A connector in no family has no common port type.
The renderer colours connectors by family and draws a legend; it does not derive port types itself.
Schema 10 adds a node's authored `multiplicity` as it is written in a label (`[6]`, `[0..*]`), or
`null` when none was authored or a bound is an expression; a multiplicity, its bounds and any KerML
expression that is not a SysML usage are never nodes of a view. The grid metadata's `complete` says
that a matrix's axes list every element their exposures give, so an empty row or column is an
untraced element. Schema 16 replaces the sequence scene's ordinals and cycle witnesses with the
events, rows, phases and contradictions described below. Schema 17 gives each event and each phase
of that scene what it `follows`, in place of the rows' `unorderedWith` and of `stretches`, which
compared rows and not events. The generated schema constant is derived from the Rust owner and
imported by TypeScript consumers. A product of an earlier schema is not accepted. The renderer's
legacy pre-schema-5 adapters remain boundary-only compatibility code. A future incompatible wire
change must increment `schemaVersion`, regenerate the bindings, update the checked-in product
corpus, and migrate consumers in the same change.

Element table rows are read-only projections. Which rows and cells can be edited is answered by
the model edit planner, never by the product; see
[`MODEL_EDITING_CONTRACT.md`](MODEL_EDITING_CONTRACT.md).

## Sequence ordering and incomplete content

The normative boundary is OMG SysML 2.0 Language §§7.16.2 (messages), 8.2.3.9 (message notation),
and 9.2.20.2.7 (SequenceView):
[Language specification](https://www.omg.org/spec/SysML/2.0/Language/PDF).
Messages relate source and target events; graphical lifeline ordering represents event time
precedence. A nested occurrence alone is not a nested sequence view. The fixtures named
`sequence_*` in the generation corpus exercise these boundaries and the current support limits.

The scene of a sequence view is drawn without further analysis of the model. All its indexes are
into its own lists, except `node`, which is an index into the projection's nodes:

- `lifelines`: the parts and ports, the subject and the actors of the exposed occurrence, in
  declaration order. `head` says which one it is. A port that has an event of its own gets a
  lifeline, right after the one of its part (`owner`).
- `events`: what stands on a lifeline. An event has no `node` when a message names the part or port
  itself. `follows` lists the events that it comes right after: the order with nothing that follows
  from the rest, and without what the phases already say.
- `messages` and `successions`: the authored statements. An end that is not `resolved` has no event.
- `phases`: the `timeslice` usages of the exposed occurrence that hold messages, outermost first.
  `follows` lists the phases of the same owner that it comes right after: everything in those comes
  before everything in this one.
- `rows`: the events from top to bottom. A row holds both ends of a message, the ends of messages
  that cross in transit, or one event. Rows the model does not order stand in declaration order,
  which asserts nothing.
- `contradictions`: statements that cannot all hold.

One event comes before another exactly when `follows`, of events and of phases, leads from the
second back to the first. Everything else is free. Precedence comes from the authored successions,
from each message (its source event happens before its target event) and from successions between
phases. A participant used directly as a message endpoint is a lifeline, not a shared event. Shared
lifelines, fan-in, fan-out, reply messages, and self messages do not alone establish precedence or a
cycle, and two messages that cross in transit are not a cycle: each then takes two rows. A
succession between messages relates the end of the first to the start of the second. The two may be
one event, which takes time as any occurrence. An order through an occurrence that the scene does not
list is kept, unless that occurrence is optional. A succession with an optional end and no required
one sets none. One that names the `start` or the `done` of an action sets the order of that moment.

When the statements form a cycle, the messages are read first and then the successions in
declaration order, and each one that would close a cycle is left out of the order and listed in
`contradictions` with its events. `sequence-ordering-cycle` names all the `elements` of the cycle,
with the phases and the occurrences that the scene does not list: each happens before the next, and
the last before the first. Everything is still drawn, and unrelated messages
keep their order.

Only messages directly owned by the exposed sequence occurrence or by one of its phases are
currently drawn. Messages inside nested or structured behavior within that exposure produce `sequence-content-omitted`
with the omitted node indexes. A narrow exposure does not report unrelated outer content.
Renderers retain usable content and display typed limitations, including for empty incomplete
results. The editor explains each reason, links its supplied source identities, and can copy the
structured details. It does not reconstruct causality or flatten omitted behavior.

## Root-view framing

The native renderer owns framing for General, Interconnection, Action Flow, State Transition,
and Sequence. Each top-level drawing has exactly one rectangular view frame with the header
`«view» <selected view name>`, following OMG SysML v2 formal/2026-03-02 §§8.2.3.1 and 8.2.3.26
(`root-view = framed-view`). Frameless graphical compartments inside element symbols do not
create additional root frames. Action (§8.2.3.17), state (§8.2.3.18), package and part boundaries
remain semantic containers, even when their names equal the view name. An exposed machine's
name is not the selected view's identity.

Frame layout happens after content placement. Node and route extents plus the actual drawing's
translated text, container rectangles, boundary ports and labels contribute to conservative
frame bounds. The header has reserved space and is never truncated; viewer fit and SVG/PNG
exports use the resulting bounds. Disclosure changes content visibility, not the view identity
or the existence of the root frame. The presentation uses existing schema-5 product fields;
there is no semantic selection, wire-schema or request-shape change. Browser, Grid and Geometry
are outside this standard graphical framing policy.

## Editor view catalog presentation

The editor's `sysmvp/diagramViews` response adapts canonical element inspection into two
additional fields: `namespace` is the owning element's qualified name (null for no owner),
and `source.range` is the declaration span in zero-based LSP coordinates (`startLine`,
`startCharacter`, `endLine`, `endCharacter`). The adapter uses existing owner and source facts;
it does not reconstruct ownership from qualified-name strings. The generator ABI and diagram
product schema are unchanged. Clients talking to older servers without these additive fields
show an explicit unavailable-namespace group and disable definition navigation.

The Views picker groups by namespace and sorts names alphabetically, retaining catalog handles
as selection identities. Viewport transforms are presentation state; node disclosure indexes
are retained only at the same model digest. Onscreen canvas transparency is scoped to the panel;
exports independently choose a white (default) or transparent canvas and retain semantic fills.

## Saved manual layout

A reader may move nodes of a general, interconnection, action-flow or state-transition view. All
four are laid out into one typed scene (`diagram_draw::types::LaidOutScene`: nodes with their drawn `parent`, ports once each with
their node and anchor, edges with their route), which drawing and manual layout read. Layout still
places every node; a moved node then
takes its saved position, relative to the top-left corner of the node it is drawn inside (the
canvas for a top-level node), and carries the nodes drawn inside it along. A moved node is kept at
or past where layout started its container's content, so containers grow only right and down to
hold what moved into them, and the corner a saved position is relative to stays put. Only lines
that touch a moved node are routed again (`diagram_draw::manual_layout`); a re-routed line keeps
its label boxes, centred on its middle run. A connector between ports is routed from port to port: it leaves
each port straight out of its side, or into its part when the other end lies inside that part, and
ends on the side of the port's square. An action flow's parameter flows and successions are routed
again by the layout step that routes them between parameter boxes. A drawn node is the product node
its id indexes, or for a state vertex the product node it records; a pseudostate draws none and
keeps its automatic place. Frames carry the drawn node id, so the client finds a dragged node's
presentation key from its frame. Nodes no one moved keep their automatic place, so an element
added to the model is placed as before. Other view kinds draw as laid out.

`sysmvp/draw` takes `positions`, by presentation key, and returns each drawn node's frame (box
and drawn parent) by presentation key, from which the client measures a dropped node's new
place. Presentation keys hash machine-specific document identities, so a saved layout is keyed
differently: `sysmvp/viewLayout` answers, for the view on screen, the file its layout is saved in,
the view's key, and each node's **layout key**: the qualified name of the node's view root and the
name of each element along its occurrence path, `/`-separated (`Plant::drive/engine/output`). A
node with an unnamed element on its path, or whose key another node of the view shares, has no
layout key and cannot be saved.

Layouts are saved under the project root (the folder of the nearest `.project.json`, else the
editor's workspace folder), in `.sysmvp/layout/` mirroring the declaring document's path:
`structure/Vehicle.sysml` saves to `.sysmvp/layout/structure/Vehicle.sysml.json`. A document
outside every root keeps moved positions for the session only, per project and view. Without a
manifest, the editor asks before saving there: "Save Here" is remembered for the workspace, and
"Not Now" keeps positions for the session until the window closes. The file, written with sorted keys and whole-pixel
coordinates so that it diffs cleanly:

```json
{
  "version": 1,
  "views": {
    "Vehicle::structure": {
      "nodes": {
        "Vehicle::Car": { "x": 40, "y": 120 }
      }
    }
  }
}
```

A view's key is its qualified name, or `default:` and the view kind for a default view. Only
moved nodes are recorded. Entries that name no node of the view are ignored. A file of an
unknown version is treated as absent.

