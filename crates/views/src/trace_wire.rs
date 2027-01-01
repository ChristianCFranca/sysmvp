//! The Traceability Tree wire contract. TypeScript bindings are generated from these declarations
//! by `cargo run -p views --bin view_bindings`.
//!
//! An answer is one level deep: a client asks for the elements its reader opens. An element token
//! identifies the same element in a later publication, as long as it is still declared.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::wire::SourceRef;

/// `sysmvp/traceFocus` parameters: the trace of the element at a cursor, or of a known element.
#[derive(Debug, Clone, PartialEq, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TraceFocusParams {
    /// A document of the project to read.
    pub model_uri: String,
    /// The project a library document was opened from, when `modelUri` belongs to several.
    #[serde(default)]
    #[ts(optional)]
    pub project_uri: Option<String>,
    pub at: TraceAt,
}

#[derive(Debug, Clone, PartialEq, Deserialize, TS)]
#[serde(tag = "by", rename_all = "kebab-case", deny_unknown_fields)]
pub enum TraceAt {
    /// Zero-based position in `modelUri`, in UTF-16 units.
    Position {
        line: u32,
        character: u32,
    },
    Element {
        token: String,
    },
}

/// `sysmvp/traceFocus` result.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TraceFocusResult {
    /// Changes whenever the model does. Levels of different digests must not be mixed.
    pub model_digest: String,
    /// Absent in the blank space of a package, and when the element is no longer declared.
    pub focus: Option<TraceFocusDocument>,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TraceFocusDocument {
    pub element: TraceElementLabel,
    /// Set when the focus is a statement such as `satisfy a by b`; `why` and `how` are its ends.
    pub relation: Option<TraceRelationLabel>,
    /// What the author wrote that the element specializes.
    pub generals: Vec<TraceGeneralLabel>,
    pub why: TraceLevelDocument,
    pub how: TraceLevelDocument,
    pub related: Vec<TraceRelatedRow>,
}

/// `sysmvp/traceLevels` parameters: the next level below some elements, all on one side.
#[derive(Debug, Clone, PartialEq, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TraceLevelsParams {
    pub model_uri: String,
    #[serde(default)]
    #[ts(optional)]
    pub project_uri: Option<String>,
    pub side: TraceSideName,
    pub elements: Vec<TracePlace>,
}

/// An element, and where it is meant when it is one of several: the `engine` of `car`.
#[derive(Debug, Clone, PartialEq, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TracePlace {
    pub token: String,
    /// As the row of the element gives it.
    pub within: Vec<String>,
}

/// `sysmvp/traceLevels` result, one level per requested element and in the same order.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TraceLevelsResult {
    pub model_digest: String,
    pub levels: Vec<TraceLevelDocument>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum TraceSideName {
    Why,
    How,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TraceLevelDocument {
    pub rows: Vec<TraceRow>,
    /// Neighbours beyond the size limit of one level, for each kind of relationship.
    pub omitted: usize,
    /// What the element itself lacks on this side.
    pub gaps: Vec<TraceGapName>,
}

/// One neighbour on the Why or How side.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TraceRow {
    pub relation: TraceRelationLabel,
    pub target: TraceTargetLabel,
    /// The feature chain the author reached the target through.
    pub path: Option<String>,
    /// The feature chain the author reached the element itself through: the relationship holds in
    /// that context only.
    pub own_path: Option<String>,
    /// The tokens of the features through which the target is meant, when it is one of several.
    /// The level below this row is asked for with them.
    pub within: Vec<String>,
    /// The definition or general element that states the relationship, when it is inherited.
    pub via: Option<String>,
    /// Whether the target has neighbours of its own on the same side.
    pub continues: bool,
    pub gaps: Vec<TraceGapName>,
}

/// One neighbour the model relates without saying which one is the reason.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TraceRelatedRow {
    pub relation: TraceRelationLabel,
    pub target: TraceTargetLabel,
    pub path: Option<String>,
    pub own_path: Option<String>,
    pub via: Option<String>,
    pub role: TraceRole,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TraceRelationLabel {
    pub kind: TraceKindName,
    /// The keyword the author marked the relationship with, without its `#`.
    pub keyword: Option<String>,
    pub source: SourceRef,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(tag = "status", rename_all = "kebab-case")]
pub enum TraceTargetLabel {
    Resolved {
        element: TraceElementLabel,
    },
    /// The authored name does not settle to one element.
    Unresolved {
        authored: String,
    },
}

/// How the notation relates an element to a general one: `:>`, `:>>` or `::>`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum TraceGeneralName {
    Specializes,
    Subsets,
    Redefines,
    References,
}

/// An element that another one specializes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TraceGeneralLabel {
    pub relation: TraceGeneralName,
    pub token: String,
    /// Its name as the source writes it, after its owner's when the specific one has the same.
    pub name: String,
    pub source: SourceRef,
}

/// A definition that types an element.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TraceTypeLabel {
    /// Its name as the source writes it: `Pump`, `'Stuck Shut'`.
    pub name: String,
    pub source: SourceRef,
}

/// An element as a trace shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TraceElementLabel {
    pub token: String,
    /// How the notation spells the kind: `part def`, `use case`.
    pub kind: String,
    pub name: Option<String>,
    pub short_name: Option<String>,
    pub types: Vec<TraceTypeLabel>,
    pub doc: Option<String>,
    /// The names of its owners, outermost first.
    pub owners: Vec<String>,
    /// Whether it is a package, which has no trace of its own.
    pub is_package: bool,
    /// Whether a chain is expected to end at it: a concern or a use case.
    pub is_origin: bool,
    pub source: SourceRef,
}

/// `sysmvp/traceScope` parameters: the element a traceability view would be of.
#[derive(Debug, Clone, PartialEq, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TraceScopeParams {
    pub model_uri: String,
    #[serde(default)]
    #[ts(optional)]
    pub project_uri: Option<String>,
    pub at: TraceAt,
}

/// `sysmvp/traceScope` result.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TraceScopeResult {
    pub model_digest: String,
    /// Absent where there is no element, or only a statement that relates others.
    pub scope: Option<TraceScopeDocument>,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TraceScopeDocument {
    pub element: TraceElementLabel,
    /// The name the view takes unless another is given. Absent when no view of the element can be
    /// declared: it has no qualified name, or belongs to a library.
    pub view_name: Option<String>,
    /// Every element the whole trace reaches, so that a client counts a choice without asking.
    pub reach: Vec<TraceReachDocument>,
}

/// How far an element is from the one the view is of. It can be on more than one side.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TraceReachDocument {
    /// The fewest levels up to it.
    pub why: Option<u32>,
    /// The fewest levels down to it.
    pub how: Option<u32>,
    pub related: bool,
    /// Whether a view can expose it. An element without a name cannot be.
    pub named: bool,
}

/// `sysmvp/traceView` parameters: the traceability view to declare in the model.
#[derive(Debug, Clone, PartialEq, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TraceViewParams {
    pub model_uri: String,
    #[serde(default)]
    #[ts(optional)]
    pub project_uri: Option<String>,
    /// That of the `sysmvp/traceScope` answer the choice was made from.
    pub model_digest: String,
    pub token: String,
    /// Empty for the name the answer proposed.
    pub name: String,
    pub why: TraceDepthChoice,
    pub how: TraceDepthChoice,
    pub related: bool,
    /// Whether the boxes have all their compartments, or only their name and text.
    pub compartments: bool,
}

/// How much of one side of a trace a view shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, TS)]
#[serde(tag = "show", rename_all = "kebab-case", deny_unknown_fields)]
pub enum TraceDepthChoice {
    Nothing,
    Everything,
    Levels { count: u32 },
}

/// `sysmvp/traceView` result.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TraceViewResult {
    /// The qualified name of the declared view, as the view catalog has it.
    pub view: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum TraceKindName {
    Perform,
    Exhibit,
    Call,
    Include,
    Allocation,
    Refinement,
    Satisfy,
    NotSatisfy,
    Derivation,
    Frame,
    Verification,
    Subrequirement,
    Step,
    Usage,
    Specialization,
    Dependency,
    Connection,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum TraceGapName {
    ChainStops,
    NotSatisfied,
    NotVerified,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum TraceRole {
    Supplier,
    Client,
    Peer,
}
