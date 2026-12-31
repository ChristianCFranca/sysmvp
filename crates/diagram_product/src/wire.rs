//! The diagram JSON wire contract. The Rust writer validates against these types before
//! publication, and TypeScript bindings are generated from the same declarations.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DiagramProduct {
    #[ts(type = "typeof import('./schemaVersion').DIAGRAM_PRODUCT_SCHEMA_VERSION")]
    pub schema_version: u32,
    pub model_digest: String,
    pub documents: Vec<DiagramDocument>,
    pub sources: Vec<DiagramSource>,
    pub references: Vec<SemanticReference>,
    pub selected_view: SelectedView,
    #[serde(default)]
    #[ts(optional)]
    pub rendering: Option<Rendering>,
    #[serde(default)]
    #[ts(optional)]
    pub element_table: Option<ElementTable>,
    #[serde(default)]
    #[ts(optional)]
    pub textual_notation: Option<String>,
    #[serde(default)]
    #[ts(optional)]
    pub interconnection_metadata: Option<InterconnectionMetadata>,
    pub completeness: Completeness,
    pub projection: Projection,
}

#[derive(Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DiagramDocument {
    pub uri: String,
    pub source_domain: SourceDomain,
}

#[derive(Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct DiagramSource {
    pub document: usize,
    pub range: [u32; 4],
}

#[derive(Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum SourceDomain {
    Workspace,
    StandardLibrary,
    Library,
    External,
}

#[derive(Deserialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "kebab-case",
    rename_all_fields = "camelCase"
)]
pub enum SemanticReference {
    QualifiedName {
        document: usize,
        qualified_name: String,
    },
    ToolingElementId {
        element_id: String,
        source_domain: SourceDomain,
    },
    SourceAnchor {
        source: usize,
        owner_qualified_name: Option<String>,
        metaclass: String,
        source_domain: SourceDomain,
    },
    Relationship {
        source: usize,
        relationship_kind: String,
        ordinal: u32,
    },
    /// A default view, which the model does not author, of a workspace document.
    DefaultView { document: usize },
}

#[derive(Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SelectedView {
    pub reference: usize,
    pub kind: ViewKind,
    pub name: String,
    pub source: usize,
}

#[derive(Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum ViewKind {
    GeneralView,
    InterconnectionView,
    ActionFlowView,
    StateTransitionView,
    SequenceView,
    BrowserView,
    GridView,
    GeometryView,
}

#[derive(Deserialize, TS)]
#[serde(tag = "status", rename_all = "kebab-case")]
pub enum Rendering {
    Supported {
        target: usize,
        kind: RenderingKind,
        #[serde(default)]
        #[ts(optional)]
        matrix: Option<MatrixSelection>,
    },
    Unsupported {
        target: usize,
        kind: Option<RenderingKind>,
    },
    Unresolved,
    Ambiguous,
}

#[derive(Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum RenderingKind {
    ElementTable,
    InterconnectionDiagram,
    TreeDiagram,
    TextualNotation,
    RelationshipMatrix,
}

#[derive(Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct MatrixSelection {
    pub relationship: MatrixRelationship,
    pub rows: MatrixRows,
}

#[derive(Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum MatrixRelationship {
    Satisfaction,
    Verification,
    Derivation,
}

#[derive(Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum MatrixRows {
    Source,
    Target,
}

#[derive(Deserialize, Serialize, TS)]
#[serde(deny_unknown_fields)]
pub struct ElementTable {
    pub columns: Vec<ElementTableColumn>,
    pub rows: Vec<ElementTableRow>,
}

#[derive(Deserialize, Serialize, TS)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum ElementTableColumn {
    Identifier,
    Name,
    Connects,
    Documentation,
    View { reference: usize, name: String },
}

#[derive(Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ElementTableRow {
    pub reference: usize,
    pub source: usize,
    pub cells: Vec<Option<String>>,
}

#[derive(Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct Completeness {
    pub status: CompletenessStatus,
    pub reasons: Vec<IncompleteReason>,
}

#[derive(Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum CompletenessStatus {
    Complete,
    Incomplete,
}

#[derive(Deserialize, TS)]
#[serde(
    tag = "code",
    rename_all = "kebab-case",
    rename_all_fields = "camelCase"
)]
pub enum IncompleteReason {
    ParseRecovery,
    UnsupportedSyntax {
        diagnostics: Vec<SyntaxDiagnostic>,
    },
    NonConverged,
    ExposureUnresolved {
        exposure: usize,
    },
    ExposureAmbiguous {
        exposure: usize,
    },
    ExposureUnsupported {
        exposure: usize,
    },
    RelationshipUnresolved {
        relationship_kind: String,
    },
    RelationshipAmbiguous {
        relationship_kind: String,
    },
    RelationshipUnsupported {
        relationship_kind: String,
    },
    ViewFilterUnresolved,
    ViewFilterAmbiguous,
    ViewFilterUnsupported,
    ViewRenderingUnresolved,
    ViewRenderingAmbiguous,
    ViewRenderingUnsupported,
    GeometryFactsUnavailable,
    SequenceMessageEndpointOutsideLifeline,
    /// Each element happens before the next, and the last before the first.
    SequenceOrderingCycle {
        elements: Vec<usize>,
    },
    SequenceContentOmitted {
        elements: Vec<usize>,
    },
}

#[derive(Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SyntaxDiagnostic {
    pub code: String,
    pub message: String,
    pub source: usize,
}

macro_rules! projection {
    ($( $variant:ident => ($kind:literal, $metadata:ty, $scene:ty) ),+ $(,)?) => {
        #[derive(Deserialize, TS)]
        #[serde(tag = "kind")]
        pub enum Projection {
            $(
                #[serde(rename = $kind)]
                $variant {
                    #[serde(rename = "exposedRoots")]
                    exposed_roots: Vec<usize>,
                    nodes: Vec<DiagramNode>,
                    relationships: Vec<DiagramRelationship>,
                    edges: Vec<DiagramEdge>,
                    metadata: $metadata,
                    scene: $scene,
                },
            )+
        }
    };
}

projection! {
    General => ("general-view", RootsMetadata, GeneralScene),
    Interconnection => ("interconnection-view", InterconnectionMetadata, InterconnectionScene),
    ActionFlow => ("action-flow-view", ActionFlowMetadata, ActionFlowScene),
    StateTransition => ("state-transition-view", StateTransitionMetadata, StateTransitionScene),
    Sequence => ("sequence-view", SequenceMetadata, SequenceScene),
    Browser => ("browser-view", BrowserMetadata, BrowserScene),
    Grid => ("grid-view", GridMetadata, GridScene),
    Geometry => ("geometry-view", GeometryMetadata, GeometryScene),
}

#[derive(Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DiagramNode {
    /// Opaque canonical contextual identity for transferring presentation state. It is not
    /// a semantic lookup handle or a product-local node index.
    pub presentation_key: String,
    pub reference: usize,
    pub metaclass: String,
    pub notation_role: NotationRole,
    pub name: Option<String>,
    /// `true` when the declaration writes no name of its own and `name` is the one it takes from
    /// the feature it redefines (`attribute :>> surface;`).
    #[serde(default)]
    #[ts(optional)]
    pub name_is_implied: Option<bool>,
    /// The authored result expression of an anonymous required constraint.
    #[serde(default)]
    #[ts(optional)]
    pub required_constraint_text: Option<String>,
    /// A use case's objective for its `objective` compartment: the objective's documentation,
    /// else its name.
    #[serde(default)]
    #[ts(optional)]
    pub objective: Option<String>,
    /// `true` when the objective has no documentation and `objective` is its name.
    #[serde(default)]
    #[ts(optional)]
    pub objective_is_name: Option<bool>,
    /// `true` when the use case takes its objective from an element it specializes, such as its
    /// definition.
    #[serde(default)]
    #[ts(optional)]
    pub objective_is_inherited: Option<bool>,
    /// The short name (`<'SYS-01'>`) drawn before the name; a requirement's ID (SysML 7.21.2).
    #[serde(default)]
    #[ts(optional)]
    pub short_name: Option<String>,
    /// The texts of its own `doc` comments, in authored order, for its `doc` compartment: on a
    /// requirement or a concern, and on a state in a State Transition View. Absent when it has
    /// none.
    #[serde(default)]
    #[ts(optional)]
    pub documentation: Option<Vec<String>>,
    /// On a constraint a requirement owns as `assume` or `require`: which compartment it
    /// belongs to (`require constraints` or `assume constraints`, 8.2.3.21).
    #[serde(default)]
    #[ts(optional)]
    pub requirement_constraint_kind: Option<RequirementConstraintKind>,
    /// On a satisfy usage: whether its requirement is true for its satisfying element, from the
    /// model's own values.
    #[serde(default)]
    #[ts(optional)]
    pub satisfaction: Option<Satisfaction>,
    /// The authored result expression of an anonymous assumed constraint.
    #[serde(default)]
    #[ts(optional)]
    pub assumed_constraint_text: Option<String>,
    /// On a prefix metadata annotation (`#sysReq`): the keyword it adds to its owner's name
    /// compartment (`«#sysReq requirement»`).
    #[serde(default)]
    #[ts(optional)]
    pub prefix_keyword: Option<String>,
    /// The language-defined prefix keywords the declaration was written with (`ref`,
    /// `abstract`, ...), in grammar order: the name compartment repeats them (`«ref part»`).
    #[serde(default)]
    #[ts(optional)]
    pub declaration_prefix: Option<Vec<String>>,
    pub typing: NodeTyping,
    pub owner: Option<usize>,
    pub source: usize,
    pub compartments: Vec<Compartment>,
    /// The authored multiplicity as written in a label (`"[6]"`, `"[0..*]"`), or `null` when none
    /// was authored or a bound is an expression.
    pub multiplicity: Option<String>,
    /// The authored value of a usage, operator included (`"= 600 [m]"`, `"default = 5"`), which
    /// its compartment line shows after the declaration (8.2.3.6 `usage-cp`).
    #[serde(default)]
    #[ts(optional)]
    pub value_part: Option<String>,
    pub direction: Option<String>,
    pub conjugated: bool,
    /// `"entry"`, `"do"` or `"exit"` for the action a state owns in that role.
    pub state_subaction: Option<String>,
    /// Present and `true` on a state definition or usage declared `parallel`: its name
    /// compartment ends in `«parallel»` (8.2.3.18).
    #[serde(default)]
    #[ts(optional)]
    pub parallel: Option<bool>,
    /// On an accept, send or assignment action: what is written after its keyword, on one line
    /// (`"after 60 [s]"`, `"new Ready() to controller"`, `"count := 0"`).
    #[serde(default)]
    #[ts(optional)]
    pub action_text: Option<String>,
    /// On a conditional succession: its guard expression as written, or `"else"`.
    pub succession_guard: Option<String>,
    /// On a port: the direction its directed features give it as a whole. Derived.
    pub feature_direction: Option<String>,
}

#[derive(Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum NotationRole {
    Definition,
    Usage,
    ReferenceUsage,
    Namespace,
    Annotation,
    Unsupported,
}

/// The verdict of a satisfy usage.
#[derive(Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Satisfaction {
    pub verdict: SatisfactionVerdict,
    /// Whether the claim holds under the usage's polarity (`not satisfy` claims the requirement
    /// is false), or `null` when undecided.
    pub claim_holds: Option<bool>,
    /// The constraints with their values, or what is missing, one sentence each.
    pub reasons: Vec<String>,
}

#[derive(Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum SatisfactionVerdict {
    Met,
    AssumptionNotMet,
    NotMet,
    Undetermined,
    NoConstraint,
    NotRun,
}

/// The OMG `RequirementConstraintKind` of a constraint a requirement owns.
#[derive(Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum RequirementConstraintKind {
    Assumption,
    Requirement,
}

#[derive(Deserialize, TS)]
#[serde(tag = "status", rename_all = "kebab-case")]
pub enum NodeTyping {
    Absent,
    Resolved { types: Vec<TypeReference> },
    Partial { types: Vec<TypeReference> },
    Ambiguous { candidates: Vec<usize> },
    Unresolved,
    Unsupported,
    Recovery,
    Incomplete,
}

#[derive(Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct TypeReference {
    pub reference: usize,
    pub label: String,
}

#[derive(Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct Compartment {
    pub kind: CompartmentKind,
    pub provenance: CompartmentProvenance,
    pub members: Vec<usize>,
}

#[derive(Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum CompartmentKind {
    Subject,
    Actors,
    Stakeholders,
    Frames,
    Attributes,
    Parts,
    Ports,
    Items,
    Constraints,
    Requirements,
    Actions,
    States,
    Calculations,
    Connections,
    Interfaces,
    Occurrences,
    Allocations,
    Cases,
    UseCases,
    Analyses,
    Verifications,
    Views,
    Viewpoints,
    Renderings,
    Metadata,
    Members,
}

#[derive(Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum CompartmentProvenance {
    Direct,
    Inherited,
}

#[derive(Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DiagramRelationship {
    pub reference: usize,
    pub source: usize,
    pub kind: String,
    pub target: RelationshipTarget,
    pub provenance: Provenance,
    pub navigation: Option<usize>,
}

#[derive(Deserialize, TS)]
#[serde(untagged)]
pub enum RelationshipTarget {
    ResolvedNode {
        status: ResolvedStatus,
        node: usize,
    },
    ResolvedReference {
        status: ResolvedStatus,
        reference: usize,
    },
    Ambiguous {
        status: AmbiguousStatus,
        candidates: Vec<usize>,
    },
    Unresolved {
        status: UnresolvedStatus,
    },
    Unsupported {
        status: UnsupportedStatus,
    },
}

macro_rules! status {
    ($name:ident, $variant:ident, $wire:literal) => {
        #[derive(Deserialize, TS)]
        pub enum $name {
            #[serde(rename = $wire)]
            $variant,
        }
    };
}
status!(ResolvedStatus, Resolved, "resolved");
status!(AmbiguousStatus, Ambiguous, "ambiguous");
status!(UnresolvedStatus, Unresolved, "unresolved");
status!(UnsupportedStatus, Unsupported, "unsupported");

#[derive(Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DiagramEdge {
    pub reference: usize,
    pub source: usize,
    pub target: usize,
    pub origin: usize,
    pub kind: String,
    pub provenance: Provenance,
    pub navigation: Option<usize>,
}

#[derive(Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum Provenance {
    Authored,
    Implied,
}

#[derive(Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct RootsMetadata {
    pub roots: Vec<usize>,
}

/// A browser projects its exposed roots and the branches the client has opened; each row says how
/// it belongs to its parent and whether its own members are loaded, still to load, or absent.
#[derive(Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct BrowserMetadata {
    pub roots: Vec<usize>,
    pub rows: Vec<BrowserRow>,
}

#[derive(Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct BrowserRow {
    pub node: usize,
    /// The row's stable key: sent back with `spec42/diagram` to load this row's members.
    pub key: String,
    pub membership: Membership,
    pub members: BrowserMembers,
}

#[derive(Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum Membership {
    Owned,
    Inherited,
}

#[derive(Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum BrowserMembers {
    None,
    Loaded,
    Unloaded,
}

#[derive(Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct InterconnectionMetadata {
    pub parts: Vec<usize>,
    pub ports: Vec<usize>,
    pub connectors: Vec<usize>,
    /// Connectors grouped by the family of related port definitions their ends share, in
    /// family-name order; a connector in no family has no common port type.
    pub port_families: Vec<PortFamily>,
}

/// One port family: its naming (most general) types, every connector port type in it, and its
/// connector nodes.
#[derive(Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct PortFamily {
    pub general: Vec<TypeReference>,
    pub types: Vec<TypeReference>,
    pub connectors: Vec<usize>,
}

#[derive(Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ActionFlowMetadata {
    pub actions: Vec<usize>,
    pub control_nodes: Vec<usize>,
}

#[derive(Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct StateTransitionMetadata {
    pub states: Vec<usize>,
    pub initial_nodes: Vec<usize>,
    pub final_nodes: Vec<usize>,
}

#[derive(Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct SequenceMetadata {
    pub participants: Vec<usize>,
    pub messages: Vec<usize>,
}

/// How a Grid View arranges its exposed elements (SysML v2 9.2.20.2.5).
#[derive(Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum GridLayout {
    /// Rows are the source ends of the relationships between exposed elements, columns their
    /// target ends, and each cell one relationship.
    RelationshipMatrix,
    /// One row for each exposed element; no relationship joins two of them.
    ElementTable,
}

#[derive(Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct GridMetadata {
    pub layout: GridLayout,
    /// Node indexes, in exposure order.
    pub rows: Vec<usize>,
    /// Node indexes, in exposure order; empty for an element table.
    pub columns: Vec<usize>,
    pub cells: Vec<GridCell>,
    /// Whether a matrix lists every element its two exposures give an axis, related or not: an
    /// empty row or column is then an element without a trace.
    pub complete: bool,
}

/// One cell of a relationship matrix: the relationship edge from the `row` node to the `column`
/// node.
#[derive(Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct GridCell {
    pub row: usize,
    pub column: usize,
    /// Index into the projection's edges.
    pub edge: usize,
}

#[derive(Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct GeometryMetadata {
    pub elements: Vec<usize>,
    pub primitives: Vec<usize>,
}

macro_rules! marker_scene {
    ($( $scene:ident => ($kind:ident, $wire:literal) ),+ $(,)?) => {
        $(
            #[derive(Deserialize, TS)]
            #[serde(deny_unknown_fields)]
            pub struct $scene { pub kind: $kind }
            #[derive(Deserialize, TS)]
            pub enum $kind { #[serde(rename = $wire)] Value }
        )+
    };
}

marker_scene! {
    GeneralScene => (GeneralSceneKind, "general"),
    InterconnectionScene => (InterconnectionSceneKind, "interconnection"),
    ActionFlowScene => (ActionFlowSceneKind, "action-flow"),
    BrowserScene => (BrowserSceneKind, "browser"),
    GridScene => (GridSceneKind, "grid"),
    GeometryScene => (GeometrySceneKind, "geometry"),
}

/// An interaction (SysML 8.2.3.9). `node` is an index into the projection's nodes; every other
/// index is into a list of this scene.
#[derive(Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct SequenceScene {
    pub kind: SequenceSceneKind,
    pub lifelines: Vec<SequenceLifeline>,
    pub events: Vec<SequenceEvent>,
    /// In declaration order.
    pub messages: Vec<SequenceMessage>,
    /// The authored successions between two events, in declaration order.
    pub successions: Vec<SequenceSuccession>,
    /// The parts of the interaction's life (`timeslice`) that hold messages of their own.
    pub phases: Vec<SequencePhase>,
    /// The events from top to bottom.
    pub rows: Vec<SequenceRow>,
    /// Statements that cannot all hold.
    pub contradictions: Vec<SequenceContradiction>,
}
status!(SequenceSceneKind, Sequence, "sequence");

/// What a lifeline hangs from, which names the keyword its head is drawn with.
#[derive(Clone, Copy, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum SequenceHead {
    Part,
    Port,
    /// The subject and the actors of a case.
    Subject,
    Actor,
}

#[derive(Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct SequenceLifeline {
    pub node: usize,
    pub head: SequenceHead,
    /// On the lifeline of a port: the lifeline of the part that has it, which comes just before
    /// the lifelines of its ports.
    pub owner: Option<usize>,
}

#[derive(Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct SequenceEvent {
    /// `null` when a message names the part or port itself, and the model has no element for the
    /// event.
    pub node: Option<usize>,
    pub lifeline: usize,
    /// The events it comes right after. Two events have an order exactly when these, with those of
    /// the phases around them, lead from one to the other.
    pub follows: Vec<usize>,
}

#[derive(Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct SequenceMessage {
    pub node: usize,
    pub label: Option<String>,
    pub source: SequenceEndpoint,
    pub target: SequenceEndpoint,
    pub phase: Option<usize>,
    pub provenance: Provenance,
    pub navigation: usize,
}

#[derive(Deserialize, TS)]
#[serde(tag = "status", rename_all = "kebab-case")]
pub enum SequenceEndpoint {
    Resolved { event: usize },
    Ambiguous,
    Unresolved,
    Unsupported,
    OutsideLifeline,
}

#[derive(Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct SequenceSuccession {
    pub source: usize,
    pub target: usize,
    pub navigation: Option<usize>,
}

#[derive(Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct SequencePhase {
    pub node: usize,
    /// The phase that contains this one, which comes before it in the list.
    pub owner: Option<usize>,
    /// The phases with the same owner that it comes right after: all their events are before all of
    /// its own.
    pub follows: Vec<usize>,
}

/// One height of the drawing. Its position asserts nothing: rows that the model does not order
/// stand in declaration order.
#[derive(Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct SequenceRow {
    /// Both ends of a message, one event, or the ends of messages that cross in transit.
    pub events: Vec<usize>,
    pub phase: Option<usize>,
}

#[derive(Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct SequenceContradiction {
    /// The last declared statement of the cycle, which is left out of the order.
    pub closing: SequenceClosing,
    pub events: Vec<usize>,
}

#[derive(Deserialize, TS)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum SequenceClosing {
    Message {
        message: usize,
    },
    Succession {
        succession: usize,
    },
    /// A succession between phases, which has no line of its own.
    Phases,
}

#[derive(Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct StateTransitionScene {
    pub kind: StateTransitionSceneKind,
    pub frame: Option<StateFrame>,
    pub vertices: Vec<StateVertex>,
    pub transitions: Vec<StateTransition>,
}
status!(
    StateTransitionSceneKind,
    StateTransition,
    "state-transition"
);

#[derive(Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct StateFrame {
    pub id: String,
    pub label: String,
    pub navigation: usize,
}

#[derive(Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct StateVertex {
    pub id: String,
    pub label: String,
    pub kind: StateVertexKind,
    /// The index of the node this vertex draws.
    #[serde(default)]
    #[ts(optional)]
    pub node: Option<usize>,
    /// Present and `true` on a `parallel` state: its nested states are concurrent regions.
    #[serde(default)]
    #[ts(optional)]
    pub parallel: Option<bool>,
    pub navigation: usize,
}

#[derive(Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum StateVertexKind {
    Initial,
    State,
    Final,
}

#[derive(Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct StateTransition {
    pub id: String,
    /// The index of the node the transition was composed for: its transition usage, or the
    /// succession that names the initial state.
    #[serde(default)]
    #[ts(optional)]
    pub origin: Option<usize>,
    pub label: Option<String>,
    pub source: usize,
    pub target: usize,
    pub trigger: TransitionTrigger,
    pub guard: ProjectionFeature,
    pub effect: ProjectionFeature,
    pub provenance: Provenance,
    pub navigation: usize,
}

#[derive(Deserialize, TS)]
#[serde(tag = "status", rename_all = "kebab-case")]
pub enum TransitionTrigger {
    Absent,
    Accept {
        label: String,
        target: Option<TransitionTarget>,
        navigation: usize,
    },
    Unsupported {
        code: String,
        message: String,
    },
    Unresolved,
    Ambiguous,
}

#[derive(Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct TransitionTarget {
    pub id: String,
    pub label: String,
}

#[derive(Deserialize, TS)]
#[serde(tag = "status", rename_all = "kebab-case")]
pub enum ProjectionFeature {
    Absent,
    Supported { label: String, navigation: usize },
    Unsupported { code: String, message: String },
    Unresolved,
    Ambiguous,
    Recovery,
}
