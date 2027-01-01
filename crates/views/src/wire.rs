//! The view specification wire contract. TypeScript bindings are generated from these
//! declarations by `cargo run -p views --bin view_bindings`.
//!
//! The document carries settled facts only. Names are labels for display; they never identify an
//! element across publications. A filter condition keeps its typed structure so the renderer can
//! format it without parsing text.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::trace_wire::TraceKindName;

/// What one view usage specifies, as the view renderer draws it in the view's frame.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ViewSpecificationDocument {
    #[ts(type = "typeof import('./schemaVersion').VIEW_SPECIFICATION_SCHEMA_VERSION")]
    pub schema_version: u32,
    pub view: ElementLabel,
    /// The view definitions that directly type the view usage, in declaration order.
    pub definitions: Vec<ElementLabel>,
    pub rendering: RenderingSpec,
    /// Set for a General View rendered as a tree diagram that says whether to show compartments.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub tree: Option<TreeSpec>,
    /// The view's own `expose` members, in declaration order.
    pub exposures: Vec<ExposureSpec>,
    /// The `filter` conditions of the view and of the views and view definitions it specializes,
    /// the view's own first. Conditions written on an `expose` are on that exposure.
    pub filters: Vec<FilterSpec>,
    pub selection: SelectionSummary,
    /// Why the exposed set may be partial. Empty when every exposure and condition settled.
    pub obstacles: Vec<ExposureObstacle>,
}

/// What a tree diagram draws beside what every General View does.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TreeSpec {
    /// Whether the boxes have compartments beside their text.
    pub compartments: bool,
    /// Where each element that an `expose` names by itself is declared. Each is a box of its own,
    /// also when its owner is one.
    pub elements: Vec<SourceRef>,
    /// The trace relationships between `elements`.
    pub links: Vec<TreeLink>,
}

/// A trace relationship, with the reason above. The ends of a `dependency` or a `connection` have
/// no order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TreeLink {
    /// Its place in the elements of the tree.
    pub upper: usize,
    pub lower: usize,
    pub kind: TraceKindName,
    /// The declaration that states it, which may be inside a member of an end, as `frame c;` is in
    /// the objective of a use case.
    pub source: SourceRef,
}

/// An element as a person reads it, with where it is declared.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ElementLabel {
    /// The authored name; absent for an anonymous element.
    pub name: Option<String>,
    /// The authored short name (`<'R1'>`).
    pub short_name: Option<String>,
    /// The `::`-joined display path. A label, not an identity.
    pub qualified_name: Option<String>,
    pub source: Option<SourceRef>,
}

/// A declaration's location, for navigation from the frame.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SourceRef {
    pub uri: String,
    /// `[startLine, startCharacter, endLine, endCharacter]`, zero based.
    pub range: [u32; 4],
}

/// The rendering a view selects with a direct or inherited `render` member.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(tag = "status", rename_all = "kebab-case")]
pub enum RenderingSpec {
    /// The view selects no rendering; its view kind decides how it is drawn.
    None,
    Resolved {
        rendering: ElementLabel,
        /// The path of the rendering in SysML text, valid where the view is declared.
        path: String,
    },
    Unresolved,
    Ambiguous,
    Unsupported,
    Incomplete,
}

/// One `expose` member of the view.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ExposureSpec {
    pub target: ExposureTarget,
    /// `::*`: the target's visible members are exposed, not the target.
    pub wildcard: bool,
    /// `::**`: every member below the target is exposed as well.
    pub recursive: bool,
    /// How many elements the expose names before any condition.
    pub candidates: usize,
    /// How many remain after the expose's own bracketed conditions. Absent when the semantic
    /// model did not publish the exposure's group.
    pub selected: Option<usize>,
    /// How many of those the view finally exposes, after the view's conditions. Absent with
    /// `selected`.
    pub exposed: Option<usize>,
    /// The conditions written in brackets on this expose.
    pub filters: Vec<FilterSpec>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(tag = "status", rename_all = "kebab-case")]
pub enum ExposureTarget {
    Resolved {
        element: ElementLabel,
        /// The path of the element in SysML text, valid where the expose is written.
        path: String,
    },
    Ambiguous {
        candidates: Vec<ElementLabel>,
    },
    Unresolved,
    Unsupported,
}

/// One filter condition and where it is written.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct FilterSpec {
    /// The view, view definition or expose that owns the condition.
    pub owner: ElementLabel,
    pub origin: FilterOrigin,
    pub predicate: FilterPredicate,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum FilterOrigin {
    /// A `filter` member of the view itself.
    View,
    /// A `filter` member of a view or view definition the view specializes.
    Inherited,
    /// A bracketed condition on an `expose`.
    Expose,
}

/// A filter condition as the semantic model classified it.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum FilterPredicate {
    Boolean {
        value: bool,
    },
    /// `@M`: the candidate is annotated with metadata `M`, or is an element of metaclass `M`.
    Metadata {
        target: FilterTarget,
    },
    Compare {
        operator: ComparisonOperator,
        left: Box<FilterOperand>,
        right: Box<FilterOperand>,
    },
    /// A Boolean operand used as the whole condition.
    Truthy {
        operand: Box<FilterOperand>,
    },
    Not {
        operand: Box<FilterPredicate>,
    },
    And {
        left: Box<FilterPredicate>,
        right: Box<FilterPredicate>,
    },
    Or {
        left: Box<FilterPredicate>,
        right: Box<FilterPredicate>,
    },
    /// A condition shape the semantic model does not evaluate.
    Unsupported,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum ComparisonOperator {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(tag = "status", rename_all = "kebab-case")]
pub enum FilterTarget {
    Resolved {
        element: ElementLabel,
        /// The name of the element in SysML text, valid where the condition is written.
        spelling: String,
    },
    Ambiguous {
        candidates: Vec<ElementLabel>,
    },
    Unresolved,
    Unsupported,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum FilterOperand {
    Boolean {
        value: bool,
    },
    Integer {
        // i64 exceeds a JavaScript number's exact range; the binding says so.
        #[ts(type = "number")]
        value: i64,
    },
    Real {
        value: f64,
    },
    String {
        value: String,
    },
    /// A name that stands for the element it names (`StatusKind::tbc`).
    Element {
        element: ElementLabel,
        /// The name of the element in SysML text, valid where the condition is written.
        spelling: String,
    },
    /// A feature of a metadata definition, read on each candidate's annotation of it, or of a
    /// metaclass, read on the candidate itself.
    #[serde(rename_all = "camelCase")]
    MetadataFeature {
        metadata: ElementLabel,
        feature: ElementLabel,
        /// The name of the metadata in SysML text, valid where the condition is written.
        metadata_spelling: String,
        /// The name of the feature in SysML text, as a feature chain step.
        feature_spelling: String,
    },
    /// A name that did not settle to one element, or an operand shape the model does not read.
    Unsettled {
        target: FilterTarget,
    },
}

/// How the view's conditions decided the elements its exposes name.
///
/// Every count comes from a canonical query: `candidates` from the exposes' members,
/// `excluded`/`undecided` from the view's selection of each candidate, `exposed` from the view's
/// exposed elements. The renderer shows them; it never recomputes them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SelectionSummary {
    /// Distinct elements named by the view's exposes, before any condition.
    pub candidates: usize,
    /// Candidates the view's own and inherited conditions exclude.
    pub excluded: usize,
    /// Candidates the view's conditions could not decide.
    pub undecided: usize,
    /// Elements the view finally exposes.
    pub exposed: usize,
}

/// Why the exposed set may be partial; mirrors the semantic model's exposure obstacles.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum ExposureObstacle {
    ExposureUnresolved {
        exposure: ElementLabel,
    },
    ExposureAmbiguous {
        exposure: ElementLabel,
        candidates: Vec<ElementLabel>,
    },
    ExposureUnsupported {
        exposure: ElementLabel,
    },
    FilterUnresolved {
        candidate: ElementLabel,
    },
    FilterAmbiguous {
        candidate: ElementLabel,
        predicates: Vec<ElementLabel>,
    },
    FilterUnsupported {
        candidate: ElementLabel,
    },
}

/// `sysmvp/viewSpecification` parameters: the specification of one catalog view.
#[derive(Debug, Clone, PartialEq, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ViewSpecificationParams {
    /// A source document of the publication the handle came from.
    pub model_uri: String,
    /// A handle from `sysmvp/diagramViews` or `sysmvp/diagramPresentation` on the same
    /// publication.
    pub handle: String,
    /// The publication the handle and the product it accompanies came from. Required: a
    /// specification is only meaningful next to the product of the same publication.
    pub expected_model_digest: String,
}

/// `sysmvp/viewSpecification` result: what one catalog view exposes, filters and renders.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ViewSpecificationResult {
    pub model_digest: String,
    /// Absent for a default view, which no view usage declares, and when `error` says why.
    pub specification: Option<ViewSpecificationDocument>,
    pub error: Option<String>,
}
