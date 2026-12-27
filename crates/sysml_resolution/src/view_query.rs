//! Canonical `ViewUsage::exposedElement` projection.

use std::collections::BTreeMap;

use crate::SymbolId;

/// The exposed elements of one view after applying all effective view filters.
///
/// `elements` is deduplicated and ordered by canonical symbol identity. Obstacles are retained in
/// canonical order alongside the usable subset, so a consumer can present partial results without
/// describing them as complete.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ViewExposedElements {
    pub view: SymbolId,
    pub elements: Box<[SymbolId]>,
    /// The elements exposed only as members another exposed element inherits: `expose Plant::**`
    /// reaches the features `Plant::pump` has from its type. A view that draws the inheriting
    /// element draws them inside it.
    pub inherited_within: Box<[SymbolId]>,
    /// How each exposed element is named: the elements an `expose` goes through to it, outermost
    /// first (`prototype` and `jug` of `prototype.jug.supply`), one list for each way. A list is
    /// empty where the element is named on its own.
    pub reached_through: BTreeMap<SymbolId, Box<[Box<[SymbolId]>]>>,
    /// The namespaces whose members a wildcard (`::*` or `::**`) exposure exposes, ordered by
    /// canonical symbol identity. An element added to one of them is a candidate of the view.
    pub namespaces: Box<[SymbolId]>,
    pub obstacles: Box<[ViewExposureObstacle]>,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum ViewExposureObstacle {
    ExposureUnresolved {
        exposure: SymbolId,
    },
    ExposureAmbiguous {
        exposure: SymbolId,
        candidates: Box<[SymbolId]>,
    },
    ExposureUnsupported {
        exposure: SymbolId,
    },
    FilterUnresolved {
        candidate: SymbolId,
    },
    FilterAmbiguous {
        candidate: SymbolId,
        predicates: Box<[SymbolId]>,
    },
    FilterUnsupported {
        candidate: SymbolId,
    },
}

/// What a view usage specifies before any candidate is evaluated: its `expose` members, each
/// with the elements it names, and the `filter` conditions that select among them.
///
/// This is the semantic input of a view renderer. The facts are settled by the publication;
/// a consumer reads them instead of re-reading the source. Which candidates finally pass is the
/// canonical [`ViewExposedElements`] answer, and the rendering is `view_rendering`; both stay
/// one query each so no consumer evaluates a filter a second way.
#[derive(Debug, Clone, PartialEq)]
pub struct ViewSpecification {
    pub view: SymbolId,
    /// The view's own `expose` members, in declaration order.
    pub exposures: Box<[ViewExposure]>,
    /// Every `filter` condition that applies to the view's candidates: the view's own first,
    /// then those of the views and view definitions it specializes, breadth first.
    pub filters: Box<[ViewFilterCondition]>,
}

/// One `expose` member of a view.
#[derive(Debug, Clone, PartialEq)]
pub struct ViewExposure {
    pub exposure: SymbolId,
    pub target: ViewExposureTarget,
    /// `::*`: the target's visible members are exposed, not the target.
    pub wildcard: bool,
    /// `::**`: every member below the target is exposed as well.
    pub recursive: bool,
    /// The candidates this expose names before any filter, in canonical identity order.
    pub members: Box<[SymbolId]>,
    /// The bracketed conditions written on this expose (`expose X::**[@Safety]`).
    pub filters: Box<[ViewFilterCondition]>,
}

/// The settled target of one `expose`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ViewExposureTarget {
    Resolved(SymbolId),
    Ambiguous(Box<[SymbolId]>),
    Unresolved,
    /// The expose has no single target reference, or names an alias with `::*`/`::**`.
    Unsupported,
}

/// One authored `filter` condition, with the element it is written in.
#[derive(Debug, Clone, PartialEq)]
pub struct ViewFilterCondition {
    /// The view, view definition or expose that owns the condition.
    pub owner: SymbolId,
    pub source: ViewFilterSource,
    pub location: Option<crate::SourceLocation>,
    pub predicate: ViewFilterPredicate,
}

/// Where a filter condition is written, relative to the view the specification is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewFilterSource {
    /// A `filter` member of the view itself.
    View,
    /// A `filter` member of a view definition or view the view specializes.
    Inherited,
    /// A bracketed condition on one of the view's `expose` members.
    Expose,
}

/// A filter condition as the semantic model classified it.
#[derive(Debug, Clone, PartialEq)]
pub enum ViewFilterPredicate {
    Boolean(bool),
    /// `@M`: the candidate has metadata `M`, or is an element of metaclass `M`.
    Metadata(ViewFilterTarget),
    /// `a == b`, `a != b`, `a < b`, `a <= b`, `a > b`, `a >= b`.
    Compare(ViewFilterComparison, ViewFilterOperand, ViewFilterOperand),
    /// A Boolean operand used as the whole condition (`(as Safety).isMandatory`).
    Truthy(ViewFilterOperand),
    Not(Box<ViewFilterPredicate>),
    And(Box<ViewFilterPredicate>, Box<ViewFilterPredicate>),
    Or(Box<ViewFilterPredicate>, Box<ViewFilterPredicate>),
    /// A condition shape the semantic model does not evaluate.
    Unsupported,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewFilterComparison {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

/// The settled target of a name in a filter condition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ViewFilterTarget {
    Resolved(SymbolId),
    Ambiguous(Box<[SymbolId]>),
    Unresolved,
    Unsupported,
}

/// One operand of a filter comparison.
#[derive(Debug, Clone, PartialEq)]
pub enum ViewFilterOperand {
    Boolean(bool),
    Integer(i64),
    Real(f64),
    String(Box<str>),
    /// A name that stands for the element it names (`StatusKind::tbc`).
    Element(SymbolId),
    /// A feature of a metadata definition, read on each candidate's annotation of it
    /// (`Safety::isMandatory`, `(as Safety).isMandatory`).
    MetadataFeature {
        metadata: SymbolId,
        feature: SymbolId,
    },
    /// A name that did not settle to one element, or an operand shape the model does not read.
    Unsettled(ViewFilterTarget),
}
