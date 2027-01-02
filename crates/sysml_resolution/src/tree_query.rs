//! The published contract of the model tree: what each namespace declares, one level at a time.

use crate::{ElementKind, FeatureDirection, MembershipRole, SourceLocation, SymbolId, TextRange};

/// Which elements a tree lists: what a modeller names or relates, and what `self` adds or leaves
/// out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct TreeContent {
    /// Also lists what only supports the others: imports, exposures, comments and documentation,
    /// successions, annotations and the `entry;` of a state.
    pub support: bool,
    /// Lists only these kinds, what owns them, and what supports them. Metadata includes its
    /// annotations.
    pub kinds: TreeKinds,
}

impl TreeContent {
    pub const EVERYTHING: Self = Self {
        support: true,
        kinds: TreeKinds(0),
    };
}

/// The kinds a reader tells apart, each with its definitions and usages.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TreeKind {
    Packages,
    Parts,
    /// Items and occurrences.
    Items,
    /// Attributes and enumerations.
    Attributes,
    Ports,
    /// What relates two elements of the structure: connections, interfaces, bindings,
    /// allocations and dependencies.
    Connections,
    /// Flows and messages.
    Flows,
    /// Actions and what controls them.
    Actions,
    /// States and transitions.
    States,
    /// Calculations and constraints.
    Calculations,
    /// Requirements and concerns, and what satisfies them.
    Requirements,
    UseCases,
    /// Analysis and verification cases, and cases of no other kind.
    Cases,
    /// Actors and stakeholders, whatever they are declared as.
    People,
    /// Views, viewpoints and renderings.
    Views,
    Metadata,
}

/// A set of kinds. An empty one stands for all of them, those without a [`TreeKind`] included.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct TreeKinds(u32);

impl TreeKinds {
    pub fn is_empty(self) -> bool {
        self.0 == 0
    }

    pub fn contains(self, kind: TreeKind) -> bool {
        self.0 & (1 << kind as u32) != 0
    }
}

impl FromIterator<TreeKind> for TreeKinds {
    fn from_iter<I: IntoIterator<Item = TreeKind>>(kinds: I) -> Self {
        Self(
            kinds
                .into_iter()
                .fold(0, |set, kind| set | (1 << kind as u32)),
        )
    }
}

impl TreeKind {
    /// The kind of an element, or `None` for a parameter or a KerML element.
    pub(crate) fn of(kind: ElementKind, role: Option<MembershipRole>) -> Option<Self> {
        use ElementKind as K;
        if matches!(
            role,
            Some(MembershipRole::Actor | MembershipRole::Stakeholder)
        ) {
            return Some(Self::People);
        }
        Some(match kind {
            K::Namespace | K::Package | K::LibraryPackage => Self::Packages,
            K::PartDefinition | K::PartUsage => Self::Parts,
            K::ItemDefinition | K::ItemUsage | K::OccurrenceDefinition | K::OccurrenceUsage => {
                Self::Items
            }
            K::AttributeDefinition
            | K::AttributeUsage
            | K::EnumerationDefinition
            | K::EnumerationUsage => Self::Attributes,
            K::PortDefinition | K::PortUsage => Self::Ports,
            K::ConnectionDefinition
            | K::ConnectionUsage
            | K::InterfaceDefinition
            | K::InterfaceUsage
            | K::AllocationDefinition
            | K::AllocationUsage
            | K::BindingConnectorAsUsage
            | K::BindingConnector
            | K::Connector
            | K::Dependency => Self::Connections,
            K::FlowConnectionDefinition | K::FlowConnectionUsage | K::SuccessionFlowUsage => {
                Self::Flows
            }
            K::ActionDefinition
            | K::ActionUsage
            | K::PerformActionUsage
            | K::AcceptActionUsage
            | K::SendActionUsage
            | K::AssignmentActionUsage
            | K::TerminateActionUsage
            | K::IfActionUsage
            | K::WhileLoopActionUsage
            | K::ForLoopActionUsage
            | K::ControlNode
            | K::DecisionNode
            | K::MergeNode
            | K::ForkNode
            | K::JoinNode => Self::Actions,
            K::StateDefinition | K::StateUsage | K::ExhibitStateUsage | K::TransitionUsage => {
                Self::States
            }
            K::CalculationDefinition
            | K::CalculationUsage
            | K::ConstraintDefinition
            | K::ConstraintUsage
            | K::AssertConstraintUsage => Self::Calculations,
            K::RequirementDefinition
            | K::RequirementUsage
            | K::ConcernDefinition
            | K::ConcernUsage
            | K::SatisfyRequirementUsage => Self::Requirements,
            K::UseCaseDefinition | K::UseCaseUsage => Self::UseCases,
            K::CaseDefinition
            | K::CaseUsage
            | K::AnalysisCaseDefinition
            | K::AnalysisCaseUsage
            | K::VerificationCaseDefinition
            | K::VerificationCaseUsage => Self::Cases,
            K::ViewDefinition
            | K::ViewUsage
            | K::ViewpointDefinition
            | K::ViewpointUsage
            | K::RenderingDefinition
            | K::RenderingUsage => Self::Views,
            K::MetadataDefinition | K::MetadataUsage | K::MetadataFeature => Self::Metadata,
            _ => return None,
        })
    }
}

/// Where a tree lists an element.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TreePath {
    /// Whether the elements belong to a library and not to the workspace.
    pub is_library: bool,
    /// The element and what owns it, the outermost first. Never empty.
    pub elements: Box<[TreeElement]>,
}

/// One element of the tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TreeElement {
    pub identity: SymbolId,
    /// A redefinition that states no kind (`:>> mass = 2;`) has the kind of what it redefines.
    pub kind: ElementKind,
    /// The role the element plays in its owner.
    pub role: Option<MembershipRole>,
    /// Whether the author gave the element a name or a short name of its own. A `perform a` has
    /// the effective name of `a` and is not named.
    pub is_named: bool,
    /// The effective name.
    pub name: Option<Box<str>>,
    pub short_name: Option<Box<str>>,
    /// The definitions the author typed the element by.
    pub types: Box<[SymbolId]>,
    /// Whether the author typed a port by a conjugate (`~P`).
    pub is_conjugated: bool,
    /// Whether the author wrote `ref`.
    pub is_reference: bool,
    /// Whether the author declared a flow with `message`.
    pub is_message: bool,
    pub direction: Option<FeatureDirection>,
    /// The element's name, or its declaration when it has none.
    pub location: SourceLocation,
    /// The whole declaration, in the same document.
    pub declaration_range: TextRange,
    /// Whether the tree lists a member of this element.
    pub has_members: bool,
    /// Whether the element is of none of the kinds asked for, and shows only where one is.
    pub is_context: bool,
}
