//! The published contract of the traceability neighbourhood of one element.
//!
//! A trace answers two questions about an element: *why* it exists (what it performs, satisfies,
//! derives from) and *how* it is achieved (what realizes, satisfies or verifies it). Each
//! relationship family has one direction, fixed here from the specification, so that a chain that
//! goes up never turns back down. A relationship whose direction the specification does not give
//! (`dependency`, a connection with a project keyword) is lateral: it is *related*, never a reason.
//!
//! The answer is one level deep. A consumer that draws a tree asks again for the elements the
//! reader opens, so the cost of a trace is that of what is on screen, not of the whole model.

use crate::{ElementKind, SourceLocation, SymbolId};

/// The family of a trace relationship, in the order a reader meets them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TraceKind {
    /// `perform` of an action by a part (SysML 7.17.6).
    Perform,
    /// `exhibit` of a state by a part (SysML 7.18.4).
    Exhibit,
    /// An action or state that performs another as part of itself: `perform` in an action, or the
    /// `entry`, `do` or `exit` action of a state.
    Call,
    /// `include` of a use case.
    Include,
    /// `allocate a to b`: `b` is responsible for realizing `a` (SysML 7.15.1).
    Allocation,
    /// A dependency marked `#refinement`: the client is the more precise one (SysML 9.3.2.2.3).
    Refinement,
    /// `satisfy requirement by feature` (SysML 7.21.4).
    Satisfy,
    /// `not satisfy requirement by feature`.
    NotSatisfy,
    /// A `#derivation` connection: from each derived requirement to the original (SysML 9.6.2).
    Derivation,
    /// `frame` of a concern by a requirement (SysML 7.21.1).
    Frame,
    /// `verify` of a requirement by a verification case (SysML 7.24.2).
    Verification,
    /// A requirement that is a member of another one, or that another one requires.
    Subrequirement,
    /// An action that is a step of another one.
    Step,
    /// A usage of a definition.
    Usage,
    /// A usage that subsets or redefines another one.
    Specialization,
    /// A dependency without a meaning of its own (SysML 7.3.1).
    Dependency,
    /// A connection the author marked with a keyword (`#conflict connection`).
    Connection,
}

impl TraceKind {
    /// A stable kebab-case name.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Perform => "perform",
            Self::Exhibit => "exhibit",
            Self::Call => "call",
            Self::Include => "include",
            Self::Allocation => "allocation",
            Self::Refinement => "refinement",
            Self::Satisfy => "satisfy",
            Self::NotSatisfy => "not-satisfy",
            Self::Derivation => "derivation",
            Self::Frame => "frame",
            Self::Verification => "verification",
            Self::Subrequirement => "subrequirement",
            Self::Step => "step",
            Self::Usage => "usage",
            Self::Specialization => "specialization",
            Self::Dependency => "dependency",
            Self::Connection => "connection",
        }
    }
}

/// Which side of a trace a neighbour is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TraceSide {
    /// Where the element comes from.
    Why,
    /// What realizes, satisfies or verifies it.
    How,
}

/// The authored statement a neighbour is related by.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TraceRelation {
    pub kind: TraceKind,
    /// The relationship's own element, or `None` when the publication gives it none (`include u;`).
    pub identity: Option<SymbolId>,
    /// The keyword the author marked a lateral relationship with, without its `#`.
    pub keyword: Option<Box<str>>,
    pub location: SourceLocation,
}

/// What a trace relationship leads to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TraceTarget {
    Element(SymbolId),
    /// The authored end did not settle to one element. It is reported, not dropped: the author did
    /// state a relationship.
    Unresolved {
        authored: Box<str>,
    },
}

/// The role a lateral neighbour has in the relationship.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TraceLateralRole {
    /// The element depends on this one.
    Supplier,
    /// This one depends on the element.
    Client,
    /// The relationship has no direction.
    Peer,
}

/// Something a chain lacks, stated as a fact about the model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TraceGap {
    /// Nothing says why the element exists, and it is neither a concern, a use case nor a
    /// definition with usages.
    ChainStops,
    /// A requirement that nothing below it covers and no `satisfy` names.
    NotSatisfied,
    /// A requirement that nothing below it covers and no `verify` names.
    NotVerified,
}

/// One neighbour on the Why or How side of an element.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TraceNeighbour {
    pub relation: TraceRelation,
    pub target: TraceTarget,
    /// The feature chain the author reached the target through (`brakes.caliper`), when the end is
    /// a chain. It says in which context the relationship holds.
    pub path: Option<Box<str>>,
    /// The feature chain the author reached the element itself through: `satisfy r by car.engine`
    /// says something of `engine` in `car` only.
    pub own_path: Option<Box<str>>,
    /// The features through which the target is meant, when it is one of several: `car`, for the
    /// `engine` of `car.engine` that `Car` declares. The next level is asked for with them.
    pub within: Box<[SymbolId]>,
    /// The definition or general element that states the relationship, when it is inherited.
    pub via: Option<SymbolId>,
    /// Whether the target has neighbours of its own on the same side.
    pub continues: bool,
    /// What the chain lacks at the target.
    pub gaps: Box<[TraceGap]>,
}

/// One lateral neighbour of an element.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TraceLateral {
    pub relation: TraceRelation,
    pub target: TraceTarget,
    pub path: Option<Box<str>>,
    /// See [`TraceNeighbour::own_path`].
    pub own_path: Option<Box<str>>,
    pub via: Option<SymbolId>,
    pub role: TraceLateralRole,
}

/// The neighbours of an element on one side, and what the element itself lacks there.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TraceLevel {
    pub neighbours: Box<[TraceNeighbour]>,
    pub gaps: Box<[TraceGap]>,
}

/// What a trace is centred on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TraceFocus {
    Element(SymbolId),
    /// The author's cursor is on a statement such as `satisfy a by b`, which relates elements and
    /// is not one a trace starts from. Its ends are the neighbours.
    Relation(TraceRelation),
}

/// A definition that types an element.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TraceType {
    pub identity: SymbolId,
    pub location: SourceLocation,
}

/// How the notation relates an element to one it specializes (SysML 7.6.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum TraceGeneralKind {
    /// `:>` of a definition.
    Specializes,
    /// `:>` of a usage.
    Subsets,
    /// `:>>`.
    Redefines,
    /// `::>`.
    References,
}

/// An element that another one specializes by what its author wrote.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TraceGeneral {
    pub kind: TraceGeneralKind,
    pub identity: SymbolId,
    /// Its owner, when both elements have the same name and only the owner tells them apart.
    pub owner: Option<SymbolId>,
    pub location: SourceLocation,
}

/// How a trace presents one element: what identifies it to a reader.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TraceElement {
    pub identity: SymbolId,
    pub kind: ElementKind,
    pub name: Option<Box<str>>,
    pub short_name: Option<Box<str>>,
    /// The definitions the author typed it by.
    pub types: Box<[TraceType]>,
    /// The first `doc` of the element or, when it has none, of what it specializes.
    pub documentation: Option<crate::TextId>,
    /// The names of its owners, outermost first.
    pub owners: Box<[Box<str>]>,
    pub location: SourceLocation,
}

/// How far a trace view goes on one side.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum TraceDepth {
    /// To the end of every chain.
    All,
    /// This many levels away at most.
    Levels(u32),
}

/// The part of an element's trace a view shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TraceScope {
    pub why: Option<TraceDepth>,
    pub how: Option<TraceDepth>,
    /// The elements related to the element itself, without a trace of their own.
    pub related: bool,
}

/// An element that the trace of another one reaches. It may be on more than one side.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TraceReach {
    pub identity: SymbolId,
    /// The fewest levels up to it.
    pub why: Option<u32>,
    /// The fewest levels down to it.
    pub how: Option<u32>,
    pub related: bool,
    /// Whether a qualified name reaches it, so that a view can expose it.
    pub named: bool,
}

impl TraceScope {
    pub fn holds(&self, reach: &TraceReach) -> bool {
        let within = |depth: Option<TraceDepth>, level: Option<u32>| match (depth, level) {
            (Some(TraceDepth::All), Some(_)) => true,
            (Some(TraceDepth::Levels(levels)), Some(level)) => level <= levels,
            _ => false,
        };
        within(self.why, reach.why)
            || within(self.how, reach.how)
            || (self.related && reach.related)
    }
}

/// A trace relationship between two elements of a set, with the reason in `upper`. The ends of a
/// lateral one have no order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TraceTie {
    pub lower: SymbolId,
    pub upper: SymbolId,
    pub kind: TraceKind,
    /// The declaration that states it: `frame c;` in the objective of a use case. The first one,
    /// where several do.
    pub location: SourceLocation,
}
