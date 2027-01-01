use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};

mod ends;
mod sequence;
mod sequence_order;
mod table_columns;
mod tables;

pub use sequence::{
    DiagramSequenceClosing, DiagramSequenceContradiction, DiagramSequenceEndpoint,
    DiagramSequenceEvent, DiagramSequenceHead, DiagramSequenceLifeline, DiagramSequenceMessage,
    DiagramSequencePhase, DiagramSequenceRow, DiagramSequenceScene, DiagramSequenceSuccession,
};

use ends::{DrawnEnds, EndReading, ExposureContexts, ViewEnds};
use sysml_contract::{CASE_ACTOR_EDGE, CASE_SUBJECT_EDGE, FRAME_EDGE, INCLUDE_USE_CASE_EDGE};
pub use table_columns::{
    ChosenTableColumn, DeclaredTableColumn, TableColumnKind, TableColumnOption, TableColumns,
};

use crate::{
    ElementDetails, ElementKind, ElementRelationship, ElementSearch, ElementSource,
    EvaluatedScalar, EvaluationState, FeatureDirection, PublishedResolution, QueryAnswer,
    QueryOutcome, RelationshipOutcome, RelationshipProvenance, RelationshipTarget,
    RequirementConstraintKind, SourceLocation, StateSubactionKind, SymbolEntry, SymbolId,
    ViewExposureObstacle, ViewSelectionObstacle, ViewSelectionOutcome,
};

pub use sysml_contract::{
    DiagramCompartmentKind, DiagramCompartmentProvenance, DiagramRelationshipKind,
    DiagramStateVertexKind, DiagramViewKind,
};

/// The standard library declaration name each view kind is defined by.
///
/// Deliberately not a method on [`DiagramViewKind`]: matching a projected catalog entry against a
/// library declaration is how *this* authority finds a view definition, not part of the vocabulary
/// a consumer is handed.
const fn definition_name(kind: DiagramViewKind) -> &'static str {
    match kind {
        DiagramViewKind::General => "GeneralView",
        DiagramViewKind::Interconnection => "InterconnectionView",
        DiagramViewKind::ActionFlow => "ActionFlowView",
        DiagramViewKind::StateTransition => "StateTransitionView",
        DiagramViewKind::Sequence => "SequenceView",
        DiagramViewKind::Browser => "BrowserView",
        DiagramViewKind::Grid => "GridView",
        DiagramViewKind::Geometry => "GeometryView",
    }
}

/// One authored standard view usage, as the catalog publishes it.
///
/// The display name is not carried. It is the view usage's authored name -- or, where the usage
/// is anonymous, its `::`-joined display path -- both of which the publication already stores.
/// A catalog of every authored view would allocate one copy per entry for text only a picker
/// renders; a consumer reads it with [`PublishedResolution::diagram_view_name`] instead, which
/// borrows and applies the same fallback.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiagramViewCatalogEntry {
    pub kind: DiagramViewKind,
    pub semantic_id: SymbolId,
    pub reference: DiagramSemanticReference,
    pub source: SourceLocation,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DiagramSemanticReference {
    Qualified {
        document: Box<str>,
        qualified_name: Box<str>,
    },
    SourceAnchor {
        document: Box<str>,
        owner_qualified_name: Option<Box<str>>,
        kind: ElementKind,
        range: crate::TextRange,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum DiagramIncompleteReason {
    ParseRecovery,
    UnsupportedSyntax {
        diagnostics: Box<[crate::UnsupportedConstructId]>,
    },
    NonConverged,
    ExposureUnresolved {
        exposure: SymbolId,
    },
    ExposureAmbiguous {
        exposure: SymbolId,
    },
    ExposureUnsupported {
        exposure: SymbolId,
    },
    RelationshipUnresolved {
        relationship: DiagramRelationshipKind,
    },
    RelationshipAmbiguous {
        relationship: DiagramRelationshipKind,
    },
    RelationshipUnsupported {
        relationship: DiagramRelationshipKind,
    },
    ViewFilterUnresolved,
    ViewFilterAmbiguous,
    ViewFilterUnsupported,
    ViewRenderingUnresolved,
    ViewRenderingAmbiguous,
    ViewRenderingUnsupported,
    GeometryFactsUnavailable,
    SequenceMessageEndpointOutsideLifeline,
    SequenceOrderingCycle {
        /// The elements of a closed path: each happens before the next, and the last before the
        /// first.
        elements: Box<[DiagramOccurrenceIdentity]>,
    },
    SequenceContentOmitted {
        elements: Box<[DiagramOccurrenceIdentity]>,
    },
}

/// The verdict of a satisfy usage, as a diagram shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiagramSatisfaction {
    pub verdict: crate::SatisfactionVerdict,
    /// Whether the claim holds under the usage's polarity; `None` when undecided.
    pub claim_holds: Option<bool>,
    /// [`crate::RequirementSatisfaction::reasons`].
    pub reasons: Box<[String]>,
}

/// What the `objective` compartment of a use case says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiagramObjective {
    pub identity: SymbolId,
    /// The texts of its own `doc` comments that say something, in authored order. Without one, the
    /// compartment shows its name.
    pub documentation: Box<[crate::TextId]>,
    /// Whether the use case declares no objective and this is the one of an element it
    /// specializes, such as its definition.
    pub is_inherited: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiagramElement {
    /// Identity of this element occurrence in the projected containment context.
    ///
    /// This is deliberately distinct from `semantic_id`: one inherited feature declaration may
    /// occur below several typed usages in the same diagram. Consumers use this identity for
    /// layout, expansion and containment, and use `semantic_id` for navigation and model queries.
    pub occurrence_id: DiagramOccurrenceIdentity,
    pub semantic_id: SymbolId,
    pub reference: DiagramSemanticReference,
    pub kind: ElementKind,
    /// KerML effectiveName for display, including an unnamed redefinition's inherited name and
    /// the name an unnamed `include` takes from the use case it includes.
    /// Authored identification and naming provenance remain owned by the publication.
    pub name: Option<Box<str>>,
    /// Whether `name` is only effective: the declaration writes no name of its own and takes it
    /// from the feature it redefines (`attribute :>> surface;`). A usage declaration is then
    /// shown without a name (`:>> attribute5`, SysML Table 5).
    pub name_is_implied: bool,
    /// The authored result expression of an anonymous required constraint in a General View.
    pub required_constraint_text: Option<Box<str>>,
    /// A use case's objective, as its `objective` compartment shows it in a General View
    /// (SysML Table 23).
    pub objective: Option<DiagramObjective>,
    /// The effective short name (`<'SYS-01'>`), drawn before the name in a name compartment
    /// (`definition-name-with-alias`, `usage-name-with-alias`). A requirement's ID (SysML 7.21.2).
    pub short_name: Option<Box<str>>,
    /// The texts of the element's own `doc` comments, in authored order, drawn in its `doc`
    /// compartment (`documentation-compartment`, 8.2.3.4): on a requirement or a concern, whose
    /// informal text it is (SysML 7.21.2), and on a state in a State Transition View. Empty on
    /// every other element.
    pub documentation: Box<[Box<str>]>,
    /// On a constraint owned through a `RequirementConstraintMembership`: whether it is an
    /// `assume` or a `require` constraint, which picks its compartment (8.2.3.21).
    pub requirement_constraint_kind: Option<RequirementConstraintKind>,
    /// On a satisfy usage: whether its requirement is true for its satisfying element, from the
    /// model's own values.
    pub satisfaction: Option<DiagramSatisfaction>,
    /// The authored result expression of an anonymous assumed constraint in a General View.
    pub assumed_constraint_text: Option<Box<str>>,
    /// On a prefix metadata annotation (`#sysReq requirement r;`): the keyword it adds to its
    /// owner's name compartment (`OccurrenceUsagePrefix`, 8.2.3.21): the annotating metadata
    /// definition's short name, else its name.
    pub prefix_keyword: Option<Box<str>>,
    /// The language-defined prefix keywords the declaration was written with, in the order the
    /// grammar fixes (`variant`, `derived`, `abstract` or `variation`, `constant`, `ref`,
    /// `individual`): the `variant` of its membership (Table 4 `«variant part»`), then the
    /// `BasicUsagePrefix` / `BasicDefinitionPrefix` the name compartment repeats inside its
    /// `«...»` (8.2.3.6, e.g. `'«' OccurrenceUsagePrefix 'part' '»'`). A `not satisfy` ends them
    /// with `not` (8.2.2.21.2), and an `include use case` with `include` (`«include use case»`,
    /// 8.2.3.25). A direction is published apart, as `direction`.
    pub declaration_prefix: Box<[&'static str]>,
    /// Authored FeatureTyping for compact labels; not the effective-type closure.
    pub typing: DiagramElementTyping,
    pub owner: Option<DiagramOccurrenceIdentity>,
    pub source: SourceLocation,
    pub compartments: Box<[DiagramCompartment]>,
    /// The authored multiplicity of this element's declaration (`joints : Motor[6]`), which its
    /// label shows. `Absent` when no `[...]` was written.
    pub multiplicity: crate::MultiplicityFacts,
    /// The authored `ValuePart` of a usage (`= 600 [m]`, `default = 5`), operator included, which
    /// its compartment line shows after the declaration (`usage-cp`, SysML 8.2.3.6). It is the
    /// authored text, not an evaluated value. `None` when none was written.
    pub value_part: Option<Box<str>>,
    /// The authored direction (`in` / `out` / `inout`) of a port or of a directed feature such
    /// as a parameter of an action, and in an Action Flow View the `out` of a `return` parameter.
    /// `None` for an element with no authored direction; a
    /// renderer must not derive a side from this element's name or its owner's when it is
    /// `None`.
    pub direction: Option<FeatureDirection>,
    /// Whether a port's authored typing conjugates the definition it names (`port p : ~PD;`).
    /// `false` for a port with no conjugated typing and for every non-port element.
    pub conjugated: bool,
    /// Whether this is the entry, do or exit action of the state that owns it. The three are
    /// action usages that only their membership tells apart, so it is carried here; `None` for
    /// every other element.
    pub state_subaction: Option<StateSubactionKind>,
    /// Whether a state definition or usage is declared `parallel` (SysML 8.2.2.18): its name
    /// compartment ends in `«parallel»` (`state-def-name-compartment`,
    /// `state-name-compartment`, 8.2.3.18). `false` for every other element.
    pub is_parallel: bool,
    /// On an accept, send or assignment action: what is written after its keyword, on one line:
    /// `scene : Scene via viewPort`, `after 60 [s]`, `new Ready() to controller`, `count := 0`.
    /// The node repeats it (`accept-action-expression = AcceptParameterPart`, 8.2.3.17), and so
    /// does the line of a state's entry, do or exit action (`state-subaction-declaration`,
    /// 8.2.3.18). `None` for every other element.
    pub action_node_text: Option<Box<str>>,
    /// On a conditional succession: when it is taken. `None` for every other element.
    pub succession_guard: Option<DiagramSuccessionGuard>,
    /// Effective direction in this occurrence. On a port this aggregates its directed
    /// features and applies its conjugated typing. On a directed member it starts with the
    /// authored direction. Both apply enclosing port conjugations along the occurrence path,
    /// without changing `direction`. `None` when no direction is available.
    pub feature_direction: Option<FeatureDirection>,
    /// In a browser view: how this row is a member of its parent and whether its own members
    /// are in the projection. `None` in every other view kind.
    pub browser_row: Option<DiagramBrowserRow>,
}

/// How a browser row belongs to the row above it (SysML 9.2.20.2.2 presents membership, which
/// for a type includes the members it inherits).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DiagramMembership {
    Owned,
    Inherited,
}

/// The attribute that asks for the tree of a trace: `render Views::asTreeDiagram { attribute
/// showCompartments = false; }`. Its value says whether the boxes have compartments beside their
/// text. The specification leaves what a rendering is drawn with to the tool (SysML 9.2.19); this
/// is a name of SysMVP, which any other tool reads as an attribute.
pub const SHOW_COMPARTMENTS: &str = "showCompartments";

/// What the `render` of a view says of its tree diagram.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TreeRendering {
    /// `false` where [`SHOW_COMPARTMENTS`] is: a box has its name and its text only.
    pub compartments: bool,
}

/// Whether a browser row's own members are in the projection. A browser loads its exposed roots
/// and their members; further branches load when the client asks for them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DiagramBrowserMembers {
    None,
    Loaded,
    Unloaded,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DiagramBrowserRow {
    pub membership: DiagramMembership,
    pub members: DiagramBrowserMembers,
}

/// When a conditional succession is taken (SysML 7.17.5).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DiagramSuccessionGuard {
    /// The guard expression as it is written, with its white space collapsed.
    Condition(Box<str>),
    /// `else`: taken when the guards of the conditional successions before it are all false.
    Else,
}

/// A stable, contextual identity for one occurrence in a diagram projection.
///
/// The path starts at an exposed semantic root and ends at the declaration presented at this
/// occurrence. Keeping the canonical semantic identities in the path makes the identity
/// deterministic without deriving semantics from names or rendered labels.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DiagramOccurrenceIdentity {
    pub semantic_path: Box<[SymbolId]>,
    /// The length-prefixed concatenation of the path's boundary tokens.
    ///
    /// Diagram scene ids are published to generators and reports, so the key is the token text,
    /// not the handles. It is settled once when the occurrence is created -- where the
    /// publication is in hand -- rather than re-derived at each of the places that format a scene
    /// id. Ordered after `semantic_path` so the derived `Ord` still compares paths, which is the
    /// same order: a handle sorts as its token does.
    key: Box<str>,
}

impl DiagramOccurrenceIdentity {
    fn root(semantic_id: SymbolId, token: &str) -> Self {
        let mut key = String::new();
        push_key_segment(&mut key, token);
        Self {
            semantic_path: vec![semantic_id].into_boxed_slice(),
            key: key.into(),
        }
    }

    fn child(&self, semantic_id: SymbolId, token: &str) -> Self {
        let mut path = self.semantic_path.to_vec();
        path.push(semantic_id);
        let mut key = self.key.to_string();
        push_key_segment(&mut key, token);
        Self {
            semantic_path: path.into_boxed_slice(),
            key: key.into(),
        }
    }

    fn contains(&self, semantic_id: SymbolId) -> bool {
        self.semantic_path.contains(&semantic_id)
    }

    fn semantic_id(&self) -> SymbolId {
        *self
            .semantic_path
            .last()
            .expect("a diagram occurrence path is never empty")
    }

    /// The settled boundary form of this occurrence.
    pub fn stable_key(&self) -> &str {
        &self.key
    }
}

fn push_key_segment(key: &mut String, token: &str) {
    key.push_str(&token.len().to_string());
    key.push(':');
    key.push_str(token);
}

/// Authored FeatureTyping of a projected element, for compact node labels.
///
/// This is the declaration's [`crate::details::ElementDetails::typing`] family, not its
/// effective-type closure. Implied library types inherited through subsetting `Parts::parts`,
/// `Items::items`, and the rest of the kernel chain belong in inspectors and queries, not on
/// every diagram node.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DiagramElementTyping {
    Absent,
    Resolved(Box<[SymbolId]>),
    Partial(Box<[SymbolId]>),
    Ambiguous(Box<[SymbolId]>),
    Unresolved,
    Unsupported,
    Recovery,
    Incomplete,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiagramCompartment {
    pub kind: DiagramCompartmentKind,
    pub provenance: DiagramCompartmentProvenance,
    pub members: Box<[DiagramOccurrenceIdentity]>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DiagramRelationshipTarget {
    Resolved(DiagramRelationshipEndpoint),
    Ambiguous(Box<[DiagramRelationshipEndpoint]>),
    Unresolved,
    Unsupported,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiagramRelationshipEndpoint {
    pub semantic_id: SymbolId,
    pub occurrence: DiagramEndpointOccurrence,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DiagramEndpointOccurrence {
    Resolved(DiagramOccurrenceIdentity),
    Ambiguous(Box<[DiagramOccurrenceIdentity]>),
    OutsideProjection,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiagramRelationship {
    /// Position of this relationship among the source element's published relationships.
    pub ordinal: u32,
    pub source: DiagramOccurrenceIdentity,
    pub source_semantic_id: SymbolId,
    pub kind: DiagramRelationshipKind,
    pub target: DiagramRelationshipTarget,
    pub provenance: RelationshipProvenance,
    pub source_location: Option<SourceLocation>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DiagramEdgeKind {
    Containment,
    Connector,
    Flow,
    Succession,
    Transition,
    InitialState,
    Traceability(DiagramTraceabilityKind),
    Relationship(Box<str>),
}

impl DiagramEdgeKind {
    fn is_frame(&self) -> bool {
        matches!(self, Self::Relationship(kind) if kind.as_ref() == FRAME_EDGE)
    }

    fn is_satisfy(&self) -> bool {
        use DiagramTraceabilityKind as T;
        matches!(self, Self::Traceability(T::Satisfy | T::NotSatisfy))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiagramTraceabilityKind {
    Satisfy,
    NotSatisfy,
    Verify,
    Derivation,
}

struct TraceabilityEdge {
    origin: DiagramOccurrenceIdentity,
    source: DiagramOccurrenceIdentity,
    target: DiagramOccurrenceIdentity,
    kind: DiagramEdgeKind,
    provenance: RelationshipProvenance,
    location: SourceLocation,
}

impl TraceabilityEdge {
    /// Whether the edge is drawn from the ends of the connection usage that declares it.
    fn is_connection(&self) -> bool {
        !self.kind.is_frame()
            && !matches!(
                self.kind,
                DiagramEdgeKind::Traceability(
                    DiagramTraceabilityKind::Satisfy
                        | DiagramTraceabilityKind::NotSatisfy
                        | DiagramTraceabilityKind::Verify
                )
            )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiagramEdge {
    /// Index into the projection's `elements` of the element this edge was composed for: the
    /// contained element for containment, the state for an initial-state edge, the transition or
    /// connector usage for a composed edge.
    pub origin: u32,
    pub source: DiagramOccurrenceIdentity,
    pub source_semantic_id: SymbolId,
    pub target: DiagramOccurrenceIdentity,
    pub target_semantic_id: SymbolId,
    pub kind: DiagramEdgeKind,
    pub provenance: RelationshipProvenance,
    pub source_location: Option<SourceLocation>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DiagramScene {
    General,
    Interconnection,
    ActionFlow,
    StateTransition(DiagramStateTransitionScene),
    Sequence(DiagramSequenceScene),
    Browser,
    Grid,
    Geometry,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiagramStateTransitionScene {
    pub machine: Option<SymbolId>,
    pub vertices: Box<[DiagramStateVertex]>,
    pub transitions: Box<[DiagramStateTransition]>,
}

/// One vertex of a state-transition scene.
///
/// The label is not carried: it is the element's authored name, which the publication already
/// stores. A consumer that renders one reads it with [`PublishedResolution::symbol_name`], which
/// borrows from the settled symbol blob, rather than being handed a copy per vertex.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DiagramStateVertex {
    /// Index into the projection's `elements` of the element this vertex draws, so a consumer
    /// places the vertex without matching it by name or source.
    pub element: u32,
    pub semantic_id: SymbolId,
    pub kind: DiagramStateVertexKind,
    /// A `parallel` state: its nested states are concurrent regions (SysML 8.2.2.17).
    pub parallel: bool,
    pub source: SourceLocation,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DiagramTransitionFeature {
    Absent,
    Resolved {
        label: Box<str>,
        target: SymbolId,
        source: SourceLocation,
    },
    Unresolved,
    Ambiguous,
    Unsupported,
}

/// Whether a state-transition edge is the machine's initial-state edge or an authored transition.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DiagramTransitionRole {
    Initial,
    Transition,
}

impl DiagramTransitionRole {
    /// The suffix a scene id carries for this role.
    pub const fn scene_suffix(self) -> &'static str {
        match self {
            Self::Initial => "initial",
            Self::Transition => "edge",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiagramStateTransition {
    /// Index into the projection's `elements` of the element the transition was composed for.
    pub origin: u32,
    pub role: DiagramTransitionRole,
    pub label: Option<Box<str>>,
    pub source: SymbolId,
    pub target: SymbolId,
    pub trigger: DiagramTransitionFeature,
    pub guard: DiagramTransitionFeature,
    pub effect: DiagramTransitionFeature,
    pub provenance: RelationshipProvenance,
    pub source_location: SourceLocation,
}

/// A view the model does not author: the General View the semantic authority offers for a
/// document, so that a model without `view` usages can still be drawn.
///
/// It exposes each named top-level member of the document, without recursion, exactly as an
/// authored `view` with one `expose <name>;` per member and no filter would. A recursive expose
/// would open every nested element at once; exposing the members alone draws them closed, to be
/// opened through disclosure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiagramDefaultView {
    pub kind: DiagramViewKind,
    /// The document the view is offered for, spanning its exposed members from the first to the
    /// last: the source the view is derived from.
    pub source: SourceLocation,
    /// The exposed top-level members, in source order.
    pub exposed: Box<[SymbolId]>,
}

/// The authored `view` usage equivalent to a default view, in parts for an edit to spell out:
/// `view <name> : <definition> { expose <member>; ... }`, declared in the document's root
/// namespace. There each `expose` names the document's own top-level member, which the root
/// namespace finds before any member of another document. The definition and members are
/// handles; an edit spells them with `import_path` and `import_reference_spelling`, which this
/// query has checked can spell each one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiagramViewDeclaration {
    /// A name no root namespace member of the workspace or its libraries has.
    pub name: DiagramViewName,
    /// The standard view definition that types the view.
    pub definition: SymbolId,
    /// The exposed members, in the default view's order.
    pub exposes: Box<[SymbolId]>,
}

/// The name of an added view: `overview`, or `overview2`, `overview3`, ... when that is taken.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DiagramViewName {
    ordinal: u32,
}

impl DiagramViewName {
    pub fn spelling(self) -> String {
        match self.ordinal {
            1 => "overview".to_owned(),
            ordinal => format!("overview{ordinal}"),
        }
    }
}

/// An authored view usage that no standard view definition types, so no view kind draws it:
/// typed by a view definition such as `view def TreeView;` that specializes none of them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiagramNonstandardView {
    pub semantic_id: SymbolId,
    /// The view definitions that type it, none of which is or specializes a standard one.
    pub definitions: Box<[SymbolId]>,
    pub source: SourceLocation,
}

/// The view a projection draws: an authored view usage or a default view of a document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DiagramProjectedView {
    Authored(DiagramViewCatalogEntry),
    Default(DiagramDefaultView),
}

impl DiagramProjectedView {
    pub fn kind(&self) -> DiagramViewKind {
        match self {
            Self::Authored(entry) => entry.kind,
            Self::Default(view) => view.kind,
        }
    }

    /// The document the view belongs to: the authored view's, or the document a default view is
    /// offered for.
    pub fn document(&self) -> crate::DocumentId {
        match self {
            Self::Authored(entry) => entry.source.document,
            Self::Default(view) => view.source.document,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiagramViewProjection {
    pub view: DiagramProjectedView,
    pub rendering: Option<DiagramRendering>,
    pub element_table: Option<DiagramElementTable>,
    pub textual_fragments: Option<Box<[DiagramTextualFragment]>>,
    pub exposed_roots: Box<[SymbolId]>,
    /// Local patch: for an `axesByExpose` matrix, and for a Grid View with no rendering, the
    /// elements each `expose` names, in order.
    pub exposure_groups: Box<[BTreeSet<SymbolId>]>,
    /// Fork: on a Grid View, the exposed elements nested in another exposed element that is not
    /// a package (a requirement's subject, a part's own parts). A matrix lists them on an axis
    /// only where they take part in a relationship. Empty for other view kinds.
    pub grid_nested: BTreeSet<SymbolId>,
    /// Fork: on a Grid View, those of `grid_nested` that are exposed only because another exposed
    /// element inherits them. A matrix never lists one for a relationship it could take.
    pub grid_inherited: BTreeSet<SymbolId>,
    pub elements: Box<[DiagramElement]>,
    pub relationships: Box<[DiagramRelationship]>,
    pub edges: Box<[DiagramEdge]>,
    pub scene: DiagramScene,
    pub incomplete_reasons: Box<[DiagramIncompleteReason]>,
    /// Port families of an interconnection view's connectors; empty for other view kinds.
    pub port_families: Box<[DiagramPortFamily]>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum DiagramRenderingKind {
    ElementTable,
    InterconnectionDiagram,
    TreeDiagram,
    TextualNotation,
    RelationshipMatrix,
}

/// The effective rendering selected by the semantic model. An absent rendering uses the view's
/// default notation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DiagramRendering {
    Supported {
        target: SymbolId,
        kind: DiagramRenderingKind,
    },
    Matrix {
        target: SymbolId,
        selection: DiagramMatrixSelection,
    },
    Unsupported {
        target: SymbolId,
        kind: Option<DiagramRenderingKind>,
    },
    Unresolved,
    Ambiguous,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DiagramMatrixSelection {
    pub relationship: DiagramMatrixRelationship,
    pub rows: DiagramMatrixRows,
    /// Local patch: how row and column headers are labelled.
    pub labels: DiagramMatrixLabels,
    /// Local patch: rows come from the first `expose`, columns from the second.
    pub axes_by_expose: bool,
}

/// Local patch: header labels of a relationship matrix.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiagramMatrixLabels {
    Name,
    Id,
    IdAndName,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiagramMatrixRelationship {
    Satisfaction,
    Verification,
    Derivation,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiagramMatrixRows {
    Source,
    Target,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiagramElementTable {
    pub columns: Box<[DiagramTableColumn]>,
    pub rows: Box<[DiagramTableRow]>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DiagramTableColumn {
    Identifier,
    Name,
    /// The elements a connection joins, on a table that lists connections.
    Connects,
    Documentation,
    View {
        view: SymbolId,
        name: Box<str>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiagramTableRow {
    pub element: SymbolId,
    pub source: SourceLocation,
    /// One cell per column, in column order. An empty cell has no value.
    pub cells: Box<[Option<Box<str>>]>,
    /// The one feature each custom cell shows, keyed by the cell's column index. A cell that
    /// shows several features, or none, has no entry.
    pub cell_features: BTreeMap<usize, SymbolId>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiagramTextualFragment {
    pub source: SourceLocation,
    /// Owned declarations excluded by the view's active filters.
    pub excluded: Box<[crate::TextRange]>,
}

/// Connectors whose ports belong to one family of related port definitions.
///
/// A connector's port type is the most specific port definition every end's typing specializes
/// (reflexively, conjugation ignored, standard-library definitions excluded). Port types related
/// by specialization within one view form a family. A connector without such a type (unrelated
/// or untyped ends, ends that are not ports) belongs to no family.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiagramPortFamily {
    /// The family's most general port types, which name it.
    pub general: Box<[SymbolId]>,
    /// Every connector port type in the family, in qualified-name order.
    pub types: Box<[SymbolId]>,
    /// The connector elements in the family, in occurrence order.
    pub connectors: Box<[DiagramOccurrenceIdentity]>,
}

impl PublishedResolution {
    /// The occurrence identity of an exposed root, as the projection spells it.
    ///
    /// An occurrence carries its published scene key, which is derived from boundary tokens, so
    /// only the publication can mint one. A consumer that has a root handle and wants the
    /// occurrence the projection uses for it asks here instead of assembling the path itself.
    pub fn diagram_root_occurrence(&self, root: SymbolId) -> Option<DiagramOccurrenceIdentity> {
        let token = self.symbol_token(root)?;
        Some(DiagramOccurrenceIdentity::root(root, token.as_str()))
    }

    /// The display name of one catalogued diagram view, borrowed from this publication.
    ///
    /// The authored name where the view usage has one, and its `::`-joined display path where it
    /// is anonymous. The fallback is the authority's rule, not a consumer's, so it lives here
    /// rather than being re-decided at each edge that renders a view picker.
    pub fn diagram_view_name(&self, view: SymbolId) -> Option<&str> {
        self.symbol_name(view).or_else(|| self.qualified_name(view))
    }

    /// Every authored view usage with the standard view kinds it is catalogued as: for each of
    /// its types, the most specific standard view definitions that type conforms to. `None` if
    /// the standard library defines a standard view definition more than once.
    fn classified_view_usages(&self) -> Option<Vec<(SymbolEntry, BTreeSet<DiagramViewKind>)>> {
        let mut definitions = BTreeMap::new();
        for kind in DiagramViewKind::ALL {
            let entries = resolved_values(self.search_elements(ElementSearch {
                kind: ElementKind::ViewDefinition,
                source: ElementSource::StandardLibrary,
            }));
            let matches = entries
                .iter()
                .filter(|entry| entry.name.as_deref() == Some(definition_name(kind)))
                .collect::<Vec<_>>();
            if matches.len() > 1 {
                return None;
            }
            if let Some(entry) = matches.first() {
                definitions.insert(entry.identity, kind);
            }
        }

        let mut usages = Vec::new();
        for entry in resolved_values(self.search_elements(ElementSearch {
            kind: ElementKind::ViewUsage,
            source: ElementSource::Workspace,
        })) {
            let types = resolved_values(self.direct_types(entry.identity));
            let supertypes = |symbol| {
                resolved_values(
                    self.all_supertypes(symbol, crate::SpecializationScope::Subclassification),
                )
            };
            // Each authored type contributes the most specific standard view definitions it
            // conforms to. `StateTransitionView` and `ActionFlowView` specialize
            // `InterconnectionView`; a view typed by one of them is that view, not also an
            // interconnection view.
            let kinds = types
                .iter()
                .flat_map(|ty| {
                    let standard = std::iter::once(ty.symbol)
                        .chain(supertypes(ty.symbol).iter().copied())
                        .filter(|symbol| definitions.contains_key(symbol))
                        .collect::<BTreeSet<_>>();
                    standard
                        .iter()
                        .filter(|general| {
                            !standard.iter().any(|specific| {
                                specific != *general && supertypes(*specific).contains(general)
                            })
                        })
                        .map(|definition| definitions[definition])
                        .collect::<Vec<_>>()
                })
                .collect::<BTreeSet<_>>();
            usages.push((entry, kinds));
        }
        Some(usages)
    }

    /// The authored view usages no standard view definition types, with the view definitions
    /// that do. The catalog cannot draw them -- it does not know their view kind -- so they are
    /// reported, never silently dropped.
    pub fn diagram_nonstandard_views(&self) -> QueryOutcome<Box<[DiagramNonstandardView]>> {
        let Some(usages) = self.classified_view_usages() else {
            return self
                .model
                .query_outcome(QueryAnswer::Ambiguous(Box::new([])));
        };
        let mut views = usages
            .into_iter()
            .filter(|(_, kinds)| kinds.is_empty())
            .map(|(entry, _)| DiagramNonstandardView {
                semantic_id: entry.identity,
                definitions: resolved_values(self.direct_types(entry.identity))
                    .iter()
                    .map(|ty| ty.symbol)
                    .collect(),
                source: entry.location,
            })
            .collect::<Vec<_>>();
        views.sort_by_key(|view| view.semantic_id);
        self.model
            .query_outcome(QueryAnswer::Resolved(views.into_boxed_slice()))
    }

    pub fn diagram_view_catalog(&self) -> QueryOutcome<Box<[DiagramViewCatalogEntry]>> {
        let Some(usages) = self.classified_view_usages() else {
            return self
                .model
                .query_outcome(QueryAnswer::Ambiguous(Box::new([])));
        };
        let mut catalog = Vec::new();
        for (entry, kinds) in usages {
            for kind in kinds {
                catalog.push(DiagramViewCatalogEntry {
                    kind,
                    semantic_id: entry.identity,
                    reference: semantic_reference(
                        &entry,
                        self.qualified_name(entry.identity).unwrap_or_default(),
                        entry.owner.and_then(|owner| self.qualified_name(owner)),
                        self.document_identity(entry.location.document)
                            .unwrap_or_default(),
                    ),
                    source: entry.location,
                });
            }
        }
        // A handle sorts as its canonical identity does, so this is the identity order the
        // catalog has always published, without materialising either string.
        catalog.sort_by_key(|a| a.semantic_id);
        self.model
            .query_outcome(QueryAnswer::Resolved(catalog.into_boxed_slice()))
    }

    /// The default views of the workspace documents: one General View for each document that has
    /// a named top-level member, in document order. They are offered alongside the authored
    /// catalog, never in place of it; see [`DiagramDefaultView`].
    pub fn diagram_default_views(&self) -> QueryOutcome<Box<[DiagramDefaultView]>> {
        self.model.query_outcome(QueryAnswer::Resolved(
            self.default_views().into_boxed_slice(),
        ))
    }

    /// The default views, which every publication can list; see `diagram_default_views`.
    fn default_views(&self) -> Vec<DiagramDefaultView> {
        let mut by_document = BTreeMap::<crate::DocumentId, Vec<SymbolEntry>>::new();
        for entry in self
            .diagram_entries_for(ElementSource::Workspace)
            .into_values()
        {
            // An `expose` of an alias's name exposes the aliased element, and a comment or
            // documentation is not a model element a view draws, so neither is exposed itself.
            if entry.owner.is_none()
                && entry.name.is_some()
                && entry.kind != ElementKind::Alias
                && !entry.kind.conforms_to(ElementKind::AnnotatingElement)
            {
                by_document
                    .entry(entry.location.document)
                    .or_default()
                    .push(entry);
            }
        }
        by_document
            .into_values()
            .map(|mut members| {
                members.sort_by_key(|member| member.declaration_range.start);
                let first = members.first().expect("a document group has a member");
                let last = members.last().expect("a document group has a member");
                DiagramDefaultView {
                    kind: DiagramViewKind::General,
                    source: SourceLocation {
                        range: crate::TextRange {
                            start: first.declaration_range.start,
                            end: last.declaration_range.end,
                        },
                        ..first.location
                    },
                    exposed: members.iter().map(|member| member.identity).collect(),
                }
            })
            .collect()
    }

    /// The `view` usage that declares the default view of `document` as `kind` in the model.
    /// `Unresolved` if the document has no such default view; `Unsupported` if the standard
    /// library lacks the view definition or an exposed member cannot be spelled.
    pub fn diagram_default_view_declaration(
        &self,
        document: crate::DocumentId,
        kind: DiagramViewKind,
    ) -> QueryOutcome<DiagramViewDeclaration> {
        let views = match self.diagram_default_views().answer {
            QueryAnswer::Resolved(views) => views,
            QueryAnswer::Ambiguous(_) => {
                return self
                    .model
                    .query_outcome(QueryAnswer::Ambiguous(Box::new([])));
            }
            QueryAnswer::Unsupported => return self.model.query_outcome(QueryAnswer::Unsupported),
            QueryAnswer::Unresolved => return self.model.query_outcome(QueryAnswer::Unresolved),
            QueryAnswer::Recovery => return self.model.query_outcome(QueryAnswer::Recovery),
            QueryAnswer::Incomplete => return self.model.query_outcome(QueryAnswer::Incomplete),
        };
        let Some(view) = views
            .iter()
            .find(|view| view.source.document == document && view.kind == kind)
        else {
            return self.model.query_outcome(QueryAnswer::Unresolved);
        };
        let library_definitions = self.search_elements(ElementSearch {
            kind: ElementKind::ViewDefinition,
            source: ElementSource::StandardLibrary,
        });
        let definitions = resolved_values(library_definitions)
            .iter()
            .filter(|entry| entry.name.as_deref() == Some(definition_name(kind)))
            .map(|entry| entry.identity)
            .collect::<Vec<_>>();
        let definition = match definitions.as_slice() {
            [definition] => *definition,
            [] => return self.model.query_outcome(QueryAnswer::Unsupported),
            _ => {
                return self
                    .model
                    .query_outcome(QueryAnswer::Ambiguous(Box::new([])));
            }
        };
        // The edit spells each handle; refuse here what it could not spell.
        if self.import_path(definition).is_none()
            || view
                .exposed
                .iter()
                .any(|member| self.import_reference_spelling(*member).is_none())
        {
            return self.model.query_outcome(QueryAnswer::Unsupported);
        }
        // An unused root name, so the view neither collides with nor shadows another member.
        let taken = self
            .diagram_entries()
            .into_values()
            .filter(|entry| entry.owner.is_none())
            .filter_map(|entry| entry.name)
            .collect::<BTreeSet<_>>();
        let name = (1..)
            .map(|ordinal| DiagramViewName { ordinal })
            .find(|name| !taken.contains(name.spelling().as_str()))
            .expect("an unbounded sequence of names has an unused one");
        self.model
            .query_outcome(QueryAnswer::Resolved(DiagramViewDeclaration {
                name,
                definition,
                exposes: view.exposed.clone(),
            }))
    }

    /// The projection of the default view of `document` as `kind`: `Unresolved` if the document
    /// has no such default view.
    pub fn diagram_default_view(
        &self,
        document: crate::DocumentId,
        kind: DiagramViewKind,
    ) -> QueryOutcome<DiagramViewProjection> {
        let views = self.default_views();
        let Some(view) = views
            .into_iter()
            .find(|view| view.source.document == document && view.kind == kind)
        else {
            return self.model.query_outcome(QueryAnswer::Unresolved);
        };
        let exposed = view.exposed.clone();
        self.project_view(
            DiagramProjectedView::Default(view),
            &exposed,
            &[],
            &ExposureContexts::new(),
            BTreeSet::new(),
            &|_| false,
        )
    }

    /// The projection of `view` as its first catalogued kind. A view typed by more than one
    /// standard view definition has one catalog entry per kind; `diagram_view_of_kind` projects a
    /// chosen one.
    pub fn diagram_view(&self, view: SymbolId) -> QueryOutcome<DiagramViewProjection> {
        self.project_diagram_view(view, None, &|_| false)
    }

    /// The projection of `view`, as the catalogued `kind` when one is given, with the browser
    /// branches `expanded` names loaded. `expanded` is asked about the stable key of each
    /// occurrence (see [`DiagramOccurrenceIdentity::stable_key`]); other view kinds ignore it.
    pub fn diagram_view_expanding(
        &self,
        view: SymbolId,
        kind: Option<DiagramViewKind>,
        expanded: &dyn Fn(&str) -> bool,
    ) -> QueryOutcome<DiagramViewProjection> {
        self.project_diagram_view(view, kind, expanded)
    }

    /// The projection of `view` as the catalogued `kind`: `Unresolved` if `view` is not
    /// catalogued with that kind.
    pub fn diagram_view_of_kind(
        &self,
        view: SymbolId,
        kind: DiagramViewKind,
    ) -> QueryOutcome<DiagramViewProjection> {
        self.project_diagram_view(view, Some(kind), &|_| false)
    }

    fn project_diagram_view(
        &self,
        view: SymbolId,
        kind: Option<DiagramViewKind>,
        expanded: &dyn Fn(&str) -> bool,
    ) -> QueryOutcome<DiagramViewProjection> {
        let catalog = match self.diagram_view_catalog().answer {
            QueryAnswer::Resolved(value) => value,
            QueryAnswer::Ambiguous(_) => {
                return self
                    .model
                    .query_outcome(QueryAnswer::Ambiguous(Box::new([])));
            }
            QueryAnswer::Unsupported => {
                return self.model.query_outcome(QueryAnswer::Unsupported);
            }
            QueryAnswer::Unresolved => return self.model.query_outcome(QueryAnswer::Unresolved),
            QueryAnswer::Recovery => return self.model.query_outcome(QueryAnswer::Recovery),
            QueryAnswer::Incomplete => return self.model.query_outcome(QueryAnswer::Incomplete),
        };
        let Some(view_entry) = catalog
            .iter()
            .find(|entry| entry.semantic_id == view && kind.is_none_or(|kind| entry.kind == kind))
            .cloned()
        else {
            return self.model.query_outcome(QueryAnswer::Unresolved);
        };
        let exposed = match self.view_exposed_elements(view).answer {
            QueryAnswer::Resolved(exposed) => exposed,
            QueryAnswer::Ambiguous(_) => {
                return self
                    .model
                    .query_outcome(QueryAnswer::Ambiguous(Box::new([])));
            }
            QueryAnswer::Unsupported => return self.model.query_outcome(QueryAnswer::Unsupported),
            QueryAnswer::Unresolved => return self.model.query_outcome(QueryAnswer::Unresolved),
            QueryAnswer::Recovery => return self.model.query_outcome(QueryAnswer::Recovery),
            QueryAnswer::Incomplete => return self.model.query_outcome(QueryAnswer::Incomplete),
        };
        let reasons = exposed
            .obstacles
            .iter()
            .map(|obstacle| match obstacle {
                ViewExposureObstacle::ExposureUnresolved { exposure } => {
                    DiagramIncompleteReason::ExposureUnresolved {
                        exposure: *exposure,
                    }
                }
                ViewExposureObstacle::ExposureAmbiguous { exposure, .. } => {
                    DiagramIncompleteReason::ExposureAmbiguous {
                        exposure: *exposure,
                    }
                }
                ViewExposureObstacle::ExposureUnsupported { exposure } => {
                    DiagramIncompleteReason::ExposureUnsupported {
                        exposure: *exposure,
                    }
                }
                ViewExposureObstacle::FilterUnresolved { .. } => {
                    DiagramIncompleteReason::ViewFilterUnresolved
                }
                ViewExposureObstacle::FilterAmbiguous { .. } => {
                    DiagramIncompleteReason::ViewFilterAmbiguous
                }
                ViewExposureObstacle::FilterUnsupported { .. } => {
                    DiagramIncompleteReason::ViewFilterUnsupported
                }
            })
            .collect();
        self.project_view(
            DiagramProjectedView::Authored(view_entry),
            &exposed.elements,
            &exposed.inherited_within,
            &exposed.reached_through,
            reasons,
            expanded,
        )
    }

    /// The projection of `view` with `exposed` as its exposed elements, `inherited_within` of
    /// them only as members another one inherits, and `reached_through` how they were named.
    /// Authored and default views share it, so a default view draws exactly what an authored view
    /// with the same exposure draws. `reasons` carries the incompleteness the exposure already
    /// found.
    fn project_view(
        &self,
        view_entry: DiagramProjectedView,
        exposed: &[SymbolId],
        inherited_within: &[SymbolId],
        reached_through: &ExposureContexts,
        mut reasons: BTreeSet<DiagramIncompleteReason>,
        expanded: &dyn Fn(&str) -> bool,
    ) -> QueryOutcome<DiagramViewProjection> {
        let all = self.diagram_entries();
        let workspace = self
            .diagram_entries_for(ElementSource::Workspace)
            .into_keys()
            .collect::<BTreeSet<_>>();
        // Non-convergence is a property of the whole solve, so every view inherits it. Parser
        // recovery and unsupported syntax are attributed to their documents and reach a view only
        // through the documents it draws from (below), so an unrelated broken file does not mark
        // every view incomplete.
        if self
            .model
            .completeness()
            .obstacles()
            .any(|obstacle| matches!(obstacle, crate::PublicationObstacle::NonConverged))
        {
            reasons.insert(DiagramIncompleteReason::NonConverged);
        }
        // An authored view draws as its `render` selection says; a default view has none.
        let authored_view = match &view_entry {
            DiagramProjectedView::Authored(entry) => Some(entry.semantic_id),
            DiagramProjectedView::Default(_) => None,
        };
        let mut rendering = match &view_entry {
            DiagramProjectedView::Authored(entry) => {
                self.diagram_rendering(entry.semantic_id, entry.kind)
            }
            DiagramProjectedView::Default(_) => None,
        };
        let textual = matches!(
            rendering,
            Some(DiagramRendering::Supported {
                kind: DiagramRenderingKind::TextualNotation,
                ..
            })
        );
        match rendering.as_ref() {
            Some(DiagramRendering::Unsupported { .. }) => {
                reasons.insert(DiagramIncompleteReason::ViewRenderingUnsupported);
            }
            Some(DiagramRendering::Unresolved) => {
                reasons.insert(DiagramIncompleteReason::ViewRenderingUnresolved);
            }
            Some(DiagramRendering::Ambiguous) => {
                reasons.insert(DiagramIncompleteReason::ViewRenderingAmbiguous);
            }
            None | Some(DiagramRendering::Supported { .. } | DiagramRendering::Matrix { .. }) => {}
        }
        let exposed_set = exposed.iter().copied().collect::<BTreeSet<_>>();
        let is_tree = matches!(
            &view_entry,
            DiagramProjectedView::Authored(entry) if self.view_tree_rendering(entry.semantic_id).is_some()
        );
        // A recursive expose also exposes everything nested in its target. Those elements are
        // drawn inside their exposed owner, so only an element with no exposed ancestor is a root.
        // A Grid View draws no owner around its members (SysML 9.2.20.2.5: it arranges the exposed
        // elements themselves), so there every exposed element is a root: `expose P::**` puts
        // the requirements in `P` on the grid, not `P` alone.
        let grid = view_entry.kind() == DiagramViewKind::Grid;
        let roots = exposed_set
            .iter()
            .copied()
            .filter(|element| {
                if grid {
                    return true;
                }
                if inherited_within.contains(element) {
                    return false;
                }
                let mut owner = all.get(element).and_then(|entry| entry.owner);
                while let Some(current) = owner {
                    if exposed_set.contains(&current) {
                        return false;
                    }
                    owner = all.get(&current).and_then(|entry| entry.owner);
                }
                true
            })
            .collect::<BTreeSet<_>>();
        let grid_nested = if grid {
            let is_package = |kind: ElementKind| {
                matches!(kind, ElementKind::Package | ElementKind::LibraryPackage)
            };
            roots
                .iter()
                .copied()
                .filter(|element| {
                    if inherited_within.contains(element) {
                        return true;
                    }
                    let mut owner = all.get(element).and_then(|entry| entry.owner);
                    while let Some(current) = owner {
                        let entry = all.get(&current);
                        if exposed_set.contains(&current)
                            && !entry.is_some_and(|entry| is_package(entry.kind))
                        {
                            return true;
                        }
                        owner = entry.and_then(|entry| entry.owner);
                    }
                    false
                })
                .collect::<BTreeSet<_>>()
        } else {
            BTreeSet::new()
        };
        let grid_inherited = grid_nested
            .iter()
            .copied()
            .filter(|element| inherited_within.contains(element))
            .collect::<BTreeSet<_>>();
        let mut interconnection_presentation =
            view_entry.kind() == DiagramViewKind::Interconnection;
        if view_entry.kind() == DiagramViewKind::General {
            if let Some(DiagramRendering::Supported {
                kind: DiagramRenderingKind::InterconnectionDiagram,
                target,
            }) = rendering
            {
                interconnection_presentation = roots.iter().all(|root| {
                    all.get(root).is_some_and(|entry| {
                        matches!(
                            entry.kind,
                            ElementKind::PartDefinition | ElementKind::PartUsage
                        )
                    })
                });
                if !interconnection_presentation {
                    rendering = Some(DiagramRendering::Unsupported {
                        target,
                        kind: Some(DiagramRenderingKind::InterconnectionDiagram),
                    });
                    reasons.insert(DiagramIncompleteReason::ViewRenderingUnsupported);
                }
            }
        }

        let mut direct_children = BTreeMap::<SymbolId, Vec<SymbolId>>::new();
        for entry in all.values() {
            if let Some(owner) = &entry.owner {
                direct_children
                    .entry(*owner)
                    .or_default()
                    .push(entry.identity);
            }
        }
        for children in direct_children.values_mut() {
            children.sort();
            children.dedup();
        }
        let element_table = match rendering {
            Some(DiagramRendering::Supported {
                kind: DiagramRenderingKind::ElementTable,
                target,
            }) => authored_view.map(|view| {
                self.diagram_element_table(
                    view,
                    target,
                    &exposed_set,
                    &all,
                    &direct_children,
                    &mut reasons,
                )
            }),
            _ => None,
        };
        let mut occurrences = BTreeMap::<
            DiagramOccurrenceIdentity,
            (SymbolId, Option<DiagramOccurrenceIdentity>),
        >::new();
        let ends = ViewEnds::new(self, &all, reached_through);
        // Each connector with the resolved feature path of each of its ends.
        let mut connected_ports: Vec<(SymbolId, Vec<SymbolId>)> = Vec::new();
        if view_entry.kind() == DiagramViewKind::Interconnection {
            // Reuse the canonical connector paths, including intermediate port hops.
            // Do not expand generic library collections such as Port::subports as if
            // they were contextual physical ports.
            for connector in self.model.all_connectors().iter() {
                connected_ports.extend(
                    connector
                        .ends
                        .iter()
                        .filter_map(|end| ends.settled_path(&end.endpoint))
                        .map(|path| (connector.identity, path)),
                );
            }
        }
        let mut queue = VecDeque::new();
        for root in &roots {
            // The scene id of an occurrence is published text, so the boundary token is taken
            // here, once, where the publication is in hand.
            let Some(token) = self.symbol_token(*root) else {
                continue;
            };
            let occurrence = DiagramOccurrenceIdentity::root(*root, token.as_str());
            occurrences.insert(occurrence.clone(), (*root, None));
            queue.push_back(occurrence);
        }
        let mut browser_members =
            BTreeMap::<DiagramOccurrenceIdentity, DiagramBrowserMembers>::new();
        let mut browser_membership =
            BTreeMap::<DiagramOccurrenceIdentity, DiagramMembership>::new();
        while let Some(owner_occurrence) = queue.pop_front() {
            // SysML 9.2.20.2.5: a Grid View arranges the exposed elements and their
            // relationships; their members are not rows or columns of their own.
            if view_entry.kind() == DiagramViewKind::Grid {
                continue;
            }
            let owner = occurrences
                .get(&owner_occurrence)
                .expect("queued diagram occurrence must exist")
                .0;
            // A case's subject and actors are drawn as the parameters they are (SysML 8.2.3.22:
            // `«subject» drone : Drone`, an actor's stick figure), not as the structure of their
            // types: a use case's subject would otherwise draw the whole system beside it.
            if view_entry.kind() == DiagramViewKind::General
                && self.case_parameter_edge(owner).is_some()
            {
                continue;
            }
            // Owned and inherited members: a usage also has the features of its types. A browser
            // presents that membership hierarchy, but only as far as it has been opened -- every
            // branch at once repeated each type's members under every usage, thousands of rows
            // for a modest package.
            let mut children = resolved_values(self.effective_features(owner)).to_vec();
            children.extend(
                direct_children
                    .get(&owner)
                    .into_iter()
                    .flatten()
                    .filter_map(|identity| all.get(identity).cloned()),
            );
            // The end of a connection stands for the feature it references, which is drawn with its
            // contents in its own place. The contents at every end too would repeat a whole system
            // for each of its connections.
            if self
                .model
                .declaration_of(owner)
                .is_some_and(|end| self.model.is_end_feature(end))
            {
                children.retain(|child| {
                    child.owner.is_none_or(|declarer| {
                        declarer == owner
                            || all
                                .get(&declarer)
                                .is_none_or(|entry| !entry.kind.conforms_to(ElementKind::Feature))
                    })
                });
            }
            children.sort_by_key(|left| left.identity);
            children.dedup_by(|left, right| left.identity == right.identity);
            // An action flow names nodes its action inherits from the library, the `start`
            // and `done` of `Actions::Action`, as the ends of its successions, and a state
            // machine names the `done` of `States::StateAction` as a transition target. Such a
            // feature is a node of the view where a succession or transition of this owner
            // begins or ends at it.
            let library_ends = if matches!(
                view_entry.kind(),
                DiagramViewKind::ActionFlow | DiagramViewKind::StateTransition
            ) {
                self.library_succession_ends(&children, &workspace)
            } else {
                BTreeSet::new()
            };
            let owned_connectors = children
                .iter()
                .map(|child| child.identity)
                .collect::<BTreeSet<_>>();
            // A browser loads the members of its exposed roots and of the branches the client
            // has opened; of any other row it only records that members are there to load.
            let load_members = view_entry.kind() != DiagramViewKind::Browser
                || owner_occurrence.semantic_path.len() == 1
                || expanded(owner_occurrence.stable_key());
            // The namespaces that declare the elements below this occurrence's root. A feature
            // they declare is already laid out on this path; repeating it one level down is the
            // recursion of a type through its own features (an enumeration value typed by its
            // enumeration has the enumeration's values as features). Expanding those repeats
            // every ordering of the features, factorial in their number. A browser shows that
            // membership, one opened branch at a time, so it keeps it.
            let path_declarers = if view_entry.kind() == DiagramViewKind::Browser {
                BTreeSet::new()
            } else {
                owner_occurrence.semantic_path[1..]
                    .iter()
                    .filter_map(|element| all.get(element).and_then(|entry| entry.owner))
                    .collect::<BTreeSet<_>>()
            };
            let mut has_members = false;
            for child in &children {
                // A use case's objective is drawn in its `objective` compartment, not as a node,
                // unless a tree has a box for what it holds, as for a concern it frames.
                if view_entry.kind() == DiagramViewKind::General
                    && is_use_case(
                        all.get(&owner)
                            .map_or(ElementKind::Package, |entry| entry.kind),
                    )
                    && self.is_objective(child.identity)
                    && !(is_tree
                        && exposed_set.iter().any(|element| {
                            all.get(element)
                                .is_some_and(|entry| entry.owner == Some(child.identity))
                        }))
                {
                    continue;
                }
                // `include u;` is the arrow from the use case to `u`, not a node of its own
                // (SysML 8.2.3.25): see the `IncludeUseCase` relationships below.
                if view_entry.kind() == DiagramViewKind::General
                    && is_use_case(
                        all.get(&owner)
                            .map_or(ElementKind::Package, |entry| entry.kind),
                    )
                    && self.include_by_reference(child.identity).is_some()
                {
                    continue;
                }
                // An inherited library port is still a port of this contextual part. Omitting
                // it removes resolved connector endpoints (e.g. a purchased sensor's data). It
                // is connected in this occurrence only: an end path that ends at this occurrence
                // (`sensor.data`), or a bare end of a connector this occurrence owns. The same
                // port inherited by another part stays hidden there.
                let inherited_port = view_entry.kind() == DiagramViewKind::Interconnection
                    && child.kind == ElementKind::PortUsage
                    && {
                        let mut path = owner_occurrence.semantic_path.to_vec();
                        path.push(child.identity);
                        connected_ports.iter().any(|(connector, end)| {
                            (1..=end.len()).any(|length| {
                                let hops = &end[..length];
                                hops.last() == Some(&child.identity)
                                    && if length == 1 {
                                        owned_connectors.contains(connector)
                                    } else {
                                        path.len() >= length
                                            && ends.admits(
                                                *connector,
                                                &path,
                                                hops,
                                                EndReading::Feature,
                                            )
                                    }
                            })
                        })
                    };
                if !workspace.contains(&child.identity)
                    && !library_ends.contains(&child.identity)
                    && !inherited_port
                {
                    continue;
                }
                // The element itself repeating keeps its cycle-closing occurrence (below); a
                // different feature of a declaration already on the path is not presented again.
                if !owner_occurrence.contains(child.identity)
                    && child
                        .owner
                        .is_some_and(|declarer| path_declarers.contains(&declarer))
                {
                    continue;
                }
                // Lowering structure is not part of the browsed model: the ends a `flow` declares
                // for its endpoints, the anonymous features under them, and value expressions,
                // which the attribute that owns them already presents.
                if view_entry.kind() == DiagramViewKind::Browser
                    && (child.kind == ElementKind::FlowEnd
                        || child.kind.conforms_to(ElementKind::Expression))
                {
                    continue;
                }
                // Nor is it a node of any other view: a usage's multiplicity (`joints : Motor[6]`)
                // and a KerML expression, with the result features beneath them, are parts of a
                // declaration that its own notation shows (SysML 8.2.3.6 `UsageDeclaration`). A
                // SysML usage that is an expression -- a calculation or a constraint -- is a node.
                if is_declaration_structure(child.kind) {
                    continue;
                }
                if !self.diagram_view_selects(&view_entry, child.identity, &mut reasons) {
                    continue;
                }
                has_members = true;
                if !load_members {
                    continue;
                }
                let Some(token) = self.symbol_token(child.identity) else {
                    continue;
                };
                let occurrence = owner_occurrence.child(child.identity, token.as_str());
                if view_entry.kind() == DiagramViewKind::Browser {
                    browser_membership.insert(
                        occurrence.clone(),
                        if child.owner == Some(owner) {
                            DiagramMembership::Owned
                        } else {
                            DiagramMembership::Inherited
                        },
                    );
                }
                let inserted = occurrences
                    .insert(
                        occurrence.clone(),
                        (child.identity, Some(owner_occurrence.clone())),
                    )
                    .is_none();
                // Recursive types have an unbounded semantic instance tree. Present the cycle-closing
                // occurrence, but do not invent an arbitrary depth beyond the first repeated declaration.
                if inserted && !owner_occurrence.contains(child.identity) {
                    queue.push_back(occurrence);
                }
            }
            if view_entry.kind() == DiagramViewKind::Browser {
                browser_members.insert(
                    owner_occurrence.clone(),
                    match (has_members, load_members) {
                        (false, _) => DiagramBrowserMembers::None,
                        (true, true) => DiagramBrowserMembers::Loaded,
                        (true, false) => DiagramBrowserMembers::Unloaded,
                    },
                );
            }
        }
        let mut projected_roots = occurrences
            .iter()
            .filter_map(|(_, (identity, owner))| owner.is_none().then_some(*identity))
            .collect::<BTreeSet<_>>();
        // Relationship usages may be owned outside the exposed subtrees (a deployment
        // allocation normally belongs to the enclosing assembly). Include the authored
        // relationship when its metaclass passes the filter and both of its settled ends
        // are already represented. Do not expose unrelated endpoints or expand its owner. A
        // Grid View's relationship matrix shows the same relationships as cells.
        if matches!(
            view_entry.kind(),
            DiagramViewKind::General | DiagramViewKind::Grid
        ) {
            let already_present = occurrences
                .values()
                .map(|(id, _)| *id)
                .collect::<BTreeSet<_>>();
            let represented = occurrences.keys().cloned().collect::<Vec<_>>();
            let represented = ends.drawn(&represented);
            for entry in all
                .values()
                .filter(|entry| workspace.contains(&entry.identity))
            {
                let Some((source_kind, target_kind, _)) = general_binary_relationship(entry.kind)
                else {
                    continue;
                };
                if already_present.contains(&entry.identity)
                    || !self.diagram_view_selects(&view_entry, entry.identity, &mut reasons)
                {
                    continue;
                }
                let Some(inspection) = usable_value(self.inspect(entry.identity)) else {
                    continue;
                };
                let Some(token) = self.symbol_token(entry.identity) else {
                    continue;
                };
                let origin = DiagramOccurrenceIdentity::root(entry.identity, token.as_str());
                let end_present = |kind| {
                    inspection.relationships.iter().any(|relationship| {
                        relationship_kind_from_name(relationship.kind) == Some(kind)
                            && represented.occurrence(
                                &origin,
                                &relationship.features,
                                EndReading::of(kind),
                            ) != DiagramEndpointOccurrence::OutsideProjection
                    })
                };
                if !end_present(source_kind) || !end_present(target_kind) {
                    continue;
                }
                occurrences.insert(origin, (entry.identity, None));
            }
        }
        if view_entry.kind() == DiagramViewKind::Interconnection {
            // Connections between separately exposed modules are commonly owned by
            // their enclosing assembly. Select their canonical endpoint paths, not
            // merely their terminal port declarations: two sensors may inherit the
            // same port while only one sensor is exposed.
            let represented = occurrences.keys().cloned().collect::<Vec<_>>();
            let represented = ends.drawn(&represented);
            // A chain needs more than its last feature: a port exposed by itself does not say of
            // which part it is.
            let shows_end = |origin: &DiagramOccurrenceIdentity, named: &[SymbolId]| {
                represented.shows(origin, named, EndReading::Feature, named.len().min(2))
            };
            // SysML 8.2.3.13: a flow between features of two ports is drawn on the line
            // between those ports, so a flow end is shown when the port on its path is: the
            // longest leading part of the chain (`a.p` of `a.p.x`) that is drawn.
            let shows_flow_end = |origin: &DiagramOccurrenceIdentity, named: &[SymbolId]| {
                shows_end(origin, named)
                    || (2..named.len()).any(|length| shows_end(origin, &named[..length]))
            };
            let not_drawn = |identity: SymbolId| {
                workspace.contains(&identity)
                    && !occurrences.values().any(|(id, _)| *id == identity)
            };
            let root = |identity: SymbolId| {
                self.symbol_token(identity)
                    .map(|token| DiagramOccurrenceIdentity::root(identity, token.as_str()))
            };
            let connectors = self.model.all_connectors();
            let flows = self.model.all_flows();
            // In the context of a usage, a connector that redefines another replaces it (7.6.1):
            // the one it replaces has no line of its own between the same two occurrences.
            let mut replacing = BTreeMap::<SymbolId, Vec<&DiagramOccurrenceIdentity>>::new();
            for (occurrence, (identity, _)) in &occurrences {
                if all.get(identity).is_some_and(|entry| {
                    matches!(
                        entry.kind,
                        ElementKind::ConnectionUsage | ElementKind::InterfaceUsage
                    )
                }) {
                    for redefined in ends.redefined(*identity).iter() {
                        replacing.entry(*redefined).or_default().push(occurrence);
                    }
                }
            }
            let replaced = |origin: &DiagramOccurrenceIdentity, named: &[Vec<SymbolId>]| {
                let joined = |source: &DiagramOccurrenceIdentity| {
                    named
                        .iter()
                        .map(|named| represented.occurrence(source, named, EndReading::Feature))
                        .collect::<Vec<_>>()
                };
                replacing.get(&origin.semantic_id()).is_some_and(|others| {
                    others.iter().any(|other| joined(other) == joined(origin))
                })
            };
            let incident = connectors
                .iter()
                .filter(|connector| not_drawn(connector.identity) && connector.ends.len() >= 2)
                .filter_map(|connector| {
                    let origin = root(connector.identity)?;
                    let named = connector
                        .ends
                        .iter()
                        .map(|end| ends.path(&end.endpoint))
                        .collect::<Option<Vec<_>>>()?;
                    (named.iter().all(|named| shows_end(&origin, named))
                        && !replaced(&origin, &named))
                    .then_some(origin)
                })
                .chain(
                    flows
                        .iter()
                        .filter(|flow| not_drawn(flow.identity))
                        .filter_map(|flow| {
                            let origin = root(flow.identity)?;
                            [&flow.source, &flow.target]
                                .into_iter()
                                .all(|end| {
                                    ends.path(end)
                                        .is_some_and(|named| shows_flow_end(&origin, &named))
                                })
                                .then_some(origin)
                        }),
                )
                .collect::<Vec<_>>();
            for origin in incident {
                let identity = origin.semantic_id();
                if self.diagram_view_selects(&view_entry, identity, &mut reasons) {
                    occurrences.insert(origin, (identity, None));
                }
            }
        }
        let traceability = if matches!(
            view_entry.kind(),
            DiagramViewKind::General | DiagramViewKind::Grid
        ) {
            self.diagram_traceability(&view_entry, &ends, &mut occurrences, &mut reasons)
        } else {
            Vec::new()
        };
        if grid || view_entry.kind() == DiagramViewKind::General {
            // Fork: a Grid View marks a relationship's cell with the prefix keywords it was
            // declared with (`#refinement dependency`, `#derivation connection`), so the
            // relationship elements on the grid carry their prefix metadata annotations even
            // where no expose reaches them. A General View labels a dependency's arrow, a
            // connection's line and a derivation's arrow with them (SysML 7.27.4).
            let connections = traceability
                .iter()
                .map(|edge| edge.origin.semantic_id())
                .collect::<BTreeSet<_>>();
            let relationship_roots = occurrences
                .iter()
                .filter(|(_, (identity, owner))| {
                    owner.is_none()
                        && all.get(identity).is_some_and(|entry| match entry.kind {
                            ElementKind::Dependency => true,
                            ElementKind::ConnectionUsage => grid || connections.contains(identity),
                            ElementKind::AllocationUsage => grid,
                            _ => false,
                        })
                })
                .map(|(occurrence, (identity, _))| (occurrence.clone(), *identity))
                .collect::<Vec<_>>();
            for (occurrence, identity) in relationship_roots {
                let Ok(QueryAnswer::Resolved(annotations)) =
                    Ok::<_, ()>(self.metadata_annotations(identity).answer)
                else {
                    continue;
                };
                for annotation in annotations.iter().filter(|annotation| {
                    annotation.form == crate::MetadataAnnotationForm::PrefixKeyword
                }) {
                    let Some(token) = self.symbol_token(annotation.annotation) else {
                        continue;
                    };
                    occurrences
                        .entry(occurrence.child(annotation.annotation, token.as_str()))
                        .or_insert((annotation.annotation, Some(occurrence.clone())));
                }
            }
        }
        // The first value of a declaration is its value (`value_expressions`).
        let mut value_parts = HashMap::new();
        for value in self.model.storage.feature_values.iter() {
            value_parts.entry(value.declaration).or_insert(value);
        }
        let mut elements = occurrences
            .iter()
            .filter_map(|(occurrence_id, (identity, owner))| {
                all.get(identity).map(|entry| (occurrence_id, owner, entry))
            })
            .map(|(occurrence_id, owner, entry)| {
                // Direction and conjugation are settled facts about an element's own
                // declaration, not derived from its name or its owner's: `None` / `false` for a
                // declaration that carries no such fact, rather than a guess. A port and a
                // parameter of an action both have an authored direction; only a port's typing
                // can conjugate.
                let (direction, conjugated) = self
                    .model
                    .port_direction_and_conjugation(entry.identity)
                    .map(|(direction, conjugated)| {
                        (direction, conjugated && is_port_kind(entry.kind))
                    })
                    .unwrap_or_default();
                // An action flow view draws the parameters of an action on its border (`param-l`,
                // `param-r`, SysML 8.2.3.17), and the result of a calculation or of a case is one:
                // its membership makes it an `out` parameter, and admits no authored direction.
                let is_result = view_entry.kind() == DiagramViewKind::ActionFlow
                    && self
                        .model
                        .declaration_of(entry.identity)
                        .and_then(|declaration| self.model.effective_membership_role(declaration))
                        == Some(crate::MembershipRole::ReturnParameter);
                let direction = if is_result {
                    Some(FeatureDirection::Out)
                } else {
                    direction
                };
                let mut feature_direction = if is_port_kind(entry.kind) {
                    self.model.port_feature_direction_of(entry.identity)
                } else {
                    direction
                };
                // One declaration can occur below both P and ~P. Apply conjugation to
                // the occurrence, preserving the declaration's authored direction.
                for pair in occurrence_id.semantic_path.windows(2) {
                    // A conjugated typing reverses inherited members, not features
                    // authored directly in the port usage's own body.
                    if all
                        .get(&pair[1])
                        .is_some_and(|child| child.owner == Some(pair[0]))
                    {
                        continue;
                    }
                    if self
                        .model
                        .port_direction_and_conjugation(pair[0])
                        .is_some_and(|(_, conjugated)| conjugated)
                    {
                        feature_direction = feature_direction.map(|value| match value {
                            FeatureDirection::In => FeatureDirection::Out,
                            FeatureDirection::Out => FeatureDirection::In,
                            FeatureDirection::InOut => FeatureDirection::InOut,
                        });
                    }
                }
                // An unnamed `include u;` is shown with the name of `u`: its naming feature is the
                // action it performs (`PerformActionUsage::namingFeature`, SysML 8.3.17.14).
                let named = self
                    .include_by_reference(entry.identity)
                    .and_then(|include| match include.target {
                        RelationshipTarget::Resolved(included) => Some(included),
                        _ => None,
                    })
                    .unwrap_or(entry.identity);
                let identification = usable_value(self.effective_identification(named));
                let requirement_constraint_kind = self
                    .model
                    .declaration_of(entry.identity)
                    .and_then(|declaration| self.model.effective_membership_role(declaration))
                    .and_then(|role| match role {
                        crate::MembershipRole::RequirementConstraint(kind) => Some(kind),
                        _ => None,
                    });
                let constraint_text = self
                    .model
                    .declaration_of(entry.identity)
                    .and_then(|id| self.model.storage.declaration_facts(id))
                    .and_then(|facts| facts.constraint_text.clone());
                DiagramElement {
                    occurrence_id: occurrence_id.clone(),
                    semantic_id: entry.identity,
                    reference: semantic_reference(
                        entry,
                        self.qualified_name(entry.identity).unwrap_or_default(),
                        entry.owner.and_then(|owner| self.qualified_name(owner)),
                        self.document_identity(entry.location.document)
                            .unwrap_or_default(),
                    ),
                    kind: entry.kind,
                    // A declared name is its own effective name, so it survives an effective
                    // identification the publication cannot answer.
                    name: identification
                        .as_ref()
                        .and_then(|identification| match identification.name {
                            crate::EffectiveName::Resolved(name) => Some(name.into()),
                            crate::EffectiveName::Absent
                            | crate::EffectiveName::Unresolved
                            | crate::EffectiveName::NonConverged => None,
                        })
                        .or_else(|| entry.name.clone()),
                    name_is_implied: entry.name.is_none()
                        && identification.as_ref().is_some_and(|identification| {
                            matches!(identification.name, crate::EffectiveName::Resolved(_))
                        }),
                    objective: if view_entry.kind() == DiagramViewKind::General
                        && is_use_case(entry.kind)
                    {
                        self.use_case_objective(entry.identity)
                    } else {
                        None
                    },
                    required_constraint_text: if view_entry.kind() == DiagramViewKind::General
                        && requirement_constraint_kind
                            != Some(RequirementConstraintKind::Assumption)
                    {
                        constraint_text.clone()
                    } else {
                        None
                    },
                    assumed_constraint_text: if view_entry.kind() == DiagramViewKind::General
                        && requirement_constraint_kind
                            == Some(RequirementConstraintKind::Assumption)
                    {
                        constraint_text
                    } else {
                        None
                    },
                    short_name: identification.as_ref().and_then(|identification| {
                        match identification.short_name {
                            crate::EffectiveName::Resolved(name) => Some(name.into()),
                            crate::EffectiveName::Absent
                            | crate::EffectiveName::Unresolved
                            | crate::EffectiveName::NonConverged => None,
                        }
                    }),
                    documentation: if is_documented_requirement(entry.kind)
                        || (view_entry.kind() == DiagramViewKind::StateTransition
                            && is_state(entry.kind))
                    {
                        self.own_documentation(entry.identity)
                    } else {
                        Box::default()
                    },
                    requirement_constraint_kind,
                    satisfaction: self.diagram_satisfaction(entry.identity),
                    prefix_keyword: if entry.kind == ElementKind::MetadataUsage {
                        self.prefix_keyword(entry.identity, entry.owner)
                    } else {
                        None
                    },
                    declaration_prefix: self.declaration_prefix(entry.identity),
                    typing: diagram_element_typing(self.element_details(entry.identity)),
                    owner: owner.clone(),
                    source: entry.location,
                    compartments: Box::default(),
                    multiplicity: self.model.symbol_multiplicity(entry.identity),
                    value_part: self
                        .model
                        .declaration_of(entry.identity)
                        .and_then(|declaration| value_parts.get(&declaration))
                        .map(|value| value.value_part()),
                    direction,
                    conjugated,
                    state_subaction: self.model.state_subaction_kind(entry.identity),
                    is_parallel: self.model.is_parallel_state(entry.identity),
                    action_node_text: self.model.action_node_text(entry.identity),
                    succession_guard: self.model.succession_guard(entry.identity),
                    feature_direction,
                    browser_row: (view_entry.kind() == DiagramViewKind::Browser).then(|| {
                        DiagramBrowserRow {
                            membership: browser_membership
                                .get(occurrence_id)
                                .copied()
                                .unwrap_or(DiagramMembership::Owned),
                            members: browser_members
                                .get(occurrence_id)
                                .copied()
                                .unwrap_or(DiagramBrowserMembers::None),
                        }
                    }),
                }
            })
            .collect::<Vec<_>>();
        // A browser presents the model as it is written: siblings in declaration order, not
        // semantic-ID order. Owners are referenced by occurrence identity, so the order is free.
        if view_entry.kind() == DiagramViewKind::Browser {
            elements.sort_by_key(|element| (element.source.document, element.source.range));
        }
        // SysML 8.2.3.11: an Interconnection View shows parts and ports as nodes and connection
        // usages as edges. Attributes, expressions, actions, states, and the rest are not peer
        // boxes here. Keep the connector usages (they are edge origins, filtered out of the node
        // metadata downstream) and every container on a kept element's occurrence path. A
        // connector inside an action that joins the action's own parameters is notation of the
        // action flow view (8.2.3.17 `action-flow-relationship`): this view draws neither end.
        if view_entry.kind() == DiagramViewKind::Interconnection {
            let kept: BTreeSet<SymbolId> = elements
                .iter()
                .filter(|element| {
                    is_interconnection_node(element.kind)
                        || (is_connector_edge_element(element.kind)
                            && !self.is_behavior_connector(element, &all))
                })
                .flat_map(|element| element.occurrence_id.semantic_path.iter().copied())
                .collect();
            elements.retain(|element| kept.contains(&element.semantic_id));
            // An exposed element this view does not draw (an `item def` under `expose P::*`) is not
            // a root either: every root names a drawn element.
            projected_roots.retain(|root| kept.contains(root));
        }
        let element_kinds = elements
            .iter()
            .map(|element| (element.semantic_id, element.kind))
            .collect::<BTreeMap<_, _>>();
        // Each occurrence's projected members, gathered once rather than by scanning every
        // occurrence for each owner, in the order they are declared: a compartment lists its
        // members as the model text does.
        let mut members_of = HashMap::<&DiagramOccurrenceIdentity, Vec<_>>::new();
        for (child_occurrence, (child, projected_owner)) in &occurrences {
            if let Some(projected_owner) = projected_owner {
                members_of
                    .entry(projected_owner)
                    .or_default()
                    .push((child_occurrence, child));
            }
        }
        for members in members_of.values_mut() {
            members.sort_by(|(left_occurrence, left), (right_occurrence, right)| {
                let location = |child: &SymbolId| all.get(child).map(|entry| &entry.location);
                match (location(left), location(right)) {
                    (Some(left), Some(right)) => self.model.location_order(left, right),
                    (left, right) => right.is_some().cmp(&left.is_some()),
                }
                .then_with(|| left_occurrence.cmp(right_occurrence))
            });
        }
        for owner in &mut elements {
            let mut grouped = BTreeMap::<
                (DiagramCompartmentKind, DiagramCompartmentProvenance),
                Vec<DiagramOccurrenceIdentity>,
            >::new();
            for &(child_occurrence, child) in members_of
                .get(&owner.occurrence_id)
                .map_or(&[][..], Vec::as_slice)
            {
                // Patch local: o subject, os actors e os stakeholders de um caso ou requisito
                // ficam em compartimentos próprios (notação gráfica SysML v2), em vez de sumir
                // da vista colapsada. Expandido, o nó aparece e o compartimento sai.
                let Some(kind) = self.parameter_compartment(*child).or_else(|| {
                    element_kinds
                        .get(child)
                        .and_then(|kind| compartment_kind(*kind))
                }) else {
                    continue;
                };
                let provenance = if all.get(child).and_then(|entry| entry.owner.as_ref())
                    == Some(&owner.semantic_id)
                {
                    DiagramCompartmentProvenance::Direct
                } else {
                    DiagramCompartmentProvenance::Inherited
                };
                grouped
                    .entry((kind, provenance))
                    .or_default()
                    .push(child_occurrence.clone());
            }
            owner.compartments = grouped
                .into_iter()
                .map(|((kind, provenance), members)| DiagramCompartment {
                    kind,
                    provenance,
                    members: members.into_boxed_slice(),
                })
                .collect::<Vec<_>>()
                .into_boxed_slice();
        }
        let mut relationships = Vec::new();
        // For a flow end that names a feature the view does not draw: the drawn element on the
        // authored path to it (`chain_carrier`).
        let mut flow_carriers: Vec<(
            DiagramOccurrenceIdentity,
            DiagramRelationshipKind,
            DiagramOccurrenceIdentity,
        )> = Vec::new();
        // For a succession of a sequence view that ends at the `start` or the `done` of an action.
        let mut snapshot_ends = BTreeMap::new();
        // The occurrences the view draws: the candidates a relationship end chooses among.
        let drawn = ends.drawn(elements.iter().map(|element| &element.occurrence_id));
        for element in &elements {
            if let Some(inspection) = usable_value(self.inspect(element.semantic_id)) {
                for (index, relationship) in inspection.relationships.iter().enumerate() {
                    // A reference kind no diagram has a notation for, such as the unit of a
                    // quantity in a transition's effect, is not a diagram relationship.
                    let Some(kind) = relationship_kind_from_name(relationship.kind) else {
                        debug_assert!(
                            UNDRAWN_REFERENCE_KINDS.contains(&relationship.kind),
                            "reference kind `{}` is neither a diagram relationship nor undrawn",
                            relationship.kind
                        );
                        continue;
                    };
                    let required = relationship_is_required(view_entry.kind(), kind)
                        || (interconnection_presentation
                            && kind == DiagramRelationshipKind::ConnectorEnd);
                    let reading = EndReading::of(kind);
                    let target = match &relationship.target {
                        RelationshipTarget::Resolved(target) => {
                            let endpoint = drawn.endpoint(
                                &element.occurrence_id,
                                *target,
                                &relationship.features,
                                reading,
                            );
                            // SysML 8.2.3.13: a flow between features of two ports is shown
                            // on the line between those ports. Its end is a feature the view
                            // does not draw, so remember the element of its path that it does.
                            if interconnection_presentation
                                && matches!(
                                    kind,
                                    DiagramRelationshipKind::FlowSource
                                        | DiagramRelationshipKind::FlowTarget
                                )
                                && endpoint.occurrence
                                    == DiagramEndpointOccurrence::OutsideProjection
                            {
                                if let Some(carrier) = drawn.carrier(
                                    &element.occurrence_id,
                                    &relationship.features,
                                    reading,
                                ) {
                                    flow_carriers.push((
                                        element.occurrence_id.clone(),
                                        kind,
                                        carrier,
                                    ));
                                }
                            }
                            if view_entry.kind() == DiagramViewKind::Sequence
                                && matches!(
                                    kind,
                                    DiagramRelationshipKind::Succession
                                        | DiagramRelationshipKind::ThenTarget
                                )
                            {
                                let of = relationship.features.split_last().map(|(_, of)| {
                                    drawn.occurrence(&element.occurrence_id, of, reading)
                                });
                                if let (Some(at), Some(DiagramEndpointOccurrence::Resolved(of))) =
                                    (library_snapshot(*target, &all), of)
                                {
                                    let snapshot = of.child(*target, at.name());
                                    snapshot_ends.insert(
                                        (element.occurrence_id.clone(), index as u32),
                                        sequence::SnapshotEnd { at, of, snapshot },
                                    );
                                }
                            }
                            DiagramRelationshipTarget::Resolved(endpoint)
                        }
                        RelationshipTarget::Ambiguous(candidates) => {
                            if required {
                                reasons.insert(DiagramIncompleteReason::RelationshipAmbiguous {
                                    relationship: kind,
                                });
                            }
                            DiagramRelationshipTarget::Ambiguous(
                                candidates
                                    .iter()
                                    .map(|candidate| {
                                        drawn.endpoint(
                                            &element.occurrence_id,
                                            *candidate,
                                            &[*candidate],
                                            reading,
                                        )
                                    })
                                    .collect::<Vec<_>>()
                                    .into_boxed_slice(),
                            )
                        }
                        RelationshipTarget::Unresolved => {
                            if required {
                                reasons.insert(DiagramIncompleteReason::RelationshipUnresolved {
                                    relationship: kind,
                                });
                            }
                            DiagramRelationshipTarget::Unresolved
                        }
                        RelationshipTarget::Unsupported => {
                            if required {
                                reasons.insert(DiagramIncompleteReason::RelationshipUnsupported {
                                    relationship: kind,
                                });
                            }
                            DiagramRelationshipTarget::Unsupported
                        }
                    };
                    relationships.push(DiagramRelationship {
                        ordinal: index as u32,
                        source: element.occurrence_id.clone(),
                        source_semantic_id: element.semantic_id,
                        kind,
                        target,
                        provenance: relationship.provenance,
                        source_location: relationship.location,
                    });
                }
                // SysML 8.2.3.16 `flow-label`: a flow on a connection is labelled by its payload
                // type. A flow that writes no `of` still carries values of its source end
                // (Transfers::sourceOutput), so the views that draw a flow with its label (the
                // interconnection view, and the general view, 8.2.3.11 `general-view =|
                // interconnection-view`) publish the source item's own type as the implied payload.
                if interconnection_presentation || view_entry.kind() == DiagramViewKind::General {
                    if let Some(payload) = self.implied_flow_payload_type(&inspection.relationships)
                    {
                        relationships.push(DiagramRelationship {
                            ordinal: inspection.relationships.len() as u32,
                            source: element.occurrence_id.clone(),
                            source_semantic_id: element.semantic_id,
                            kind: DiagramRelationshipKind::FlowPayloadType,
                            target: DiagramRelationshipTarget::Resolved(drawn.endpoint(
                                &element.occurrence_id,
                                payload,
                                &[payload],
                                EndReading::Element,
                            )),
                            provenance: RelationshipProvenance::Implied,
                            source_location: None,
                        });
                    }
                }
            }
        }
        // An include that names its use case is drawn from the use case that owns it.
        if view_entry.kind() == DiagramViewKind::General {
            for element in elements.iter().filter(|element| is_use_case(element.kind)) {
                let includes = all
                    .values()
                    .filter(|entry| entry.owner == Some(element.semantic_id))
                    .filter_map(|entry| self.include_by_reference(entry.identity))
                    .collect::<Vec<_>>();
                for (ordinal, relationship) in includes.into_iter().enumerate() {
                    let RelationshipTarget::Resolved(target) = relationship.target else {
                        continue;
                    };
                    relationships.push(DiagramRelationship {
                        ordinal: ordinal as u32,
                        source: element.occurrence_id.clone(),
                        source_semantic_id: element.semantic_id,
                        kind: DiagramRelationshipKind::IncludeUseCase,
                        target: DiagramRelationshipTarget::Resolved(drawn.endpoint(
                            &element.occurrence_id,
                            target,
                            &relationship.features,
                            EndReading::Feature,
                        )),
                        provenance: relationship.provenance,
                        source_location: relationship.location,
                    });
                }
            }
        }
        relationships.sort_by_cached_key(|relationship| {
            format!(
                "{}#{}:{}",
                relationship.source.stable_key(),
                relationship.kind.name(),
                relationship.ordinal
            )
        });
        let mut edges =
            elements
                .iter()
                .enumerate()
                .filter_map(|(origin, element)| {
                    let owner = element.owner.as_ref()?;
                    let in_use_case = view_entry.kind() == DiagramViewKind::General
                        && all
                            .get(&owner.semantic_id())
                            .is_some_and(|entry| is_use_case(entry.kind));
                    let parameter = in_use_case
                        .then(|| self.case_parameter_edge(element.semantic_id))
                        .flatten();
                    let (source, target) = if parameter.is_some() {
                        (&element.occurrence_id, owner)
                    } else {
                        (owner, &element.occurrence_id)
                    };
                    Some(DiagramEdge {
                        origin: origin as u32,
                        source: source.clone(),
                        source_semantic_id: source.semantic_id(),
                        target: target.clone(),
                        target_semantic_id: target.semantic_id(),
                        kind: if let Some(parameter) = parameter {
                            DiagramEdgeKind::Relationship(parameter.into())
                        } else if in_use_case
                            && self
                                .model
                                .declaration_of(element.semantic_id)
                                .and_then(|id| self.model.storage.declaration_facts(id))
                                .is_some_and(|facts| facts.is_included_use_case)
                        {
                            DiagramEdgeKind::Relationship(INCLUDE_USE_CASE_EDGE.into())
                        } else if matches!(
                            view_entry.kind(),
                            DiagramViewKind::General | DiagramViewKind::Interconnection
                        ) && self.model.declaration_of(element.semantic_id).and_then(
                            |id| self.model.types.usage_is_reference(&self.model.storage, id),
                        ) == Some(true)
                        {
                            DiagramEdgeKind::Relationship("noncomposite-membership".into())
                        } else {
                            DiagramEdgeKind::Containment
                        },
                        provenance: if all.get(&element.semantic_id).and_then(|entry| entry.owner)
                            == Some(owner.semantic_id())
                        {
                            RelationshipProvenance::Authored
                        } else {
                            RelationshipProvenance::Implied
                        },
                        source_location: Some(element.source),
                    })
                })
                .collect::<Vec<_>>();
        // Connections whose edges are already composed from their ends.
        let traced_connections = traceability
            .iter()
            .filter(|edge| edge.is_connection())
            .map(|edge| edge.origin.clone())
            .collect::<BTreeSet<_>>();
        // The first element drawing each occurrence: a traceability edge's origin.
        let mut origin_of = HashMap::<&DiagramOccurrenceIdentity, usize>::new();
        for (index, element) in elements.iter().enumerate() {
            origin_of.entry(&element.occurrence_id).or_insert(index);
        }
        for edge in traceability {
            let Some(&origin) = origin_of.get(&edge.origin) else {
                continue;
            };
            edges.push(DiagramEdge {
                origin: origin as u32,
                source_semantic_id: edge.source.semantic_id(),
                source: edge.source,
                target_semantic_id: edge.target.semantic_id(),
                target: edge.target,
                kind: edge.kind,
                provenance: edge.provenance,
                source_location: Some(edge.location),
            });
        }
        // Each occurrence's outgoing relationships, in relationship order.
        let mut outgoing_of = HashMap::<&DiagramOccurrenceIdentity, Vec<_>>::new();
        for relationship in &relationships {
            outgoing_of
                .entry(&relationship.source)
                .or_default()
                .push(relationship);
        }
        // The successions of a sequence view that name an action's `start` or `done`.
        let mut snapshots = sequence::Snapshots::default();
        let snapshot_end = |relationship: &DiagramRelationship| {
            snapshot_ends.get(&(relationship.source.clone(), relationship.ordinal))
        };
        // A `then` shorthand declares a succession from the source the lowering settled for it (SysML
        // 7.17.4) to the feature it names, or to the node written after it.
        let then_edge = |origin: usize,
                         element: &DiagramElement,
                         outgoing: &[&DiagramRelationship]| {
            let source = self.model.then_source(element.semantic_id)?;
            let DiagramEndpointOccurrence::Resolved(source) =
                drawn.occurrence(&element.occurrence_id, &[source], EndReading::Feature)
            else {
                return None;
            };
            let target = if element.kind == ElementKind::SuccessionAsUsage {
                outgoing
                    .iter()
                    .find(|relationship| relationship.kind == DiagramRelationshipKind::ThenTarget)
                    .and_then(|relationship| resolved_target(&relationship.target))
                    .cloned()?
            } else {
                element.occurrence_id.clone()
            };
            Some(DiagramEdge {
                origin: origin as u32,
                source_semantic_id: source.semantic_id(),
                source,
                target_semantic_id: target.semantic_id(),
                target,
                kind: DiagramEdgeKind::Succession,
                provenance: RelationshipProvenance::Authored,
                source_location: Some(element.source),
            })
        };
        for (origin, element) in elements.iter().enumerate() {
            if traced_connections.contains(&element.occurrence_id) {
                continue;
            }
            let outgoing = outgoing_of
                .get(&element.occurrence_id)
                .map_or(&[][..], Vec::as_slice);
            if view_entry.kind() == DiagramViewKind::General && is_use_case(element.kind) {
                for relationship in outgoing {
                    if relationship.kind != DiagramRelationshipKind::IncludeUseCase {
                        continue;
                    }
                    if let Some(target) = resolved_target(&relationship.target) {
                        edges.push(edge_from_relationships(
                            origin as u32,
                            &element.occurrence_id,
                            target,
                            DiagramEdgeKind::Relationship(INCLUDE_USE_CASE_EDGE.into()),
                            std::slice::from_ref(relationship),
                        ));
                    }
                }
            }
            if matches!(
                view_entry.kind(),
                DiagramViewKind::General | DiagramViewKind::Grid
            ) && !(interconnection_presentation && is_binding_connector(element.kind))
            {
                if let Some((source_kind, target_kind, kind)) =
                    general_binary_relationship(element.kind)
                {
                    // A dependency may have several clients and suppliers
                    // (`dependency from a, b to c`): one line for each pair whose ends are
                    // drawn.
                    let ends = |wanted: DiagramRelationshipKind| {
                        outgoing
                            .iter()
                            .filter(move |relationship| relationship.kind == wanted)
                            .filter_map(|relationship| resolved_target(&relationship.target))
                    };
                    let before = edges.len();
                    for source in ends(source_kind) {
                        for target in ends(target_kind) {
                            edges.push(edge_from_relationships(
                                origin as u32,
                                source,
                                target,
                                DiagramEdgeKind::Relationship(kind.into()),
                                outgoing,
                            ));
                        }
                    }
                    if edges.len() > before {
                        continue;
                    }
                }
            }
            if let Some(edge) = composed_edge(
                origin as u32,
                outgoing,
                DiagramRelationshipKind::TransitionSource,
                DiagramRelationshipKind::TransitionTarget,
                DiagramEdgeKind::Transition,
            ) {
                edges.push(edge);
                continue;
            }
            if let Some(edge) = composed_edge(
                origin as u32,
                outgoing,
                DiagramRelationshipKind::FlowSource,
                DiagramRelationshipKind::FlowTarget,
                DiagramEdgeKind::Flow,
            ) {
                edges.push(edge);
                if view_entry.kind() == DiagramViewKind::Sequence {
                    edges.extend(then_edge(origin, element, outgoing));
                }
                continue;
            }
            // A flow whose ends are features of ports runs between those ports.
            if interconnection_presentation {
                let end = |wanted: DiagramRelationshipKind| {
                    outgoing
                        .iter()
                        .find(|relationship| relationship.kind == wanted)
                        .and_then(|relationship| resolved_target(&relationship.target))
                        .or_else(|| {
                            flow_carriers
                                .iter()
                                .find(|(source, kind, _)| {
                                    *source == element.occurrence_id && *kind == wanted
                                })
                                .map(|(_, _, carrier)| carrier)
                        })
                };
                if let (Some(source), Some(target)) = (
                    end(DiagramRelationshipKind::FlowSource),
                    end(DiagramRelationshipKind::FlowTarget),
                ) {
                    if source != target {
                        edges.push(edge_from_relationships(
                            origin as u32,
                            source,
                            target,
                            DiagramEdgeKind::Flow,
                            outgoing,
                        ));
                        continue;
                    }
                }
            }
            // A `bind a = b.c` usage publishes `bindSource` plus one `memberAccessOperand` for the
            // dotted side. Those are the binding's two ends. Counting only the member-access
            // operand makes a delegation look like an unresolved `connectorEnd`.
            // SysML 8.2.3.13 and 8.2.3.17: a binding connection is a line marked `=`, in an
            // interconnection view between parts or ports and in an action flow view between
            // parameters.
            let action_flow_binding = view_entry.kind() == DiagramViewKind::ActionFlow
                && is_binding_connector(element.kind);
            if (interconnection_presentation || action_flow_binding)
                && is_binding_connector(element.kind)
            {
                let mut ends = outgoing
                    .iter()
                    .filter(|relationship| {
                        matches!(
                            relationship.kind,
                            DiagramRelationshipKind::BindSource
                                | DiagramRelationshipKind::BindTarget
                                | DiagramRelationshipKind::MemberAccessOperand
                        )
                    })
                    .copied()
                    .collect::<Vec<_>>();
                // `relationships` above is sorted by "{source}#{kind_name}:{ordinal}" for
                // deterministic overall output, which reorders these two ends by kind name
                // ("bindTarget" < "memberAccessOperand") whenever the dotted side and the plain
                // side have different kinds -- e.g. `bind inner.nested = boundary;` would then
                // report `boundary` as the source. `ordinal` does not help: it is each
                // relationship's position among the *resolved* facts the authority publishes,
                // which for a dotted chain reflects when member-access resolution finished, not
                // when `left` was lowered relative to `right` -- empirically the plain `right`
                // operand's simple reference can resolve (and so get a lower ordinal) before the
                // dotted `left` operand's chain does. `left` is always textually to the left of
                // `right` in `bind left = right`, though, so sorting by each end's own authored
                // source position -- which does not depend on resolution timing -- recovers the
                // source/target roles reliably regardless of which kind each end ended up as.
                ends.sort_by_key(|relationship| {
                    relationship
                        .source_location
                        .map(|location| (location.document, location.range.start))
                });
                match ends.as_slice() {
                    [first, second] => {
                        match (
                            resolved_target(&first.target),
                            resolved_target(&second.target),
                        ) {
                            (Some(source), Some(target)) => {
                                edges.push(edge_from_relationships(
                                    origin as u32,
                                    source,
                                    target,
                                    if action_flow_binding {
                                        DiagramEdgeKind::Relationship("bind".into())
                                    } else {
                                        DiagramEdgeKind::Connector
                                    },
                                    &ends,
                                ));
                            }
                            _ => {
                                for end in &ends {
                                    if resolved_target(&end.target).is_none() {
                                        reasons
                                            .insert(connector_end_incomplete_reason(&end.target));
                                    }
                                }
                            }
                        }
                    }
                    [] => {}
                    _ => {
                        reasons.insert(DiagramIncompleteReason::RelationshipUnresolved {
                            relationship: DiagramRelationshipKind::ConnectorEnd,
                        });
                    }
                }
            }
            // A `connect a to b` usage publishes its two ends as `connectorEnd` relationships; the
            // dotted `connect a.b to c.d` form publishes them as `memberAccessOperand` on the same
            // connection usage. Compose one Connector edge from whichever pair the usage carries so
            // a connection is an edge, not a peer box. An end that is unresolved, ambiguous, or
            // resolved outside the projection is a typed incomplete reason, never a guessed line.
            {
                // Interconnection notation draws dotted ends and reports their limitations.
                // Binding connectors are composed above from their own ends.
                let dotted_ends = interconnection_presentation
                    && is_connector_edge_element(element.kind)
                    && !is_binding_connector(element.kind);
                let ends = outgoing
                    .iter()
                    .filter(|relationship| {
                        relationship.kind == DiagramRelationshipKind::ConnectorEnd
                            || (dotted_ends
                                && relationship.kind
                                    == DiagramRelationshipKind::MemberAccessOperand)
                    })
                    .copied()
                    .collect::<Vec<_>>();
                match ends.as_slice() {
                    [first, second] => {
                        match (
                            resolved_target(&first.target),
                            resolved_target(&second.target),
                        ) {
                            (Some(source), Some(target)) => {
                                edges.push(edge_from_relationships(
                                    origin as u32,
                                    source,
                                    target,
                                    DiagramEdgeKind::Connector,
                                    &ends,
                                ));
                            }
                            _ if dotted_ends => {
                                for end in &ends {
                                    if resolved_target(&end.target).is_none() {
                                        reasons
                                            .insert(connector_end_incomplete_reason(&end.target));
                                    }
                                }
                            }
                            _ => {}
                        }
                    }
                    // A named end (`connect e ::> a.b to c.d`, `connect e references a.b to ...`)
                    // publishes no `connectorEnd` on the connector: it is its own end feature,
                    // whose ReferenceSubsetting names the related feature (KerML
                    // `Connector::relatedFeature`). Compose the edge from the connector's
                    // published ends, in their order, whether both ends are named or only one.
                    [] | [_] if dotted_ends => {
                        let bare = ends.first().copied();
                        if let Some(edge) = self.named_end_edge(
                            origin as u32,
                            element,
                            bare,
                            &elements,
                            &outgoing_of,
                        ) {
                            edges.push(edge);
                        } else if let Some(bare) = bare {
                            reasons.insert(if resolved_target(&bare.target).is_none() {
                                connector_end_incomplete_reason(&bare.target)
                            } else {
                                DiagramIncompleteReason::RelationshipUnresolved {
                                    relationship: DiagramRelationshipKind::ConnectorEnd,
                                }
                            });
                        } else if let Some(edge) =
                            self.inherited_end_edge(origin as u32, element, &drawn)
                        {
                            edges.push(edge);
                        }
                    }
                    [] => {}
                    _ if dotted_ends => {
                        reasons.insert(DiagramIncompleteReason::RelationshipUnresolved {
                            relationship: DiagramRelationshipKind::ConnectorEnd,
                        });
                    }
                    _ => {}
                }
            }
            {
                let endpoints = outgoing
                    .iter()
                    .filter(|relationship| relationship.kind == DiagramRelationshipKind::Succession)
                    .filter_map(|relationship| resolved_target(&relationship.target))
                    .collect::<Vec<_>>();
                if let [source, target] = endpoints.as_slice() {
                    edges.push(edge_from_relationships(
                        origin as u32,
                        source,
                        target,
                        DiagramEdgeKind::Succession,
                        outgoing,
                    ));
                }
            }
            if matches!(
                view_entry.kind(),
                DiagramViewKind::ActionFlow | DiagramViewKind::Sequence
            ) {
                edges.extend(then_edge(origin, element, outgoing));
            }
            if !snapshot_ends.is_empty() {
                let authored_ends = outgoing
                    .iter()
                    .filter(|relationship| {
                        matches!(
                            relationship.kind,
                            DiagramRelationshipKind::Succession
                                | DiagramRelationshipKind::ThenTarget
                        )
                    })
                    .map(|relationship| {
                        snapshot_end(relationship)
                            .map(sequence::SuccessionEnd::Snapshot)
                            .or_else(|| {
                                resolved_target(&relationship.target)
                                    .map(sequence::SuccessionEnd::Occurrence)
                            })
                    })
                    .collect::<Option<Vec<_>>>()
                    .unwrap_or_default();
                let then_source = self
                    .model
                    .then_source(element.semantic_id)
                    .map(|source| {
                        drawn.occurrence(&element.occurrence_id, &[source], EndReading::Feature)
                    })
                    .and_then(|source| match source {
                        DiagramEndpointOccurrence::Resolved(source) => Some(source),
                        _ => None,
                    });
                let named = match (authored_ends.as_slice(), &then_source) {
                    ([source, target], _) => Some((*source, *target)),
                    ([target], Some(source)) => {
                        Some((sequence::SuccessionEnd::Occurrence(source), *target))
                    }
                    _ => None,
                };
                if let Some((source, target)) = named {
                    let edge = |source: &_, target: &_| {
                        edge_from_relationships(
                            origin as u32,
                            source,
                            target,
                            DiagramEdgeKind::Succession,
                            outgoing,
                        )
                    };
                    edges.extend(snapshots.succession(source, target, edge));
                }
            }
            // Local patch. SysML 7.13.4 and Table 15: a feature value that only names another
            // feature (`in item scene = trigger.scene;`) binds the two, and an action flow view
            // draws that binding as a line marked `=`, like an authored `bind`.
            if view_entry.kind() == DiagramViewKind::ActionFlow {
                if let Some((path, location)) = self.model.bound_feature_value(element.semantic_id)
                {
                    if let DiagramEndpointOccurrence::Resolved(target) =
                        drawn.occurrence(&element.occurrence_id, &path, EndReading::Feature)
                    {
                        if target != element.occurrence_id {
                            edges.push(DiagramEdge {
                                origin: origin as u32,
                                source_semantic_id: element.semantic_id,
                                source: element.occurrence_id.clone(),
                                target_semantic_id: target.semantic_id(),
                                target,
                                kind: DiagramEdgeKind::Relationship("bind".into()),
                                provenance: RelationshipProvenance::Authored,
                                source_location: location.or(Some(element.source)),
                            });
                        }
                    }
                }
            }
            // SysML 8.2.3.6: the General View draws authored subclassification, subsetting,
            // redefinition, and feature typing between two elements it projects. Implied library
            // subsetting (`Parts::parts`, `Items::items`, the kernel chain) stays off the canvas --
            // the typed facts remain on `relationships` for inspectors -- and an end that is
            // unresolved, ambiguous, or outside the view yields no edge rather than a guessed line.
            if matches!(
                view_entry.kind(),
                DiagramViewKind::General | DiagramViewKind::Grid
            ) {
                for relationship in outgoing {
                    if relationship.provenance != RelationshipProvenance::Authored {
                        continue;
                    }
                    let Some(edge_kind) = general_specialization_edge_kind(relationship.kind)
                    else {
                        continue;
                    };
                    let Some(target) = resolved_target(&relationship.target) else {
                        continue;
                    };
                    edges.push(edge_from_relationships(
                        origin as u32,
                        &element.occurrence_id,
                        target,
                        DiagramEdgeKind::Relationship(edge_kind.into()),
                        std::slice::from_ref(relationship),
                    ));
                }
            }
            if let Some(initial) = outgoing
                .iter()
                .find(|relationship| relationship.kind == DiagramRelationshipKind::InitialState)
            {
                if let Some(target) = resolved_target(&initial.target) {
                    edges.push(DiagramEdge {
                        origin: origin as u32,
                        source: element.occurrence_id.clone(),
                        source_semantic_id: element.semantic_id,
                        target: target.clone(),
                        target_semantic_id: target.semantic_id(),
                        kind: DiagramEdgeKind::InitialState,
                        provenance: initial.provenance,
                        source_location: initial.source_location,
                    });
                }
            }
        }
        if interconnection_presentation {
            self.ride_connector_owned_flows(&mut edges, &elements);
        }
        edges.sort_by_cached_key(|edge| {
            format!(
                "{}#{}",
                elements[edge.origin as usize].occurrence_id.stable_key(),
                edge_scene_suffix(&edge.kind)
            )
        });
        // The view's own declaration and every projected element name the documents this view
        // draws from; their recovery or unsupported constructs may have dropped content from it.
        let documents = std::iter::once(view_entry.document())
            .chain(elements.iter().map(|element| element.source.document))
            .collect::<BTreeSet<_>>();
        for document in documents {
            for obstacle in self.model.document_obstacles(document) {
                reasons.insert(match obstacle {
                    crate::PublicationObstacle::ParseRecovery => {
                        DiagramIncompleteReason::ParseRecovery
                    }
                    crate::PublicationObstacle::UnsupportedSyntax => {
                        DiagramIncompleteReason::UnsupportedSyntax {
                            diagnostics: self
                                .model
                                .document_unsupported_constructs(document)
                                .collect(),
                        }
                    }
                    crate::PublicationObstacle::NonConverged => {
                        DiagramIncompleteReason::NonConverged
                    }
                });
            }
        }
        let scene = diagram_scene(
            self,
            view_entry.kind(),
            &projected_roots,
            &elements,
            &relationships,
            &edges,
            &snapshots,
            &all,
            &mut reasons,
        );
        if view_entry.kind() == DiagramViewKind::Geometry
            && !elements.is_empty()
            && element_table.is_none()
            && !textual
        {
            reasons.insert(DiagramIncompleteReason::GeometryFactsUnavailable);
        }
        let port_families = if interconnection_presentation {
            self.interconnection_port_families(&elements, &edges)
        } else {
            Box::default()
        };
        let textual_fragments = textual.then(|| {
            projected_roots
                .iter()
                .filter_map(|root| {
                    let entry = usable_value(self.inspect(*root))?;
                    let source = SourceLocation {
                        range: entry.declaration_range,
                        ..entry.location
                    };
                    let mut queue = VecDeque::from([*root]);
                    let mut excluded = BTreeSet::new();
                    while let Some(owner) = queue.pop_front() {
                        for child in direct_children
                            .get(&owner)
                            .into_iter()
                            .flatten()
                            .filter_map(|id| all.get(id))
                        {
                            if child.location.document != source.document
                                || is_declaration_structure(child.kind)
                            {
                                continue;
                            }
                            let Some(inspection) = usable_value(self.inspect(child.identity))
                            else {
                                continue;
                            };
                            let range = inspection.declaration_range;
                            if range == source.range
                                || range.start < source.range.start
                                || range.end > source.range.end
                            {
                                continue;
                            }
                            if self.diagram_view_selects(&view_entry, child.identity, &mut reasons)
                            {
                                queue.push_back(child.identity);
                            } else {
                                excluded.insert(range);
                            }
                        }
                    }
                    Some(DiagramTextualFragment {
                        source,
                        excluded: excluded.into_iter().collect(),
                    })
                })
                .collect::<Vec<_>>()
                .into_boxed_slice()
        });
        let exposure_groups = match (&rendering, &view_entry) {
            (
                Some(DiagramRendering::Matrix { selection, .. }),
                DiagramProjectedView::Authored(entry),
            ) if selection.axes_by_expose => self
                .view_exposure_groups(entry.semantic_id)
                .into_boxed_slice(),
            // Fork: a Grid View with no rendering puts its first `expose` on the rows of a
            // relationship matrix and its second on the columns.
            (None, DiagramProjectedView::Authored(entry)) if grid => self
                .view_exposure_groups(entry.semantic_id)
                .into_boxed_slice(),
            _ => Box::default(),
        };
        self.model
            .query_outcome(QueryAnswer::Resolved(DiagramViewProjection {
                exposure_groups,
                grid_nested,
                grid_inherited,
                view: view_entry,
                rendering,
                element_table,
                textual_fragments,
                exposed_roots: projected_roots
                    .into_iter()
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
                elements: elements.into_boxed_slice(),
                relationships: relationships.into_boxed_slice(),
                edges: edges.into_boxed_slice(),
                scene,
                incomplete_reasons: reasons.into_iter().collect::<Vec<_>>().into_boxed_slice(),
                port_families,
            }))
    }

    fn diagram_traceability(
        &self,
        view: &DiagramProjectedView,
        ends: &ViewEnds<'_>,
        occurrences: &mut BTreeMap<
            DiagramOccurrenceIdentity,
            (SymbolId, Option<DiagramOccurrenceIdentity>),
        >,
        reasons: &mut BTreeSet<DiagramIncompleteReason>,
    ) -> Vec<TraceabilityEdge> {
        use crate::{
            DerivationEndpoint, SatisfyEndpoint, SatisfyPolarity, VerificationRequirement,
        };
        let mut edges = Vec::new();
        let grid = view.kind() == DiagramViewKind::Grid;
        let derivations = resolved_values(self.derivation_relationships());
        let connections =
            self.diagram_traced_connections(view, ends, &derivations, occurrences, reasons);
        // The matrix asks what a case verifies, and `verifiedRequirement` counts the `verify` of an
        // inherited objective (SysML 8.3.24.3, 8.3.24.4). A General View draws the member where it
        // is declared.
        let inherited_verifications = if grid {
            let cases = occurrences
                .values()
                .map(|(identity, _)| *identity)
                .collect::<BTreeSet<_>>();
            self.model.inherited_verifications_among(&cases)
        } else {
            Vec::new()
        };
        let frames = if grid || view.kind() == DiagramViewKind::General {
            let shown = occurrences
                .values()
                .map(|(identity, _)| *identity)
                .collect::<BTreeSet<_>>();
            let mut frames = self.model.framed_concerns_among(&shown, grid);
            // The matrix asks which concern a requirement addresses, or a case by its objective. A
            // General View draws the
            // specification's `frame-edge` (SysML 8.2.3.21), which ends at a concern usage: a
            // concern the requirement declares itself is a member, in its `frames` compartment.
            frames.retain(|frame| grid || frame.referenced);
            frames
        } else {
            Vec::new()
        };
        let mut add_edge = |identity,
                            source: &[SymbolId],
                            target: &[SymbolId],
                            kind: DiagramEdgeKind,
                            provenance,
                            location| {
            let (mut source, mut target) = (source, target);
            if grid {
                // Fork: a Grid View lists its exposed elements flat, so a feature chain end
                // (`satisfy R by kettle.heater`) has no nested occurrence to land on. When
                // both ends can land, add the chain under the exposed element it starts
                // from: the deepest segment that is an exposed element
                // (`Design::kettle.heater` starts from `kettle`, not from the package).
                let landing = |path: &[SymbolId]| {
                    if occurrences
                        .keys()
                        .any(|occurrence| ends.shows_whole(identity, occurrence, path))
                    {
                        return Some(None);
                    }
                    (0..path.len().saturating_sub(1)).rev().find_map(|index| {
                        occurrences
                            .iter()
                            .find(|(occurrence, (_, owner))| {
                                owner.is_none()
                                    && occurrence.semantic_path.as_ref() == [path[index]]
                            })
                            .map(|(occurrence, _)| Some((index, occurrence.clone())))
                    })
                };
                if let (Some(source_landing), Some(target_landing)) =
                    (landing(source), landing(target))
                {
                    for (path, landing) in
                        [(&mut source, source_landing), (&mut target, target_landing)]
                    {
                        let Some((start, mut parent)) = landing else {
                            continue;
                        };
                        let full: &[SymbolId] = path;
                        *path = &full[start..];
                        for segment in &full[start + 1..] {
                            let Some(token) = self.symbol_token(*segment) else {
                                break;
                            };
                            let child = parent.child(*segment, token.as_str());
                            occurrences
                                .entry(child.clone())
                                .or_insert((*segment, Some(parent.clone())));
                            parent = child;
                        }
                    }
                }
            }
            let mut origins = occurrences
                .keys()
                .filter(|occurrence| occurrence.semantic_id() == identity)
                .cloned()
                .collect::<Vec<_>>();
            let declared_in_source = || {
                self.model
                    .declaration_of(identity)
                    .and_then(|declaration| self.model.storage.declaration(declaration)?.owner)
                    .and_then(|owner| self.model.symbol_id(owner))
                    .is_some_and(|owner| source == [owner])
            };
            if kind.is_frame() || (kind.is_satisfy() && declared_in_source()) {
                // A requirement typed by the one that declares the frame shows it too, as an
                // inherited member; the edge belongs to the declaring one alone. So does that of
                // a satisfy without `by`, whose verdict is about the element it is written in.
                origins.retain(|origin| match origin.semantic_path.as_ref() {
                    [.., owner, _] => source.last() == Some(owner),
                    _ => true,
                });
            }
            if origins.is_empty() {
                origins.extend(self.diagram_root_occurrence(identity));
            }
            for origin in origins {
                let [source, target] = [source, target].map(|path| {
                    let path = ends.features(path);
                    ends.occurrence_among(
                        &origin,
                        occurrences
                            .keys()
                            .filter(|occurrence| occurrence.semantic_path.len() >= path.len()),
                        path,
                        EndReading::Feature,
                    )
                });
                use DiagramEndpointOccurrence as Endpoint;
                // A framed concern is a member of its requirement, not an element of the view: a
                // filter that keeps the requirement and the concern keeps what relates them.
                if matches!(source, Endpoint::OutsideProjection)
                    || matches!(target, Endpoint::OutsideProjection)
                    || !(kind.is_frame() || self.diagram_view_selects(view, identity, reasons))
                {
                    continue;
                }
                match (source, target) {
                    (Endpoint::Resolved(source), Endpoint::Resolved(target)) => {
                        edges.push(TraceabilityEdge {
                            origin,
                            source,
                            target,
                            kind: kind.clone(),
                            provenance,
                            location,
                        });
                    }
                    (source, target) => {
                        use DiagramRelationshipKind as R;
                        let roles = match kind {
                            DiagramEdgeKind::Traceability(
                                DiagramTraceabilityKind::Satisfy
                                | DiagramTraceabilityKind::NotSatisfy,
                            ) => [R::SatisfyTarget, R::SatisfySource],
                            DiagramEdgeKind::Traceability(DiagramTraceabilityKind::Verify) => {
                                [R::VerifyRequirementTarget; 2]
                            }
                            _ => [R::ConnectorEnd; 2],
                        };
                        for (endpoint, relationship) in [source, target].iter().zip(roles) {
                            if matches!(endpoint, Endpoint::Ambiguous(_)) {
                                reasons.insert(DiagramIncompleteReason::RelationshipAmbiguous {
                                    relationship,
                                });
                            }
                        }
                    }
                }
            }
        };

        fn satisfy_path(endpoint: &SatisfyEndpoint) -> Option<&[SymbolId]> {
            match endpoint {
                SatisfyEndpoint::Resolved(symbol) => Some(std::slice::from_ref(symbol)),
                SatisfyEndpoint::FeatureChain { path, .. } => Some(path),
                _ => None,
            }
        }
        for fact in resolved_values(self.satisfy_relationships()).iter() {
            if let (Some(source), Some(target)) = (
                satisfy_path(&fact.satisfying_element),
                satisfy_path(&fact.requirement),
            ) {
                let kind = match fact.polarity {
                    SatisfyPolarity::Satisfied => DiagramTraceabilityKind::Satisfy,
                    SatisfyPolarity::NotSatisfied => DiagramTraceabilityKind::NotSatisfy,
                };
                add_edge(
                    fact.identity,
                    source,
                    target,
                    DiagramEdgeKind::Traceability(kind),
                    fact.provenance,
                    fact.location,
                );
            }
        }
        for fact in resolved_values(self.requirement_verifications()).iter() {
            if let VerificationRequirement::Resolved(requirement) = &fact.requirement {
                add_edge(
                    fact.identity,
                    std::slice::from_ref(&fact.verification_case),
                    std::slice::from_ref(requirement),
                    DiagramEdgeKind::Traceability(DiagramTraceabilityKind::Verify),
                    fact.provenance,
                    fact.location,
                );
            }
        }
        for verification in &inherited_verifications {
            add_edge(
                verification.identity,
                std::slice::from_ref(&verification.verification_case),
                std::slice::from_ref(&verification.requirement),
                DiagramEdgeKind::Traceability(DiagramTraceabilityKind::Verify),
                RelationshipProvenance::Implied,
                verification.location,
            );
        }
        for frame in &frames {
            add_edge(
                frame.identity,
                std::slice::from_ref(&frame.requirement),
                std::slice::from_ref(&frame.concern),
                DiagramEdgeKind::Relationship(FRAME_EDGE.into()),
                frame.provenance,
                frame.location,
            );
        }
        fn derivation_path(endpoint: &DerivationEndpoint) -> Option<&[SymbolId]> {
            match endpoint {
                DerivationEndpoint::Resolved(symbol) => Some(std::slice::from_ref(symbol)),
                DerivationEndpoint::FeatureChain { path, .. } => Some(path),
                _ => None,
            }
        }
        for fact in derivations.iter() {
            let [original] = fact.original.as_ref() else {
                continue;
            };
            let Some(source) = derivation_path(original) else {
                continue;
            };
            for target in fact.derived.iter().filter_map(derivation_path) {
                add_edge(
                    fact.identity,
                    source,
                    target,
                    DiagramEdgeKind::Traceability(DiagramTraceabilityKind::Derivation),
                    fact.provenance,
                    fact.location,
                );
            }
        }
        for (connector, ends) in &connections {
            let mut connect = |source: &[SymbolId], target: &[SymbolId], kind| {
                add_edge(
                    connector.identity,
                    source,
                    target,
                    kind,
                    RelationshipProvenance::Authored,
                    connector.location,
                );
            };
            if grid {
                // A matrix relates each pair of its ends, without a direction.
                for (index, source) in ends.iter().enumerate() {
                    for target in &ends[index + 1..] {
                        connect(
                            source,
                            target,
                            DiagramEdgeKind::Relationship("connection".into()),
                        );
                    }
                }
            } else if let ([source, target], 2) = (ends.as_slice(), connector.ends.len()) {
                connect(source, target, DiagramEdgeKind::Connector);
            } else if connector.ends.len() > 2 {
                // SysML 8.2.3.13 `n-ary-connection`: a dot with a segment to each end.
                for end in ends {
                    connect(
                        &[connector.identity],
                        end,
                        DiagramEdgeKind::Relationship(
                            DiagramRelationshipKind::ConnectorEnd.name().into(),
                        ),
                    );
                }
            }
        }

        for edge in &edges {
            occurrences
                .entry(edge.origin.clone())
                .or_insert_with(|| (edge.origin.semantic_id(), None));
        }
        edges
    }

    /// Fork: the connection usages whose edges [`Self::diagram_traceability`] composes, each with
    /// the resolved paths of its ends in authored order.
    ///
    /// A prefix keyword (`#conflict connection connect (a, b, c)`) says that the author means a
    /// relationship between the ends, to read like a dependency: a view shows it when it shows
    /// the ends, wherever the connection is declared. A plain connection is not in a matrix, and
    /// a General View composes one here only if it is exposed and has more than two ends. An
    /// interface joins ports, and a derivation has its own edges, from the original requirement
    /// to each derived one.
    fn diagram_traced_connections(
        &self,
        view: &DiagramProjectedView,
        ends: &ViewEnds<'_>,
        derivations: &[crate::DerivationRelationship],
        occurrences: &mut BTreeMap<
            DiagramOccurrenceIdentity,
            (SymbolId, Option<DiagramOccurrenceIdentity>),
        >,
        reasons: &mut BTreeSet<DiagramIncompleteReason>,
    ) -> Vec<(crate::PublishedConnector, Vec<Vec<SymbolId>>)> {
        let grid = view.kind() == DiagramViewKind::Grid;
        let derivations = derivations
            .iter()
            .map(|fact| fact.identity)
            .collect::<BTreeSet<_>>();
        let shown = occurrences
            .values()
            .map(|(identity, _)| *identity)
            .collect::<BTreeSet<_>>();
        let mut connections = Vec::new();
        for connector in self.model.all_connectors() {
            let present = shown.contains(&connector.identity);
            if connector.kind != crate::connection_query::ConnectorKind::Connection
                || derivations.contains(&connector.identity)
            {
                continue;
            }
            let tagged = resolved_values(self.metadata_annotations(connector.identity))
                .iter()
                .any(|annotation| annotation.form == crate::MetadataAnnotationForm::PrefixKeyword);
            let n_ary = connector.ends.len() > 2;
            if !tagged && (grid || !present || !n_ary) {
                continue;
            }
            let paths = connector
                .ends
                .iter()
                .filter_map(|end| ends.path(&end.endpoint))
                .collect::<Vec<_>>();
            if n_ary && !grid && !present {
                // The dot is an element of its own, so it joins the view as soon as two of the
                // ends it relates are in it.
                let ends_shown = paths
                    .iter()
                    .filter(|path| {
                        occurrences.keys().any(|occurrence| {
                            ends.shows_whole(connector.identity, occurrence, path)
                        })
                    })
                    .count();
                if ends_shown < 2 || !self.diagram_view_selects(view, connector.identity, reasons) {
                    continue;
                }
                let Some(root) = self.diagram_root_occurrence(connector.identity) else {
                    continue;
                };
                occurrences.insert(root, (connector.identity, None));
            }
            connections.push((connector, paths));
        }
        connections
    }

    fn diagram_satisfaction(&self, satisfy: SymbolId) -> Option<DiagramSatisfaction> {
        let satisfaction = self.model.satisfaction_of(satisfy)?;
        let negated = self
            .model
            .declaration_of(satisfy)
            .and_then(|declaration| self.model.storage.declaration_facts(declaration))
            .is_some_and(|facts| facts.negated == Some(true));
        Some(DiagramSatisfaction {
            verdict: satisfaction.verdict,
            claim_holds: satisfaction.claim_holds(negated),
            reasons: satisfaction.reasons().into_boxed_slice(),
        })
    }

    fn diagram_rendering(
        &self,
        view: SymbolId,
        view_kind: DiagramViewKind,
    ) -> Option<DiagramRendering> {
        let target = match self.view_rendering(view).answer {
            QueryAnswer::Resolved(rendering) => rendering?.referenced_rendering,
            QueryAnswer::Ambiguous(_) => return Some(DiagramRendering::Ambiguous),
            _ => return Some(DiagramRendering::Unresolved),
        };
        let ancestors = resolved_values(
            self.all_supertypes(target, crate::SpecializationScope::FeatureSpecialization),
        );
        let kinds = resolved_values(self.search_elements(ElementSearch {
            kind: ElementKind::RenderingUsage,
            source: ElementSource::StandardLibrary,
        }))
        .iter()
        .filter(|entry| ancestors.contains(&entry.identity))
        .filter_map(|entry| match self.qualified_name(entry.identity)? {
            "Views::asElementTable" => Some(DiagramRenderingKind::ElementTable),
            "Views::asInterconnectionDiagram" => Some(DiagramRenderingKind::InterconnectionDiagram),
            "Views::asTreeDiagram" => Some(DiagramRenderingKind::TreeDiagram),
            "Views::asTextualNotation" => Some(DiagramRenderingKind::TextualNotation),
            _ => None,
        })
        .collect::<BTreeSet<_>>();
        let library_renderings = resolved_values(self.search_elements(ElementSearch {
            kind: ElementKind::RenderingUsage,
            source: ElementSource::Library,
        }));
        let matrix_choices = library_renderings
            .iter()
            .filter(|entry| ancestors.contains(&entry.identity))
            .filter_map(|entry| {
                self.qualified_name(entry.identity)?
                    .strip_prefix("Spec42ViewRenderings::")
            })
            .collect::<BTreeSet<_>>();
        if matrix_choices.contains("asRelationshipMatrix") {
            if !kinds.is_empty() {
                return Some(DiagramRendering::Ambiguous);
            }
            return Some(matrix_rendering(target, view_kind, &matrix_choices));
        }
        let kind = kinds.first().copied();
        Some(match (view_kind, kind) {
            _ if kinds.len() > 1 => DiagramRendering::Ambiguous,
            (_, Some(DiagramRenderingKind::ElementTable)) => DiagramRendering::Supported {
                target,
                kind: DiagramRenderingKind::ElementTable,
            },
            (_, Some(DiagramRenderingKind::TextualNotation)) => DiagramRendering::Supported {
                target,
                kind: DiagramRenderingKind::TextualNotation,
            },
            (DiagramViewKind::General, Some(DiagramRenderingKind::TreeDiagram)) => {
                DiagramRendering::Supported {
                    target,
                    kind: DiagramRenderingKind::TreeDiagram,
                }
            }
            (
                DiagramViewKind::Interconnection | DiagramViewKind::General,
                Some(DiagramRenderingKind::InterconnectionDiagram),
            ) => DiagramRendering::Supported {
                target,
                kind: DiagramRenderingKind::InterconnectionDiagram,
            },
            _ => DiagramRendering::Unsupported { target, kind },
        })
    }

    /// How the tree diagram that `view` renders as draws its boxes, or `None` when the view has
    /// another rendering or none, or does not declare [`SHOW_COMPARTMENTS`]: `asTreeDiagram` alone
    /// says nothing of an arrangement, and such a view is drawn as any other of its kind.
    pub fn view_tree_rendering(&self, view: SymbolId) -> Option<TreeRendering> {
        let Some(DiagramRendering::Supported {
            kind: DiagramRenderingKind::TreeDiagram,
            ..
        }) = self.diagram_rendering(view, DiagramViewKind::General)
        else {
            return None;
        };
        let QueryAnswer::Resolved(Some(rendering)) = self.view_rendering(view).answer else {
            return None;
        };
        // What the view says in its own `render` counts before what the named rendering says.
        let member = rendering
            .owned_body_members
            .iter()
            .chain(&rendering.body_members)
            .find(|member| self.symbol_name(**member) == Some(SHOW_COMPARTMENTS))?;
        let hidden = matches!(
            self.evaluate(*member).answer,
            QueryAnswer::Resolved(crate::ElementEvaluation {
                state: EvaluationState::Literal(EvaluatedScalar::Boolean(false))
                    | EvaluationState::Evaluated(EvaluatedScalar::Boolean(false)),
                ..
            })
        );
        Some(TreeRendering {
            compartments: !hidden,
        })
    }

    fn diagram_element_table(
        &self,
        view: SymbolId,
        target: SymbolId,
        exposed: &BTreeSet<SymbolId>,
        entries: &BTreeMap<SymbolId, SymbolEntry>,
        children: &BTreeMap<SymbolId, Vec<SymbolId>>,
        reasons: &mut BTreeSet<DiagramIncompleteReason>,
    ) -> DiagramElementTable {
        let owned_rendering = match self.view_rendering(view).answer {
            QueryAnswer::Resolved(Some(rendering)) => rendering.owned_rendering,
            _ => target,
        };
        let mut declared_columns = Vec::new();
        let mut column_exposures = Vec::new();
        for column in self.table_column_views(owned_rendering, target) {
            let entry = column.entry;
            let exposes = children
                .get(&entry.identity)
                .into_iter()
                .flatten()
                .any(|child| {
                    entries
                        .get(child)
                        .is_some_and(|child| child.kind == ElementKind::Expose)
                });
            let exposure =
                exposes.then(|| match self.view_exposed_elements(entry.identity).answer {
                    QueryAnswer::Resolved(exposed) => {
                        reasons.extend(exposed.obstacles.iter().map(diagram_exposure_reason));
                        exposed.elements.iter().copied().collect::<BTreeSet<_>>()
                    }
                    _ => {
                        reasons.insert(DiagramIncompleteReason::ViewFilterUnsupported);
                        BTreeSet::new()
                    }
                });
            declared_columns.push(DiagramTableColumn::View {
                view: entry.identity,
                name: column.title,
            });
            column_exposures.push((entry.identity, exposure));
        }

        let column_features = column_exposures
            .iter()
            .filter_map(|(_, exposure)| exposure.as_ref())
            .flatten()
            .copied()
            .collect::<BTreeSet<_>>();
        let docs = self.table_docs(exposed, entries, &column_features);
        let connects = self.connected_elements(exposed);
        let mut columns = vec![DiagramTableColumn::Identifier, DiagramTableColumn::Name];
        if !connects.is_empty() {
            columns.push(DiagramTableColumn::Connects);
        }
        if docs.is_some() {
            columns.push(DiagramTableColumn::Documentation);
        }
        columns.extend(declared_columns);

        let rows = exposed
            .iter()
            .filter_map(|element| {
                let entry = entries.get(element)?;
                let QueryAnswer::Resolved(inspection) = self.inspect(*element).answer else {
                    return None;
                };
                let mut cells = vec![inspection.short_name.clone(), inspection.name.clone()];
                if !connects.is_empty() {
                    cells.push(connects.get(element).cloned());
                }
                if let Some(docs) = &docs {
                    cells.push(docs.get(element).map(|doc| doc.as_str().into()));
                }
                let mut cell_features = BTreeMap::new();
                if !column_exposures.is_empty() {
                    let members = resolved_values(self.effective_features(*element));
                    let candidates = members
                        .iter()
                        .map(|member| member.identity)
                        .chain(children.get(element).into_iter().flatten().copied())
                        .collect::<BTreeSet<_>>();
                    for (column, exposure) in &column_exposures {
                        let cell = match exposure {
                            Some(exposed) => {
                                self.exposing_column_cell(*element, &candidates, exposed, entries)
                            }
                            None => {
                                let selected = candidates
                                    .iter()
                                    .filter(|candidate| {
                                        self.diagram_candidate_selected(
                                            *column,
                                            **candidate,
                                            reasons,
                                        )
                                    })
                                    .copied()
                                    .collect::<Vec<_>>();
                                self.filtering_column_cell(*element, &selected)
                            }
                        };
                        if let Some(feature) = cell.feature {
                            cell_features.insert(cells.len(), feature);
                        }
                        cells.push(cell.text);
                    }
                }
                Some(DiagramTableRow {
                    element: *element,
                    source: entry.location,
                    cells: cells.into_boxed_slice(),
                    cell_features,
                })
            })
            .collect::<Vec<_>>();
        // In the order the model declares them, as a reader lists requirements.
        let mut rows = rows;
        rows.sort_by(|left, right| self.model.location_order(&left.source, &right.source));
        DiagramElementTable {
            columns: columns.into_boxed_slice(),
            rows: rows.into_boxed_slice(),
        }
    }

    /// The column views a rendering of a table has: those written in the view's own `render`
    /// first, then those of the rendering it names, each in declared order (SysML 9.2.19.2.1).
    fn table_column_views(&self, owned: SymbolId, target: SymbolId) -> Vec<TableColumnView> {
        let column_anchor = resolved_values(self.search_elements(ElementSearch {
            kind: ElementKind::ViewUsage,
            source: ElementSource::StandardLibrary,
        }))
        .iter()
        .find(|entry| {
            self.qualified_name(entry.identity) == Some("Views::asElementTable::columnView")
        })
        .map(|entry| entry.identity);
        let Some(anchor) = column_anchor else {
            return Vec::new();
        };
        let mut seen = BTreeSet::new();
        let mut columns = Vec::<TableColumnView>::new();
        for owner in [owned, target] {
            for entry in resolved_values(self.effective_features(owner)) {
                if entry.kind != ElementKind::ViewUsage
                    || entry.identity == anchor
                    || !seen.insert(entry.identity)
                    || !resolved_values(self.all_supertypes(
                        entry.identity,
                        crate::SpecializationScope::FeatureSpecialization,
                    ))
                    .contains(&anchor)
                {
                    continue;
                }
                let title = entry
                    .name
                    .clone()
                    .unwrap_or_else(|| format!("Column {}", columns.len() + 1).into_boxed_str());
                columns.push(TableColumnView { entry, title });
            }
        }
        columns
    }

    /// What the `Doc` column, which a table has without a declaration, shows for each of `exposed`
    /// beside declared columns that expose `column_features`: every `doc` that none of those columns
    /// shows in the same row. `None` where the table has no such column.
    fn table_docs(
        &self,
        exposed: &BTreeSet<SymbolId>,
        entries: &BTreeMap<SymbolId, SymbolEntry>,
        column_features: &BTreeSet<SymbolId>,
    ) -> Option<BTreeMap<SymbolId, String>> {
        let doc_features = column_features
            .iter()
            .copied()
            .filter(|feature| self.reflects_text(*feature))
            .collect::<Vec<_>>();
        let docs = exposed
            .iter()
            .filter_map(|element| {
                let entry = entries.get(element)?;
                let own = if entry.kind.conforms_to(ElementKind::RequirementUsage) {
                    self.requirement_text(*element)
                } else {
                    self.own_documentation(*element).join("\n")
                };
                // A case says what it is for in its objective, so that `doc` stands in for one of
                // its own.
                let (doc, is_shown) = if own.is_empty() && is_case(entry.kind) {
                    let (objective, doc) = self.case_objective_text(*element)?;
                    let is_shown = self.exposed_as(objective, column_features).is_some();
                    (doc, is_shown)
                } else {
                    let is_shown = doc_features
                        .iter()
                        .any(|feature| self.reflected_text(*element, *feature).is_some());
                    (own, is_shown)
                };
                (!doc.is_empty() && !is_shown).then_some((*element, doc))
            })
            .collect::<BTreeMap<_, _>>();
        // The column is also there for requirements, whose `doc` is their content: an empty cell is
        // a requirement without one, unless a declared column says so.
        let has_requirements = exposed.iter().any(|id| {
            entries
                .get(id)
                .is_some_and(|entry| is_table_requirement(entry.kind))
        });
        (!docs.is_empty() || (has_requirements && doc_features.is_empty())).then_some(docs)
    }

    /// The elements each connection or interface usage in `exposed` joins, by name and in
    /// authored order: `fastBoiling, childSafety, lowPrice`. A feature chain is its authored path.
    fn connected_elements(&self, exposed: &BTreeSet<SymbolId>) -> BTreeMap<SymbolId, Box<str>> {
        use crate::connection_query::ConnectorEndpoint;
        self.model
            .all_connectors()
            .iter()
            .filter(|connector| exposed.contains(&connector.identity))
            .filter_map(|connector| {
                let names = connector
                    .ends
                    .iter()
                    .filter_map(|end| match &end.endpoint {
                        ConnectorEndpoint::Feature(RelationshipTarget::Resolved(target)) => {
                            Some(self.symbol_name(*target).unwrap_or("(unnamed)").to_owned())
                        }
                        ConnectorEndpoint::Feature(_) => Some("(unresolved)".to_owned()),
                        ConnectorEndpoint::FeatureChain { authored, .. } => {
                            Some(authored.replace("::", "."))
                        }
                        ConnectorEndpoint::Unconnected => None,
                    })
                    .collect::<Vec<_>>();
                (!names.is_empty()).then(|| (connector.identity, names.join(", ").into()))
            })
            .collect()
    }

    /// The text of a requirement usage: "derived from the bodies of the documentation of the
    /// RequirementUsage" (8.3.21.9). One that documents nothing itself reads as its definition
    /// does: `requirement endurance : EnduranceReq;`.
    fn requirement_text(&self, usage: SymbolId) -> String {
        let own = self.own_documentation(usage).join("\n");
        if !own.is_empty() {
            return own;
        }
        resolved_values(self.direct_types(usage))
            .iter()
            .map(|typing| self.own_documentation(typing.symbol).join("\n"))
            .filter(|text| !text.is_empty())
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// The objective that `case` declares or inherits from the model, with its text. The one every
    /// case has from the library documents the library, not the case.
    fn case_objective_text(&self, case: SymbolId) -> Option<(SymbolId, String)> {
        resolved_values(self.effective_features(case))
            .iter()
            .map(|feature| feature.identity)
            .filter(|feature| self.is_objective(*feature) && !self.is_library_element(*feature))
            .map(|objective| (objective, self.requirement_text(objective)))
            .find(|(_, text)| !text.is_empty())
    }

    fn is_library_element(&self, symbol: SymbolId) -> bool {
        self.model
            .declaration_of(symbol)
            .is_some_and(|declaration| self.model.is_standard_library(declaration))
    }

    /// The value of `feature` for the row element `row`: its evaluation in that
    /// element's context where the element inherits the feature's expression, else the feature's
    /// own evaluation. `None` where neither settles on a value.
    fn table_cell_value(&self, row: SymbolId, feature: SymbolId) -> Option<crate::EvaluatedScalar> {
        let contextual = self
            .model
            .contextual_evaluations_for_projection(row)
            .iter()
            .filter(|evaluation| {
                [
                    evaluation.element,
                    evaluation.authored_element,
                    evaluation.effective_element,
                ]
                .contains(&feature)
            })
            .find_map(|evaluation| match &evaluation.outcome {
                crate::ContextualEvaluationOutcome::Resolved(
                    crate::EvaluationState::Evaluated(value),
                ) => Some(value.clone()),
                _ => None,
            });
        contextual.or_else(|| match self.evaluate(feature).answer {
            QueryAnswer::Resolved(evaluation) => match evaluation.state {
                // Written or computed alike: the cell shows the value either way.
                crate::EvaluationState::Literal(value)
                | crate::EvaluationState::Evaluated(value) => Some(value),
                _ => None,
            },
            _ => None,
        })
    }

    /// The port families of an interconnection view's connector edges; see [`DiagramPortFamily`].
    fn interconnection_port_families(
        &self,
        elements: &[DiagramElement],
        edges: &[DiagramEdge],
    ) -> Box<[DiagramPortFamily]> {
        // Port definitions a family may be named by: everything but the standard library, whose
        // `Ports::Port` every port definition specializes.
        let port_definitions: BTreeSet<SymbolId> = [
            ElementSource::Workspace,
            ElementSource::Library,
            ElementSource::External,
        ]
        .into_iter()
        .flat_map(|source| {
            resolved_values(self.search_elements(ElementSearch {
                kind: ElementKind::PortDefinition,
                source,
            }))
            .into_vec()
        })
        .map(|entry| entry.identity)
        .collect();
        let mut generals_cache: BTreeMap<SymbolId, BTreeSet<SymbolId>> = BTreeMap::new();
        let mut generals = |symbol: SymbolId| -> BTreeSet<SymbolId> {
            generals_cache
                .entry(symbol)
                .or_insert_with(|| {
                    std::iter::once(symbol)
                        .chain(
                            resolved_values(self.all_supertypes(
                                symbol,
                                crate::SpecializationScope::Subclassification,
                            ))
                            .iter()
                            .copied(),
                        )
                        .filter(|candidate| port_definitions.contains(candidate))
                        .collect()
                })
                .clone()
        };
        let by_occurrence: BTreeMap<&DiagramOccurrenceIdentity, &DiagramElement> = elements
            .iter()
            .map(|element| (&element.occurrence_id, element))
            .collect();
        // The port definitions each end of a connector element specializes, or `None` when an end
        // is not a port with resolved typing.
        let mut ends: BTreeMap<u32, Option<Vec<BTreeSet<SymbolId>>>> = BTreeMap::new();
        for edge in edges {
            if edge.kind != DiagramEdgeKind::Connector {
                continue;
            }
            let entry = ends.entry(edge.origin).or_insert_with(|| Some(Vec::new()));
            for occurrence in [&edge.source, &edge.target] {
                let end = by_occurrence.get(occurrence).and_then(|element| {
                    match (&element.kind, &element.typing) {
                        (ElementKind::PortUsage, DiagramElementTyping::Resolved(types))
                            if !types.is_empty() =>
                        {
                            Some(types.iter().flat_map(|ty| generals(*ty)).collect())
                        }
                        _ => None,
                    }
                });
                match (entry.as_mut(), end) {
                    (Some(collected), Some(end)) => collected.push(end),
                    _ => *entry = None,
                }
            }
        }
        // Each connector's most specific common port types.
        let mut connector_types: BTreeMap<u32, BTreeSet<SymbolId>> = BTreeMap::new();
        for (origin, collected) in ends {
            let Some(collected) = collected else { continue };
            let Some((first, rest)) = collected.split_first() else {
                continue;
            };
            let common: BTreeSet<SymbolId> = first
                .iter()
                .copied()
                .filter(|ty| rest.iter().all(|end| end.contains(ty)))
                .collect();
            let specific: BTreeSet<SymbolId> = common
                .iter()
                .copied()
                .filter(|general| {
                    !common
                        .iter()
                        .any(|other| other != general && generals(*other).contains(general))
                })
                .collect();
            if !specific.is_empty() {
                connector_types.insert(origin, specific);
            }
        }
        // Families: connector port types joined by a shared connector or by specialization.
        let types: Vec<SymbolId> = connector_types
            .values()
            .flatten()
            .copied()
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        let index: BTreeMap<SymbolId, usize> =
            types.iter().enumerate().map(|(i, ty)| (*ty, i)).collect();
        let mut parent: Vec<usize> = (0..types.len()).collect();
        fn find(parent: &mut [usize], mut node: usize) -> usize {
            while parent[node] != node {
                parent[node] = parent[parent[node]];
                node = parent[node];
            }
            node
        }
        let union = |parent: &mut Vec<usize>, a: usize, b: usize| {
            let (a, b) = (find(parent, a), find(parent, b));
            if a != b {
                parent[a.max(b)] = a.min(b);
            }
        };
        for set in connector_types.values() {
            let mut members = set.iter().map(|ty| index[ty]);
            if let Some(first) = members.next() {
                for other in members {
                    union(&mut parent, first, other);
                }
            }
        }
        for (i, specific) in types.iter().enumerate() {
            for (j, general) in types.iter().enumerate() {
                if i != j && generals(*specific).contains(general) {
                    union(&mut parent, i, j);
                }
            }
        }
        let name = |symbol: SymbolId| self.qualified_name(symbol).unwrap_or_default().to_owned();
        let mut families: BTreeMap<usize, (BTreeSet<SymbolId>, Vec<&DiagramOccurrenceIdentity>)> =
            BTreeMap::new();
        for (origin, set) in &connector_types {
            let root = find(&mut parent, index[set.iter().next().expect("non-empty")]);
            let family = families.entry(root).or_default();
            family.0.extend(set.iter().copied());
            family.1.push(&elements[*origin as usize].occurrence_id);
        }
        let mut families: Vec<DiagramPortFamily> = families
            .into_values()
            .map(|(members, mut connectors)| {
                let mut types: Vec<SymbolId> = members.iter().copied().collect();
                types.sort_by_cached_key(|ty| (name(*ty), *ty));
                let general: Vec<SymbolId> = types
                    .iter()
                    .copied()
                    .filter(|candidate| {
                        !types
                            .iter()
                            .any(|other| other != candidate && generals(*candidate).contains(other))
                    })
                    .collect();
                connectors.sort();
                connectors.dedup();
                DiagramPortFamily {
                    general: general.into_boxed_slice(),
                    types: types.into_boxed_slice(),
                    connectors: connectors.into_iter().cloned().collect(),
                }
            })
            .collect();
        families.sort_by_cached_key(|family| {
            family
                .general
                .iter()
                .map(|ty| name(*ty))
                .collect::<Vec<_>>()
        });
        families.into_boxed_slice()
    }

    /// Whether `view` selects `candidate`. A default view has no filter, so it selects every
    /// candidate, as an authored view without filter conditions does.
    fn diagram_view_selects(
        &self,
        view: &DiagramProjectedView,
        candidate: SymbolId,
        reasons: &mut BTreeSet<DiagramIncompleteReason>,
    ) -> bool {
        match view {
            DiagramProjectedView::Authored(entry) => {
                self.diagram_candidate_selected(entry.semantic_id, candidate, reasons)
            }
            DiagramProjectedView::Default(_) => true,
        }
    }

    fn diagram_candidate_selected(
        &self,
        view: SymbolId,
        candidate: SymbolId,
        reasons: &mut BTreeSet<DiagramIncompleteReason>,
    ) -> bool {
        match self.view_selection(view, candidate).answer {
            QueryAnswer::Resolved(selection) => match selection.outcome {
                ViewSelectionOutcome::Included => true,
                ViewSelectionOutcome::Excluded => false,
                ViewSelectionOutcome::Indeterminate(obstacles) => {
                    for obstacle in obstacles.iter() {
                        reasons.insert(match obstacle {
                            ViewSelectionObstacle::UnresolvedPredicate => {
                                DiagramIncompleteReason::ViewFilterUnresolved
                            }
                            ViewSelectionObstacle::AmbiguousPredicate(_) => {
                                DiagramIncompleteReason::ViewFilterAmbiguous
                            }
                            ViewSelectionObstacle::UnsupportedPredicate => {
                                DiagramIncompleteReason::ViewFilterUnsupported
                            }
                        });
                    }
                    false
                }
            },
            QueryAnswer::Ambiguous(_) => {
                reasons.insert(DiagramIncompleteReason::ViewFilterAmbiguous);
                false
            }
            QueryAnswer::Unresolved => {
                reasons.insert(DiagramIncompleteReason::ViewFilterUnresolved);
                false
            }
            QueryAnswer::Unsupported | QueryAnswer::Recovery | QueryAnswer::Incomplete => {
                reasons.insert(DiagramIncompleteReason::ViewFilterUnsupported);
                false
            }
        }
    }

    fn diagram_entries(&self) -> BTreeMap<SymbolId, SymbolEntry> {
        let mut entries = BTreeMap::new();
        for source in [
            ElementSource::Workspace,
            ElementSource::StandardLibrary,
            ElementSource::Library,
            ElementSource::External,
        ] {
            entries.extend(self.diagram_entries_for(source));
        }
        entries
    }

    /// The features outside the workspace that successions and transitions among `members`
    /// begin or end at: the resolved ends of each, the feature a `then` names, and the source the
    /// lowering settled for a `then`.
    fn library_succession_ends(
        &self,
        members: &[SymbolEntry],
        workspace: &BTreeSet<SymbolId>,
    ) -> BTreeSet<SymbolId> {
        let mut ends = BTreeSet::new();
        for member in members
            .iter()
            .filter(|member| workspace.contains(&member.identity))
        {
            ends.extend(self.model.then_source(member.identity));
            if !matches!(
                member.kind,
                ElementKind::SuccessionAsUsage | ElementKind::TransitionUsage
            ) {
                continue;
            }
            let Some(inspection) = usable_value(self.inspect(member.identity)) else {
                continue;
            };
            for relationship in inspection.relationships.iter() {
                let is_end = matches!(
                    relationship_kind_from_name(relationship.kind),
                    Some(
                        DiagramRelationshipKind::Succession
                            | DiagramRelationshipKind::ThenTarget
                            | DiagramRelationshipKind::TransitionSource
                            | DiagramRelationshipKind::TransitionTarget
                    )
                );
                if let (true, RelationshipTarget::Resolved(target)) = (is_end, &relationship.target)
                {
                    ends.insert(*target);
                }
            }
        }
        ends.retain(|end| !workspace.contains(end));
        ends
    }

    /// The edge of a connector with a named end feature (`e ::> a.b`): from what its first end
    /// relates to what its second does. A named end relates its ReferenceSubsetting target, and
    /// `bare` is the relationship of the one end without a name, if there is one. `None` when the
    /// connector is not binary or an end feature, or its target, is not in the projection.
    fn named_end_edge(
        &self,
        origin: u32,
        element: &DiagramElement,
        bare: Option<&DiagramRelationship>,
        elements: &[DiagramElement],
        outgoing_of: &HashMap<&DiagramOccurrenceIdentity, Vec<&DiagramRelationship>>,
    ) -> Option<DiagramEdge> {
        let connector = usable_value(self.model.connector(element.semantic_id))??;
        let [first, second] = connector.ends.as_ref() else {
            return None;
        };
        let parent = &element.occurrence_id.semantic_path;
        let relation = |end: &crate::PublishedConnectorEnd| {
            let Some(declaration) = end.declaration else {
                return bare;
            };
            let child = elements.iter().find(|candidate| {
                candidate.semantic_id == declaration
                    && candidate.occurrence_id.semantic_path.len() == parent.len() + 1
                    && candidate.occurrence_id.semantic_path.starts_with(parent)
            })?;
            outgoing_of
                .get(&child.occurrence_id)?
                .iter()
                .copied()
                .find(|relationship| {
                    relationship.kind == DiagramRelationshipKind::ReferenceSubsetting
                })
        };
        let source = relation(first)?;
        let target = relation(second)?;
        let ends = [source, target];
        Some(edge_from_relationships(
            origin,
            resolved_target(&source.target)?,
            resolved_target(&target.target)?,
            DiagramEdgeKind::Connector,
            &ends,
        ))
    }

    /// The edge of a connector that connects nothing itself (`interface :>> joint;`): between the
    /// ends it inherits, read where it is drawn. `None` when it inherits none, or an end is not in
    /// the projection.
    fn inherited_end_edge(
        &self,
        origin: u32,
        element: &DiagramElement,
        drawn: &DrawnEnds<'_, '_>,
    ) -> Option<DiagramEdge> {
        let connector = self
            .model
            .connector_with_inherited_ends(element.semantic_id)?;
        let [source, target] = connector.ends.as_ref() else {
            return None;
        };
        let source = drawn.connected(&element.occurrence_id, &source.endpoint)?;
        let target = drawn.connected(&element.occurrence_id, &target.endpoint)?;
        Some(DiagramEdge {
            origin,
            source_semantic_id: source.semantic_id(),
            source,
            target_semantic_id: target.semantic_id(),
            target,
            kind: DiagramEdgeKind::Connector,
            provenance: RelationshipProvenance::Implied,
            source_location: Some(element.source),
        })
    }

    /// The type a flow without an authored payload type carries: the one authored type of the item
    /// at its source end, when there is exactly one. `None` for a flow that writes `of`, a
    /// non-flow, or a source with no type or several.
    fn implied_flow_payload_type(
        &self,
        relationships: &[crate::inspection::ElementRelationship],
    ) -> Option<SymbolId> {
        let kinds = |wanted: DiagramRelationshipKind| {
            relationships.iter().filter(move |relationship| {
                relationship_kind_from_name(relationship.kind) == Some(wanted)
            })
        };
        if kinds(DiagramRelationshipKind::FlowPayloadType)
            .next()
            .is_some()
        {
            return None;
        }
        let RelationshipTarget::Resolved(item) =
            kinds(DiagramRelationshipKind::FlowSource).next()?.target
        else {
            return None;
        };
        let QueryAnswer::Resolved(details) = self.element_details(item).answer else {
            return None;
        };
        // Only an end that is itself what flows names the payload. A flow written between two
        // ports (`flow from a.p to b.q`) carries the port's items, and the port's own definition
        // is no payload.
        if !matches!(
            details.inspection.kind,
            ElementKind::ItemUsage | ElementKind::PartUsage | ElementKind::AttributeUsage
        ) {
            return None;
        }
        let mut types = details
            .effective_typing
            .types
            .iter()
            .filter(|entry| entry.provenance == RelationshipProvenance::Authored);
        let only = types.next()?;
        types.next().is_none().then_some(only.element.identity)
    }

    /// SysML 8.2.3.15 and 8.2.3.16: a flow that an interface (or connection) declares between its
    /// own ends is drawn on the connection line, between the features the connector connects.
    /// The flow is projected as an edge between the connector's end features (inherited from the
    /// definition for `interface i : I connect a to b`, or the usage's own for `connect e ::> a`);
    /// retarget it to the connector edge's ends so it rides that line. An end feature redefines the
    /// one at its position (KerML 8.3.3.3.4), so its position tells which end of the line it is.
    fn ride_connector_owned_flows(&self, edges: &mut [DiagramEdge], elements: &[DiagramElement]) {
        let connectors = edges
            .iter()
            .filter(|edge| matches!(edge.kind, DiagramEdgeKind::Connector))
            .map(|edge| (edge.origin, edge.source.clone(), edge.target.clone()))
            .collect::<Vec<_>>();
        for (origin, connected_source, connected_target) in connectors {
            let element = &elements[origin as usize];
            let parent = &element.occurrence_id.semantic_path;
            let is_child = |candidate: &DiagramElement| {
                candidate.occurrence_id.semantic_path.len() == parent.len() + 1
                    && candidate.occurrence_id.semantic_path.starts_with(parent)
            };
            let end_feature = |position: usize| {
                elements
                    .iter()
                    .find(|candidate| {
                        is_child(candidate)
                            && self.model.connector_end_position(candidate.semantic_id)
                                == Some(position)
                    })
                    .map(|candidate| candidate.occurrence_id.clone())
            };
            let (Some(first), Some(second)) = (end_feature(0), end_feature(1)) else {
                continue;
            };
            let connected = |end: &DiagramOccurrenceIdentity| {
                if *end == first {
                    Some(&connected_source)
                } else if *end == second {
                    Some(&connected_target)
                } else {
                    None
                }
            };
            for edge in edges.iter_mut() {
                if !matches!(edge.kind, DiagramEdgeKind::Flow)
                    || !is_child(&elements[edge.origin as usize])
                {
                    continue;
                }
                let (Some(source), Some(target)) =
                    (connected(&edge.source), connected(&edge.target))
                else {
                    continue;
                };
                edge.source = source.clone();
                edge.source_semantic_id = source.semantic_id();
                edge.target = target.clone();
                edge.target_semantic_id = target.semantic_id();
            }
        }
    }

    /// The authored language-defined prefix keywords of a declaration, in grammar order (see
    /// [`DiagramElement::declaration_prefix`]).
    fn declaration_prefix(&self, symbol: SymbolId) -> Box<[&'static str]> {
        let Some(declaration) = self.model.declaration_of(symbol) else {
            return Box::default();
        };
        let Some(facts) = self.model.storage.declaration_facts(declaration) else {
            return Box::default();
        };
        let modifiers = &facts.modifiers;
        // An enumerated value is a variant too, but writes no `variant` keyword (7.8.2).
        let kind = self.model.storage.declarations[declaration.index()].kind;
        let variant = self.model.effective_membership_role(declaration)
            == Some(crate::MembershipRole::Variant)
            && kind != crate::model::DeclarationKind::EnumerationLiteral;
        let denied = kind == crate::model::DeclarationKind::Satisfy && facts.negated == Some(true);
        [
            (variant, "variant"),
            (modifiers.derived, "derived"),
            (modifiers.is_abstract, "abstract"),
            (modifiers.variation, "variation"),
            (modifiers.constant, "constant"),
            (modifiers.reference, "ref"),
            (modifiers.individual, "individual"),
            (denied, "not"),
            (facts.is_included_use_case, "include"),
        ]
        .into_iter()
        .filter_map(|(present, keyword)| present.then_some(keyword))
        .collect()
    }

    /// Whether a connector is declared inside a behavior (or any other element an
    /// Interconnection View does not draw) and joins a feature that is neither a part or a port
    /// nor a feature of one, such as a parameter of the action that owns it.
    fn is_behavior_connector(
        &self,
        connector: &DiagramElement,
        all: &BTreeMap<SymbolId, SymbolEntry>,
    ) -> bool {
        let is_drawn = |symbol: &SymbolId| {
            all.get(symbol).is_some_and(|entry| {
                is_interconnection_node(entry.kind) || is_connector_edge_element(entry.kind)
            })
        };
        let path = &connector.occurrence_id.semantic_path;
        if path.iter().all(is_drawn) {
            return false;
        }
        let Some(inspection) = usable_value(self.inspect(connector.semantic_id)) else {
            return false;
        };
        inspection.relationships.iter().any(|relationship| {
            let is_end = relationship_kind_from_name(relationship.kind).is_some_and(|kind| {
                matches!(
                    kind,
                    DiagramRelationshipKind::ConnectorEnd
                        | DiagramRelationshipKind::MemberAccessOperand
                        | DiagramRelationshipKind::BindSource
                        | DiagramRelationshipKind::BindTarget
                        | DiagramRelationshipKind::FlowSource
                        | DiagramRelationshipKind::FlowTarget
                )
            });
            let RelationshipTarget::Resolved(target) = &relationship.target else {
                return false;
            };
            is_end
                && !is_drawn(target)
                && !all
                    .get(target)
                    .and_then(|entry| entry.owner)
                    .is_some_and(|owner| is_drawn(&owner))
        })
    }

    fn is_objective(&self, symbol: SymbolId) -> bool {
        self.model
            .declaration_of(symbol)
            .and_then(|declaration| self.model.effective_membership_role(declaration))
            == Some(crate::MembershipRole::Objective)
    }

    /// The texts of `element`'s own `doc` comments, trimmed, in authored order.
    fn own_documentation(&self, element: SymbolId) -> Box<[Box<str>]> {
        let QueryAnswer::Resolved(inspection) = self.inspect(element).answer else {
            return Box::default();
        };
        inspection
            .documentation
            .iter()
            .filter(|doc| doc.form == crate::AnnotationForm::Documentation)
            .filter_map(|doc| self.text(doc.text))
            .map(str::trim)
            .filter(|text| !text.is_empty())
            .map(Box::from)
            .collect()
    }

    /// The keyword a prefix metadata annotation (`#Tag`) adds to its owner: the annotating
    /// definition's short name, else its name. `None` for any other metadata usage and for an
    /// annotation whose definition does not resolve.
    fn prefix_keyword(&self, annotation: SymbolId, owner: Option<SymbolId>) -> Option<Box<str>> {
        let owner = owner?;
        let QueryAnswer::Resolved(annotations) = self.metadata_annotations(owner).answer else {
            return None;
        };
        let found = annotations.iter().find(|value| {
            value.annotation == annotation
                && value.form == crate::MetadataAnnotationForm::PrefixKeyword
        })?;
        let crate::RelationshipTarget::Resolved(definition) = found.definition else {
            return None;
        };
        let identification = usable_value(self.effective_identification(definition))?;
        [identification.short_name, identification.name]
            .into_iter()
            .find_map(|name| match name {
                crate::EffectiveName::Resolved(name) => Some(name.into()),
                _ => None,
            })
    }

    /// The objective `case` declares, else the one it inherits from the model: every case also has
    /// one from the library, which says nothing about it.
    fn use_case_objective(&self, case: SymbolId) -> Option<DiagramObjective> {
        let declaration = self.model.declaration_of(case)?;
        let own = self
            .model
            .child_declarations(declaration)
            .iter()
            .filter_map(|child| self.model.symbol_id(*child))
            .find(|child| self.is_objective(*child));
        let objective = own.or_else(|| {
            resolved_values(self.effective_features(case))
                .iter()
                .map(|feature| feature.identity)
                .find(|feature| self.is_objective(*feature) && !self.is_library_element(*feature))
        })?;
        let QueryAnswer::Resolved(inspection) = self.inspect(objective).answer else {
            return None;
        };
        let documentation = inspection
            .documentation
            .iter()
            .filter(|doc| doc.form == crate::AnnotationForm::Documentation)
            .map(|doc| doc.text)
            .filter(|text| self.text(*text).is_some_and(|text| !text.trim().is_empty()))
            .collect();
        Some(DiagramObjective {
            identity: objective,
            documentation,
            is_inherited: own.is_none(),
        })
    }

    fn parameter_compartment(&self, symbol: SymbolId) -> Option<DiagramCompartmentKind> {
        let declaration = self.model.declaration_of(symbol)?;
        match self.model.effective_membership_role(declaration)? {
            crate::MembershipRole::Subject => Some(DiagramCompartmentKind::Subject),
            crate::MembershipRole::Actor => Some(DiagramCompartmentKind::Actors),
            crate::MembershipRole::Stakeholder => Some(DiagramCompartmentKind::Stakeholders),
            crate::MembershipRole::FramedConcern => Some(DiagramCompartmentKind::Frames),
            _ => None,
        }
    }

    /// The reference of an unnamed `include u;` or `include use case references u;`: the element
    /// stands for `u` and adds no use case of its own.
    fn include_by_reference(&self, symbol: SymbolId) -> Option<ElementRelationship> {
        let declaration = self.model.declaration_of(symbol)?;
        self.model.included_reference(declaration)?;
        if self
            .model
            .storage
            .declaration(declaration)?
            .name
            .resolved()
            .is_some()
        {
            return None;
        }
        let inspection = usable_value(self.inspect(symbol))?;
        inspection
            .relationships
            .iter()
            .find(|relationship| {
                relationship_kind_from_name(relationship.kind)
                    == Some(DiagramRelationshipKind::ReferenceSubsetting)
            })
            .cloned()
    }

    fn case_parameter_edge(&self, symbol: SymbolId) -> Option<&'static str> {
        let declaration = self.model.declaration_of(symbol)?;
        match self.model.effective_membership_role(declaration)? {
            crate::MembershipRole::Actor => Some(CASE_ACTOR_EDGE),
            crate::MembershipRole::Subject => Some(CASE_SUBJECT_EDGE),
            _ => None,
        }
    }

    fn diagram_entries_for(&self, source: ElementSource) -> BTreeMap<SymbolId, SymbolEntry> {
        let mut entries = BTreeMap::new();
        for &kind in ElementKind::ALL {
            for entry in resolved_values(self.search_elements(ElementSearch { kind, source })) {
                entries.insert(entry.identity, entry);
            }
        }
        entries
    }
}

fn matrix_rendering(
    target: SymbolId,
    view_kind: DiagramViewKind,
    choices: &BTreeSet<&str>,
) -> DiagramRendering {
    use DiagramMatrixRelationship as Links;
    use DiagramMatrixRows as Rows;
    let relationships = [
        ("satisfactionLinks", Links::Satisfaction),
        ("verificationLinks", Links::Verification),
        ("derivationLinks", Links::Derivation),
    ]
    .into_iter()
    .filter_map(|(name, kind)| choices.contains(name).then_some(kind))
    .collect::<Vec<_>>();
    let orientations = [("sourceRows", Rows::Source), ("targetRows", Rows::Target)]
        .into_iter()
        .filter_map(|(name, rows)| choices.contains(name).then_some(rows))
        .collect::<Vec<_>>();
    let label_choices = [
        ("labelsByName", DiagramMatrixLabels::Name),
        ("labelsById", DiagramMatrixLabels::Id),
        ("labelsByIdAndName", DiagramMatrixLabels::IdAndName),
    ]
    .into_iter()
    .filter_map(|(name, labels)| choices.contains(name).then_some(labels))
    .collect::<Vec<_>>();
    if label_choices.len() > 1 {
        return DiagramRendering::Ambiguous;
    }
    let labels = label_choices
        .first()
        .copied()
        .unwrap_or(DiagramMatrixLabels::Name);
    match (view_kind, relationships.as_slice(), orientations.as_slice()) {
        (_, [_, _, ..], _) | (_, _, [_, _, ..]) => DiagramRendering::Ambiguous,
        (DiagramViewKind::Grid, [relationship], [rows]) => DiagramRendering::Matrix {
            target,
            selection: DiagramMatrixSelection {
                relationship: *relationship,
                rows: *rows,
                labels,
                axes_by_expose: choices.contains("axesByExpose"),
            },
        },
        _ => DiagramRendering::Unsupported {
            target,
            kind: Some(DiagramRenderingKind::RelationshipMatrix),
        },
    }
}

fn is_state(kind: ElementKind) -> bool {
    matches!(
        kind,
        ElementKind::StateDefinition | ElementKind::StateUsage | ElementKind::ExhibitStateUsage
    )
}

/// Elements whose `doc` comments are their informal text in a requirement notation: requirement
/// and concern definitions and usages (SysML 7.21.2, 7.21.4).
fn is_documented_requirement(kind: ElementKind) -> bool {
    matches!(
        kind,
        ElementKind::RequirementDefinition
            | ElementKind::RequirementUsage
            | ElementKind::ConcernDefinition
            | ElementKind::ConcernUsage
    )
}

/// A column view of a table, with the title the table gives it.
struct TableColumnView {
    entry: SymbolEntry,
    title: Box<str>,
}

fn is_table_requirement(kind: ElementKind) -> bool {
    matches!(
        kind,
        ElementKind::RequirementDefinition | ElementKind::RequirementUsage
    )
}

fn diagram_exposure_reason(obstacle: &ViewExposureObstacle) -> DiagramIncompleteReason {
    match obstacle {
        ViewExposureObstacle::ExposureUnresolved { exposure } => {
            DiagramIncompleteReason::ExposureUnresolved {
                exposure: *exposure,
            }
        }
        ViewExposureObstacle::ExposureAmbiguous { exposure, .. } => {
            DiagramIncompleteReason::ExposureAmbiguous {
                exposure: *exposure,
            }
        }
        ViewExposureObstacle::ExposureUnsupported { exposure } => {
            DiagramIncompleteReason::ExposureUnsupported {
                exposure: *exposure,
            }
        }
        ViewExposureObstacle::FilterUnresolved { .. } => {
            DiagramIncompleteReason::ViewFilterUnresolved
        }
        ViewExposureObstacle::FilterAmbiguous { .. } => {
            DiagramIncompleteReason::ViewFilterAmbiguous
        }
        ViewExposureObstacle::FilterUnsupported { .. } => {
            DiagramIncompleteReason::ViewFilterUnsupported
        }
    }
}

/// KerML structure that lowering adds to a declaration and that no view draws as a node: a
/// multiplicity and its bounds, and an expression that is not a SysML usage.
fn is_declaration_structure(kind: ElementKind) -> bool {
    !kind.conforms_to(ElementKind::Usage)
        && (kind.conforms_to(ElementKind::Multiplicity)
            || kind.conforms_to(ElementKind::Expression))
}

fn is_case(kind: ElementKind) -> bool {
    kind.conforms_to(ElementKind::CaseDefinition) || kind.conforms_to(ElementKind::CaseUsage)
}

fn is_use_case(kind: ElementKind) -> bool {
    matches!(
        kind,
        ElementKind::UseCaseDefinition | ElementKind::UseCaseUsage
    )
}

fn relationship_is_required(view: DiagramViewKind, kind: DiagramRelationshipKind) -> bool {
    match view {
        DiagramViewKind::Interconnection => kind == DiagramRelationshipKind::ConnectorEnd,
        DiagramViewKind::ActionFlow => matches!(
            kind,
            DiagramRelationshipKind::FlowSource
                | DiagramRelationshipKind::FlowTarget
                | DiagramRelationshipKind::Succession
        ),
        DiagramViewKind::StateTransition => matches!(
            kind,
            DiagramRelationshipKind::InitialState
                | DiagramRelationshipKind::TransitionSource
                | DiagramRelationshipKind::TransitionTarget
                | DiagramRelationshipKind::TransitionTrigger
                | DiagramRelationshipKind::TransitionEffect
        ),
        // A message (`FlowConnectionUsage`) on an occurrence lifeline publishes its ends as
        // `flowSource` / `flowTarget`; `succession` between messages carries their order.
        DiagramViewKind::Sequence => matches!(
            kind,
            DiagramRelationshipKind::FlowSource
                | DiagramRelationshipKind::FlowTarget
                | DiagramRelationshipKind::Succession
        ),
        DiagramViewKind::General | DiagramViewKind::Grid => matches!(
            kind,
            DiagramRelationshipKind::AllocateSource
                | DiagramRelationshipKind::AllocateTarget
                | DiagramRelationshipKind::DependencyClient
                | DiagramRelationshipKind::DependencySupplier
                | DiagramRelationshipKind::BindSource
                | DiagramRelationshipKind::BindTarget
                | DiagramRelationshipKind::SatisfySource
                | DiagramRelationshipKind::SatisfyTarget
                | DiagramRelationshipKind::VerifyRequirementTarget
        ),
        DiagramViewKind::Browser | DiagramViewKind::Geometry => false,
    }
}

/// `document` is the identity the caller materialised from `entry.location.document`: the
/// generator protocol is a process boundary, so the URI is spelled out here rather than carried
/// as a publication-scoped handle no other process could resolve.
fn semantic_reference(
    entry: &SymbolEntry,
    qualified_name: &str,
    owner_qualified_name: Option<&str>,
    document: &str,
) -> DiagramSemanticReference {
    if entry.name.is_some() {
        DiagramSemanticReference::Qualified {
            document: document.into(),
            qualified_name: qualified_name.into(),
        }
    } else {
        DiagramSemanticReference::SourceAnchor {
            document: document.into(),
            owner_qualified_name: owner_qualified_name.map(Into::into),
            kind: entry.kind,
            range: entry.declaration_range,
        }
    }
}

fn resolved_target(target: &DiagramRelationshipTarget) -> Option<&DiagramOccurrenceIdentity> {
    match target {
        DiagramRelationshipTarget::Resolved(DiagramRelationshipEndpoint {
            occurrence: DiagramEndpointOccurrence::Resolved(target),
            ..
        }) => Some(target),
        _ => None,
    }
}

fn compartment_kind(kind: ElementKind) -> Option<DiagramCompartmentKind> {
    use DiagramCompartmentKind as Compartment;
    Some(match kind {
        ElementKind::AttributeUsage
        | ElementKind::EnumerationUsage
        | ElementKind::ReferenceUsage => Compartment::Attributes,
        ElementKind::PartUsage => Compartment::Parts,
        ElementKind::PortUsage => Compartment::Ports,
        ElementKind::ItemUsage => Compartment::Items,
        ElementKind::ConstraintUsage
        | ElementKind::AssertConstraintUsage
        | ElementKind::Invariant => Compartment::Constraints,
        ElementKind::RequirementUsage
        | ElementKind::ConcernUsage
        | ElementKind::SatisfyRequirementUsage => Compartment::Requirements,
        ElementKind::ActionUsage
        | ElementKind::AcceptActionUsage
        | ElementKind::SendActionUsage
        | ElementKind::TerminateActionUsage
        | ElementKind::PerformActionUsage
        | ElementKind::AssignmentActionUsage
        | ElementKind::IfActionUsage
        | ElementKind::WhileLoopActionUsage
        | ElementKind::ForLoopActionUsage => Compartment::Actions,
        ElementKind::StateUsage | ElementKind::ExhibitStateUsage => Compartment::States,
        ElementKind::CalculationUsage => Compartment::Calculations,
        ElementKind::ConnectionUsage
        | ElementKind::FlowConnectionUsage
        | ElementKind::SuccessionFlowUsage
        | ElementKind::BindingConnectorAsUsage
        | ElementKind::Connector
        | ElementKind::BindingConnector => Compartment::Connections,
        ElementKind::InterfaceUsage => Compartment::Interfaces,
        ElementKind::OccurrenceUsage => Compartment::Occurrences,
        // Patch local: todo membro desenhável ganha um compartimento.
        ElementKind::AllocationUsage => Compartment::Allocations,
        ElementKind::CaseUsage => Compartment::Cases,
        ElementKind::UseCaseUsage => Compartment::UseCases,
        ElementKind::AnalysisCaseUsage => Compartment::Analyses,
        ElementKind::VerificationCaseUsage => Compartment::Verifications,
        ElementKind::ViewUsage => Compartment::Views,
        ElementKind::ViewpointUsage => Compartment::Viewpoints,
        ElementKind::RenderingUsage => Compartment::Renderings,
        ElementKind::MetadataUsage => Compartment::Metadata,
        // Ligações e nós de controle são arestas ou pseudo-estados, não membros listáveis.
        ElementKind::TransitionUsage
        | ElementKind::SuccessionAsUsage
        | ElementKind::ForLoopVariable
        | ElementKind::ControlNode
        | ElementKind::DecisionNode
        | ElementKind::MergeNode
        | ElementKind::ForkNode
        | ElementKind::JoinNode
        | ElementKind::Import
        | ElementKind::Expose
        | ElementKind::Alias => return None,
        _ => Compartment::Members,
    })
}

#[allow(clippy::too_many_arguments)]
fn diagram_scene(
    resolution: &PublishedResolution,
    kind: DiagramViewKind,
    roots: &BTreeSet<SymbolId>,
    elements: &[DiagramElement],
    relationships: &[DiagramRelationship],
    edges: &[DiagramEdge],
    snapshots: &sequence::Snapshots,
    entries: &BTreeMap<SymbolId, SymbolEntry>,
    reasons: &mut BTreeSet<DiagramIncompleteReason>,
) -> DiagramScene {
    match kind {
        DiagramViewKind::General => DiagramScene::General,
        DiagramViewKind::Interconnection => DiagramScene::Interconnection,
        DiagramViewKind::ActionFlow => DiagramScene::ActionFlow,
        DiagramViewKind::Sequence => DiagramScene::Sequence(sequence::sequence_scene(
            resolution,
            roots,
            elements,
            relationships,
            edges,
            snapshots,
            reasons,
        )),
        DiagramViewKind::Browser => DiagramScene::Browser,
        DiagramViewKind::Grid => DiagramScene::Grid,
        DiagramViewKind::Geometry => DiagramScene::Geometry,
        DiagramViewKind::StateTransition => {
            let machine = roots.iter().next().cloned();
            let initial_sources = edges
                .iter()
                .filter(|edge| edge.kind == DiagramEdgeKind::InitialState)
                .map(|edge| edge.source_semantic_id)
                .collect::<BTreeSet<_>>();
            let vertices = elements
                .iter()
                .enumerate()
                .filter_map(|(index, element)| {
                    let kind = if initial_sources.contains(&element.semantic_id) {
                        DiagramStateVertexKind::Initial
                    } else {
                        match element.kind {
                            // SysML 7.18: a transition to `done` makes its source the final state.
                            ElementKind::StateUsage | ElementKind::ExhibitStateUsage
                                if is_library_done(element.semantic_id, entries) =>
                            {
                                DiagramStateVertexKind::Final
                            }
                            ElementKind::StateUsage | ElementKind::ExhibitStateUsage => {
                                DiagramStateVertexKind::State
                            }
                            _ => return None,
                        }
                    };
                    Some(DiagramStateVertex {
                        element: u32::try_from(index).ok()?,
                        semantic_id: element.semantic_id,
                        kind,
                        parallel: kind == DiagramStateVertexKind::State
                            && resolution.model.is_parallel_state(element.semantic_id),
                        source: element.source,
                    })
                })
                .collect::<Vec<_>>();
            let transitions = edges
                .iter()
                .filter(|edge| {
                    matches!(
                        edge.kind,
                        DiagramEdgeKind::Transition | DiagramEdgeKind::InitialState
                    )
                })
                .filter_map(|edge| {
                    let origin = elements.get(edge.origin as usize)?;
                    let feature = |relationship_kind| {
                        transition_feature(origin, relationship_kind, relationships, entries)
                    };
                    Some(DiagramStateTransition {
                        origin: edge.origin,
                        role: if edge.kind == DiagramEdgeKind::InitialState {
                            DiagramTransitionRole::Initial
                        } else {
                            DiagramTransitionRole::Transition
                        },
                        label: origin.name.clone(),
                        source: edge.source_semantic_id,
                        target: edge.target_semantic_id,
                        trigger: if edge.kind == DiagramEdgeKind::InitialState {
                            DiagramTransitionFeature::Absent
                        } else {
                            match feature(DiagramRelationshipKind::TransitionTrigger) {
                                DiagramTransitionFeature::Absent => resolution
                                    .model
                                    .owned_transition_trigger(origin.semantic_id),
                                trigger => trigger,
                            }
                        },
                        // A guard is an expression, not a reference: its text as written, with
                        // the transition as its navigation target (SysML 8.2.3.18).
                        guard: match &origin.succession_guard {
                            Some(DiagramSuccessionGuard::Condition(text)) => {
                                DiagramTransitionFeature::Resolved {
                                    label: text.clone(),
                                    target: origin.semantic_id,
                                    source: origin.source,
                                }
                            }
                            _ => DiagramTransitionFeature::Absent,
                        },
                        effect: match feature(DiagramRelationshipKind::TransitionEffect) {
                            // `do action a : A` binds the type through the effect action the
                            // transition owns, so the reference starts one level down.
                            DiagramTransitionFeature::Absent => {
                                transition_effect_of_owned_action(origin, relationships, entries)
                            }
                            effect => effect,
                        },
                        provenance: edge.provenance,
                        source_location: edge.source_location.unwrap_or(origin.source),
                    })
                })
                .collect::<Vec<_>>();
            DiagramScene::StateTransition(DiagramStateTransitionScene {
                machine,
                vertices: vertices.into_boxed_slice(),
                transitions: transitions.into_boxed_slice(),
            })
        }
    }
}

/// Whether `symbol` is the `done` that every state and action inherits from the library.
fn is_library_done(symbol: SymbolId, entries: &BTreeMap<SymbolId, SymbolEntry>) -> bool {
    library_snapshot(symbol, entries) == Some(sequence::Snapshot::Done)
}

/// Which snapshot `symbol` is, if it is the `start` or the `done` that every state and action
/// inherits from the library (SysML 7.17.4). `States::StateAction` and `UseCases::UseCase`
/// redefine those of `Actions::Action` (9.2.11, 9.2.18); no other library action does.
fn library_snapshot(
    symbol: SymbolId,
    entries: &BTreeMap<SymbolId, SymbolEntry>,
) -> Option<sequence::Snapshot> {
    let owner_of = |entry: &SymbolEntry| entry.owner.and_then(|owner| entries.get(&owner));
    let snapshot = entries.get(&symbol)?;
    let owner = owner_of(snapshot)?;
    let package = owner_of(owner)?;
    if !matches!(
        (owner.name.as_deref(), package.name.as_deref()),
        (Some("StateAction"), Some("States"))
            | (Some("Action"), Some("Actions"))
            | (Some("UseCase"), Some("UseCases"))
    ) {
        return None;
    }
    match snapshot.name.as_deref()? {
        "start" => Some(sequence::Snapshot::Start),
        "done" => Some(sequence::Snapshot::Done),
        _ => None,
    }
}

/// The effect of a transition whose `do action a : A` binds `A` from the owned effect action.
fn transition_effect_of_owned_action(
    origin: &DiagramElement,
    relationships: &[DiagramRelationship],
    entries: &BTreeMap<SymbolId, SymbolEntry>,
) -> DiagramTransitionFeature {
    relationships
        .iter()
        .find(|relationship| {
            relationship.kind == DiagramRelationshipKind::TransitionEffect
                && relationship.source.semantic_path.len()
                    == origin.occurrence_id.semantic_path.len() + 1
                && relationship
                    .source
                    .semantic_path
                    .starts_with(&origin.occurrence_id.semantic_path)
        })
        .map_or(DiagramTransitionFeature::Absent, |relationship| {
            match &relationship.target {
                DiagramRelationshipTarget::Resolved(target) => DiagramTransitionFeature::Resolved {
                    // SysML 8.2.3.18 names the effect action; its type when it has no name.
                    label: entries
                        .get(&relationship.source.semantic_id())
                        .and_then(|entry| entry.name.clone())
                        .or_else(|| {
                            entries
                                .get(&target.semantic_id)
                                .and_then(|entry| entry.name.clone())
                        })
                        .unwrap_or_default(),
                    target: target.semantic_id,
                    source: relationship.source_location.unwrap_or(origin.source),
                },
                DiagramRelationshipTarget::Unresolved => DiagramTransitionFeature::Unresolved,
                DiagramRelationshipTarget::Ambiguous(_) => DiagramTransitionFeature::Ambiguous,
                DiagramRelationshipTarget::Unsupported => DiagramTransitionFeature::Unsupported,
            }
        })
}

fn transition_feature(
    origin: &DiagramElement,
    kind: DiagramRelationshipKind,
    relationships: &[DiagramRelationship],
    entries: &BTreeMap<SymbolId, SymbolEntry>,
) -> DiagramTransitionFeature {
    let Some(relationship) = relationships.iter().find(|relationship| {
        relationship.source == origin.occurrence_id && relationship.kind == kind
    }) else {
        return DiagramTransitionFeature::Absent;
    };
    match &relationship.target {
        DiagramRelationshipTarget::Resolved(target) => DiagramTransitionFeature::Resolved {
            label: entries
                .get(&target.semantic_id)
                .and_then(|entry| entry.name.clone())
                .unwrap_or_default(),
            target: target.semantic_id,
            source: relationship.source_location.unwrap_or(origin.source),
        },
        DiagramRelationshipTarget::Unresolved => DiagramTransitionFeature::Unresolved,
        DiagramRelationshipTarget::Ambiguous(_) => DiagramTransitionFeature::Ambiguous,
        DiagramRelationshipTarget::Unsupported => DiagramTransitionFeature::Unsupported,
    }
}

fn composed_edge(
    origin: u32,
    relationships: &[&DiagramRelationship],
    source_kind: DiagramRelationshipKind,
    target_kind: DiagramRelationshipKind,
    kind: DiagramEdgeKind,
) -> Option<DiagramEdge> {
    let source_relationship = relationships
        .iter()
        .find(|relationship| relationship.kind == source_kind)?;
    let target_relationship = relationships
        .iter()
        .find(|relationship| relationship.kind == target_kind)?;
    let source = resolved_target(&source_relationship.target)?;
    let target = resolved_target(&target_relationship.target)?;
    Some(edge_from_relationships(
        origin,
        source,
        target,
        kind,
        relationships,
    ))
}

fn edge_from_relationships(
    origin: u32,
    source: &DiagramOccurrenceIdentity,
    target: &DiagramOccurrenceIdentity,
    kind: DiagramEdgeKind,
    relationships: &[&DiagramRelationship],
) -> DiagramEdge {
    DiagramEdge {
        origin,
        source: source.clone(),
        source_semantic_id: source.semantic_id(),
        target: target.clone(),
        target_semantic_id: target.semantic_id(),
        kind,
        provenance: if relationships
            .iter()
            .all(|relationship| relationship.provenance == RelationshipProvenance::Authored)
        {
            RelationshipProvenance::Authored
        } else {
            RelationshipProvenance::Implied
        },
        source_location: relationships
            .iter()
            .find_map(|relationship| relationship.source_location),
    }
}

fn resolved_values<T>(outcome: QueryOutcome<Box<[T]>>) -> Box<[T]> {
    match outcome.answer {
        QueryAnswer::Resolved(values) => values,
        _ => Box::new([]),
    }
}

fn diagram_element_typing(outcome: QueryOutcome<ElementDetails>) -> DiagramElementTyping {
    match outcome.answer {
        QueryAnswer::Resolved(details) => {
            let types = details
                .typing
                .targets
                .iter()
                .map(|entry| entry.identity)
                .collect::<Vec<_>>()
                .into_boxed_slice();
            match details.typing.outcome {
                RelationshipOutcome::NotApplicable => DiagramElementTyping::Absent,
                RelationshipOutcome::Resolved => DiagramElementTyping::Resolved(types),
                RelationshipOutcome::Partial => DiagramElementTyping::Partial(types),
                RelationshipOutcome::Unresolved => DiagramElementTyping::Unresolved,
                RelationshipOutcome::Ambiguous => DiagramElementTyping::Ambiguous(
                    details
                        .typing
                        .candidates
                        .iter()
                        .map(|entry| entry.identity)
                        .collect::<Vec<_>>()
                        .into_boxed_slice(),
                ),
                RelationshipOutcome::Unsupported => DiagramElementTyping::Unsupported,
            }
        }
        QueryAnswer::Unresolved => DiagramElementTyping::Unresolved,
        QueryAnswer::Ambiguous(_) => DiagramElementTyping::Ambiguous(Box::default()),
        QueryAnswer::Unsupported => DiagramElementTyping::Unsupported,
        QueryAnswer::Recovery => DiagramElementTyping::Recovery,
        QueryAnswer::Incomplete => DiagramElementTyping::Incomplete,
    }
}

fn usable_value<T>(outcome: QueryOutcome<T>) -> Option<T> {
    match outcome.answer {
        QueryAnswer::Resolved(value) => Some(value),
        QueryAnswer::Unresolved
        | QueryAnswer::Ambiguous(_)
        | QueryAnswer::Unsupported
        | QueryAnswer::Recovery
        | QueryAnswer::Incomplete => None,
    }
}

/// The canonical reference-kind name the inspection publishes, as the diagram vocabulary variant.
/// The kind one canonical name states, or `None` where the name is not one of them.
/// The reference kinds element inspection publishes that no diagram draws: they have no
/// [`DiagramRelationshipKind`]. Together with `DiagramRelationshipKind::ALL` they cover every
/// reference kind (`every_reference_kind_is_drawn_or_undrawn`), so a new kind is classified when
/// it is added.
const UNDRAWN_REFERENCE_KINDS: [&str; 5] = [
    "annotation",
    "explicitRelationshipEndpoint",
    "featureInverting",
    "metadataAnnotationAbout",
    "quantityUnit",
];

fn relationship_kind_from_name(name: &str) -> Option<DiagramRelationshipKind> {
    DiagramRelationshipKind::ALL
        .iter()
        .copied()
        .find(|kind| kind.name() == name)
}

/// Whether an element is a port -- the only kind [`DiagramElement::direction`] and
/// [`DiagramElement::conjugated`] carry a fact for.
fn is_port_kind(kind: ElementKind) -> bool {
    matches!(kind, ElementKind::PortDefinition | ElementKind::PortUsage)
}

/// Whether an element is a node the Interconnection View draws: a part, a port, or a namespace
/// that contains one. `part-ref` is an ordinary `PartUsage` here.
fn is_interconnection_node(kind: ElementKind) -> bool {
    matches!(
        kind,
        ElementKind::PartDefinition
            | ElementKind::PartUsage
            | ElementKind::PortDefinition
            | ElementKind::PortUsage
            | ElementKind::Namespace
            | ElementKind::Package
            | ElementKind::LibraryPackage
    )
}

/// Whether an element is one of the connector usages the Interconnection View draws as an edge
/// rather than a node. Its `memberAccessOperand` references are its connector ends (the dotted
/// `connect a.b to c.d` spelling), not expression operands.
fn is_binding_connector(kind: ElementKind) -> bool {
    matches!(
        kind,
        ElementKind::BindingConnectorAsUsage | ElementKind::BindingConnector
    )
}

fn is_connector_edge_element(kind: ElementKind) -> bool {
    matches!(
        kind,
        ElementKind::ConnectionUsage
            | ElementKind::InterfaceUsage
            | ElementKind::AllocationUsage
            | ElementKind::FlowConnectionUsage
            | ElementKind::SuccessionFlowUsage
            | ElementKind::BindingConnectorAsUsage
    )
}

/// The typed reason one unresolved connector end contributes to a projection's completeness.
fn connector_end_incomplete_reason(target: &DiagramRelationshipTarget) -> DiagramIncompleteReason {
    match target {
        DiagramRelationshipTarget::Ambiguous(_) => DiagramIncompleteReason::RelationshipAmbiguous {
            relationship: DiagramRelationshipKind::ConnectorEnd,
        },
        DiagramRelationshipTarget::Unsupported => {
            DiagramIncompleteReason::RelationshipUnsupported {
                relationship: DiagramRelationshipKind::ConnectorEnd,
            }
        }
        // Unresolved, or resolved to an element outside this projection: either way the diagram
        // has no node to attach the end to.
        DiagramRelationshipTarget::Unresolved | DiagramRelationshipTarget::Resolved(_) => {
            DiagramIncompleteReason::RelationshipUnresolved {
                relationship: DiagramRelationshipKind::ConnectorEnd,
            }
        }
    }
}

/// The General View edge kind for one specialization-family relationship, or `None` for a
/// relationship kind the view does not draw as a line (`typeFeaturing`,
/// unions, and the rest). The names match `spec42_generator_protocol::RelationshipKind` so the
/// renderer applies the SysML 8.2.3.6 glyph for each.
fn general_specialization_edge_kind(kind: DiagramRelationshipKind) -> Option<&'static str> {
    match kind {
        DiagramRelationshipKind::Specialization => Some("specializes"),
        DiagramRelationshipKind::Subsetting => Some("subsetting"),
        DiagramRelationshipKind::Redefinition => Some("redefinition"),
        DiagramRelationshipKind::FeatureTyping => Some("typing"),
        DiagramRelationshipKind::ReferenceSubsetting => Some("reference-subsetting"),
        _ => None,
    }
}

/// Directional end roles are semantic facts; the drawing never infers them from labels.
fn general_binary_relationship(
    kind: ElementKind,
) -> Option<(
    DiagramRelationshipKind,
    DiagramRelationshipKind,
    &'static str,
)> {
    use DiagramRelationshipKind as R;
    match kind {
        ElementKind::AllocationUsage => Some((R::AllocateSource, R::AllocateTarget, "allocate")),
        ElementKind::Dependency => Some((R::DependencyClient, R::DependencySupplier, "dependency")),
        ElementKind::BindingConnectorAsUsage | ElementKind::BindingConnector => {
            Some((R::BindSource, R::BindTarget, "bind"))
        }
        _ => None,
    }
}

/// The suffix a scene id carries for an edge of this kind.
fn edge_scene_suffix(kind: &DiagramEdgeKind) -> &'static str {
    match kind {
        DiagramEdgeKind::Containment => "containment",
        DiagramEdgeKind::InitialState => "initial",
        _ => "edge",
    }
}

impl DiagramViewProjection {
    /// The boundary form of a transition's scene id: the origin occurrence's settled key and the
    /// role suffix. Rendered where a protocol needs text; the projection itself carries handles.
    pub fn transition_scene_id(&self, transition: &DiagramStateTransition) -> Option<String> {
        let origin = self.elements.get(transition.origin as usize)?;
        Some(format!(
            "{}#{}",
            origin.occurrence_id.stable_key(),
            transition.role.scene_suffix()
        ))
    }
}

#[cfg(test)]
mod tests {

    use super::{compartment_kind, usable_value, DiagramCompartmentKind};
    use crate::{
        ElementKind, PublicationCompleteness, PublicationObstacle, QueryAnswer, QueryOutcome,
    };

    #[test]
    fn every_reference_kind_is_drawn_or_undrawn() {
        for kind in crate::model::ReferenceKind::ALL {
            let name = crate::model::render::reference_kind(*kind);
            let drawn = super::relationship_kind_from_name(name).is_some();
            let undrawn = super::UNDRAWN_REFERENCE_KINDS.contains(&name);
            assert!(
                drawn != undrawn,
                "`{name}` must be exactly one of a diagram relationship and an undrawn kind"
            );
        }
    }

    #[test]
    fn unsupported_outcomes_retain_their_usable_payload() {
        let completeness = PublicationCompleteness::Complete
            .with(PublicationObstacle::ParseRecovery)
            .with(PublicationObstacle::UnsupportedSyntax);
        assert_eq!(
            usable_value(QueryOutcome::new(completeness, QueryAnswer::Resolved(42))),
            Some(42)
        );
        assert_eq!(
            usable_value::<u8>(QueryOutcome::new(completeness, QueryAnswer::Unsupported)),
            None
        );
    }

    #[test]
    fn compartment_families_are_owned_by_the_semantic_projection() {
        assert_eq!(
            compartment_kind(ElementKind::AttributeUsage),
            Some(DiagramCompartmentKind::Attributes)
        );
        assert_eq!(
            compartment_kind(ElementKind::PartUsage),
            Some(DiagramCompartmentKind::Parts)
        );
        assert_eq!(
            compartment_kind(ElementKind::PortUsage),
            Some(DiagramCompartmentKind::Ports)
        );
        assert_eq!(
            compartment_kind(ElementKind::ConstraintUsage),
            Some(DiagramCompartmentKind::Constraints)
        );
        assert_eq!(
            compartment_kind(ElementKind::RequirementUsage),
            Some(DiagramCompartmentKind::Requirements)
        );
        assert_eq!(
            compartment_kind(ElementKind::ActionUsage),
            Some(DiagramCompartmentKind::Actions)
        );
        assert_eq!(
            compartment_kind(ElementKind::StateUsage),
            Some(DiagramCompartmentKind::States)
        );
        assert_eq!(
            compartment_kind(ElementKind::CalculationUsage),
            Some(DiagramCompartmentKind::Calculations)
        );
        assert_eq!(
            compartment_kind(ElementKind::ConnectionUsage),
            Some(DiagramCompartmentKind::Connections)
        );
        assert_eq!(
            compartment_kind(ElementKind::InterfaceUsage),
            Some(DiagramCompartmentKind::Interfaces)
        );
        assert_eq!(
            compartment_kind(ElementKind::OccurrenceUsage),
            Some(DiagramCompartmentKind::Occurrences)
        );
        assert_eq!(
            compartment_kind(ElementKind::PartDefinition),
            Some(DiagramCompartmentKind::Members)
        );
    }
}
