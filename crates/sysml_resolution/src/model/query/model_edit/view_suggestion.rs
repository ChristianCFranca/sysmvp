//! The standard views that fit an element, and the view an `AddView` edit declares for one.
//!
//! A novice should not have to know which view definition shows an element, what to expose or
//! what to render. Each element kind has views that fit it, and a view is placed right after its
//! subject, in the same namespace. Only standard SysML is written: the
//! satisfaction matrix is suggested only where its rendering library is already in use.

use super::{EditRefusal, NewMember, SemanticModel};
use crate::model::query::trace::TraceIndex;
use crate::model::{DeclarationId, DeclarationKind};
use crate::{DiagramViewKind, ElementKind, SymbolId};

/// A view that fits an element of some kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum SuggestedView {
    /// A package's members, in a General View.
    PackageContents,
    /// The requirements a package holds, as a Grid View rendered as an element table: the tabular
    /// view is one of those a Grid View generalizes (SysML 9.2.20.2.5).
    RequirementsTable,
    /// The members of a package without requirements, in the same table.
    ContentsTable,
    /// Which features of a package satisfy the requirements in it, as a satisfaction matrix.
    SatisfactionMatrix,
    /// How the elements of a package trace to those of the package `with`, which may be itself, as
    /// the relationship matrix of a Grid View with two `expose`.
    TraceabilityMatrix { with: SymbolId },
    /// A requirement with its text, its subject and what it holds, in a General View.
    Requirement,
    /// A concern with its text, its subject and its stakeholders, in a General View.
    Concern,
    /// A use case with its actors, subject and included cases, in a General View.
    UseCase,
    /// A part and everything it holds, in a General View.
    PartStructure,
    /// A part's nested parts, ports and connections, in an Interconnection View.
    PartInterconnection,
    /// A state machine, in a State Transition View.
    StateMachine,
    /// The steps and flows of an action, a calculation or a case, in an Action Flow View.
    ActionFlow,
    /// The lifelines of an occurrence or a use case and the messages between them, in a Sequence
    /// View.
    Interaction,
}

/// How a view exposes its subject.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Exposure {
    /// `expose X;`
    Element,
    /// `expose X::*;`: its members.
    Members,
    /// `expose X::**;`: it and everything it holds.
    Recursive,
}

impl SuggestedView {
    /// The kind of view, from the standard view definition that types it.
    pub fn kind(self) -> DiagramViewKind {
        match self {
            Self::PackageContents
            | Self::Requirement
            | Self::Concern
            | Self::UseCase
            | Self::PartStructure => DiagramViewKind::General,
            Self::RequirementsTable
            | Self::ContentsTable
            | Self::SatisfactionMatrix
            | Self::TraceabilityMatrix { .. } => DiagramViewKind::Grid,
            Self::PartInterconnection => DiagramViewKind::Interconnection,
            Self::StateMachine => DiagramViewKind::StateTransition,
            Self::ActionFlow => DiagramViewKind::ActionFlow,
            Self::Interaction => DiagramViewKind::Sequence,
        }
    }

    /// What the view shows, as a menu names it.
    pub fn label(self) -> &'static str {
        match self {
            Self::PackageContents => "General View of its contents",
            Self::RequirementsTable => "Requirements table",
            Self::ContentsTable => "Table of its contents",
            Self::SatisfactionMatrix => "Satisfaction matrix",
            Self::TraceabilityMatrix { .. } => "Traceability matrix",
            Self::Requirement => "General View of the requirement",
            Self::Concern => "General View of the concern",
            Self::UseCase => "General View of the use case",
            Self::PartStructure => "General View of its structure",
            Self::PartInterconnection => "Interconnection View",
            Self::StateMachine => "State Transition View",
            Self::ActionFlow => "Action Flow View",
            Self::Interaction => "Sequence View",
        }
    }

    /// Ends the derived view name: `vehicle` + `Structure`.
    fn suffix(self) -> &'static str {
        match self {
            Self::PackageContents => "Contents",
            Self::RequirementsTable | Self::ContentsTable => "Table",
            Self::SatisfactionMatrix => "Matrix",
            Self::TraceabilityMatrix { .. } => "Trace",
            Self::Requirement | Self::Concern | Self::UseCase => "View",
            Self::PartStructure => "Structure",
            Self::PartInterconnection => "Connections",
            Self::StateMachine => "States",
            Self::ActionFlow => "Flow",
            Self::Interaction => "Sequence",
        }
    }

    fn definition(self) -> &'static str {
        match self.kind() {
            DiagramViewKind::General => "StandardViewDefinitions::GeneralView",
            DiagramViewKind::Interconnection => "StandardViewDefinitions::InterconnectionView",
            DiagramViewKind::ActionFlow => "StandardViewDefinitions::ActionFlowView",
            DiagramViewKind::StateTransition => "StandardViewDefinitions::StateTransitionView",
            DiagramViewKind::Sequence => "StandardViewDefinitions::SequenceView",
            DiagramViewKind::Browser => "StandardViewDefinitions::BrowserView",
            DiagramViewKind::Grid => "StandardViewDefinitions::GridView",
            DiagramViewKind::Geometry => "StandardViewDefinitions::GeometryView",
        }
    }

    fn rendering(self) -> Option<&'static str> {
        match self {
            Self::RequirementsTable | Self::ContentsTable => Some("Views::asElementTable"),
            Self::SatisfactionMatrix => Some("SysMVPViewRenderings::asSatisfactionMatrix"),
            _ => None,
        }
    }

    fn exposure(self) -> Exposure {
        match self {
            Self::PackageContents
            | Self::RequirementsTable
            | Self::ContentsTable
            | Self::TraceabilityMatrix { .. } => Exposure::Members,
            Self::SatisfactionMatrix
            | Self::Requirement
            | Self::Concern
            | Self::UseCase
            | Self::PartStructure => Exposure::Recursive,
            Self::PartInterconnection
            | Self::StateMachine
            | Self::ActionFlow
            | Self::Interaction => Exposure::Element,
        }
    }

    /// The views that fit an element of `kind`, in the order a menu offers them. Kinds are
    /// matched exactly, not by conformance: views, renderings and connections are parts too in
    /// SysML, and a calculation is an action. An `exhibit state` is a state and a `perform`
    /// action an action. A package also has the traceability matrices its model gives it.
    fn fitting(kind: ElementKind) -> &'static [Self] {
        match kind {
            ElementKind::Package => &[
                Self::RequirementsTable,
                Self::ContentsTable,
                Self::SatisfactionMatrix,
                Self::PackageContents,
            ],
            ElementKind::RequirementDefinition | ElementKind::RequirementUsage => {
                &[Self::Requirement]
            }
            ElementKind::ConcernDefinition | ElementKind::ConcernUsage => &[Self::Concern],
            ElementKind::UseCaseDefinition | ElementKind::UseCaseUsage => {
                &[Self::UseCase, Self::ActionFlow, Self::Interaction]
            }
            // Each is an action whose box holds an action flow (SysML 8.2.3.19, 8.2.3.22 to
            // 8.2.3.24).
            ElementKind::CalculationDefinition
            | ElementKind::CalculationUsage
            | ElementKind::CaseDefinition
            | ElementKind::CaseUsage
            | ElementKind::AnalysisCaseDefinition
            | ElementKind::AnalysisCaseUsage
            | ElementKind::VerificationCaseDefinition
            | ElementKind::VerificationCaseUsage => &[Self::ActionFlow],
            ElementKind::OccurrenceDefinition | ElementKind::OccurrenceUsage => {
                &[Self::Interaction]
            }
            ElementKind::PartDefinition | ElementKind::PartUsage => {
                &[Self::PartInterconnection, Self::PartStructure]
            }
            ElementKind::StateDefinition
            | ElementKind::StateUsage
            | ElementKind::ExhibitStateUsage => &[Self::StateMachine],
            ElementKind::ActionDefinition
            | ElementKind::ActionUsage
            | ElementKind::PerformActionUsage => &[Self::ActionFlow],
            _ => &[],
        }
    }
}

/// A view that fits an element, and the authored view that already shows it that way, if any.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ViewSuggestion {
    pub view: SuggestedView,
    pub existing: Option<SymbolId>,
}

impl<D> SemanticModel<D> {
    /// The views that fit `subject`, a workspace element: none for a library element or a kind
    /// no standard view shows on its own.
    pub(crate) fn view_suggestions<'t>(
        &self,
        subject: SymbolId,
        trace: impl Fn() -> &'t TraceIndex,
    ) -> Box<[ViewSuggestion]> {
        let Ok(declaration) = self.editable_declaration(subject) else {
            return Box::default();
        };
        self.fitting_views(declaration, trace)
            .into_iter()
            .map(|view| ViewSuggestion {
                view,
                existing: self.existing_view(declaration, view),
            })
            .collect()
    }

    /// The views that fit `subject` and have something to show of it, in the order a menu offers
    /// them.
    fn fitting_views<'t>(
        &self,
        subject: DeclarationId,
        trace: impl Fn() -> &'t TraceIndex,
    ) -> Vec<SuggestedView> {
        let Some(kind) = self.view_subject_kind(subject) else {
            return Vec::new();
        };
        let mut views = SuggestedView::fitting(kind)
            .iter()
            .copied()
            .filter(|view| {
                self.view_fits(subject, *view)
                    && (*view != SuggestedView::SatisfactionMatrix
                        || self.holds_satisfaction(trace(), subject))
            })
            .collect::<Vec<_>>();
        if kind == ElementKind::Package {
            let matrices = self
                .traced_packages(trace(), subject)
                .into_iter()
                .filter_map(|traced| self.symbol_id(traced.package))
                .map(|with| SuggestedView::TraceabilityMatrix { with })
                .filter(|view| self.library_element(view.definition()).is_some());
            // The General View of the package stays last: it is the one every package has.
            let last = views.len().saturating_sub(1);
            views.splice(last..last, matrices);
        }
        views
    }

    /// Plan the `view` that shows `subject` as `view`, right after it. Named by `value`, or else
    /// after its subject.
    pub(super) fn plan_add_view<'t>(
        &self,
        subject: SymbolId,
        view: SuggestedView,
        value: Option<&str>,
        trace: impl Fn() -> &'t TraceIndex,
    ) -> Result<super::EditPlan, EditRefusal> {
        let declaration = self.editable_declaration(subject)?;
        if !self.fitting_views(declaration, &trace).contains(&view) {
            return Err(EditRefusal::NotSuggested);
        }
        if self.existing_view(declaration, view).is_some() {
            return Err(EditRefusal::ViewExists);
        }
        let (sibling, owner) = self.view_place(declaration);
        let name = match value.filter(|name| !name.is_empty()) {
            Some(name) => {
                self.check_name_in(owner, name, None)?;
                name.to_owned()
            }
            None => self.unused_view_name(owner, declaration, view)?,
        };
        let spell = |target| self.spelled_at(owner, target);
        let definition = self
            .library_element(view.definition())
            .ok_or(EditRefusal::Unresolved)?;
        let rendering = view
            .rendering()
            .map(|rendering| {
                self.library_element(rendering)
                    .ok_or(EditRefusal::Unresolved)
                    .and_then(spell)
            })
            .transpose()?;
        let expose = |element: DeclarationId, exposure| -> Result<Box<str>, EditRefusal> {
            let element = spell(element)?;
            Ok(match exposure {
                Exposure::Element => element,
                Exposure::Members => format!("{element}::*").into_boxed_str(),
                Exposure::Recursive => format!("{element}::**").into_boxed_str(),
            })
        };
        let exposes = if let SuggestedView::TraceabilityMatrix { with } = view {
            let with = self.declaration_of(with).ok_or(EditRefusal::Unresolved)?;
            let traced = self
                .traced_packages(trace(), declaration)
                .into_iter()
                .find(|traced| traced.package == with)
                .ok_or(EditRefusal::NotSuggested)?;
            let exposure = |nested| match nested {
                true => Exposure::Recursive,
                false => view.exposure(),
            };
            // The first `expose` gives the rows and the second the columns.
            [
                expose(declaration, exposure(traced.nested))?,
                expose(with, exposure(traced.with_nested))?,
            ]
            .into()
        } else {
            [expose(declaration, view.exposure())?].into()
        };
        let member = NewMember::View {
            name: name.clone().into_boxed_str(),
            documentation: None,
            definition: spell(definition)?,
            exposes,
            rendering,
            compartments: None,
        };
        let created = match owner {
            Some(owner) => self.created_name(owner, Some(&name)),
            None => Some(name.into_boxed_str()),
        };
        Ok(super::EditPlan::InsertAfter {
            sibling: self
                .declaration_extent(sibling)
                .ok_or(EditRefusal::Incomplete)?,
            member,
            created,
        })
    }

    /// The declaration a view of `subject` goes after, and the namespace it is declared in.
    ///
    /// Declared beside its subject, never inside it: a view inside a package it exposes the
    /// members of would show itself. A view is a package member: one declared in a definition or
    /// usage would be a feature of every occurrence of it, so the view of a nested element goes
    /// after the outermost element holding it, in their package.
    pub(super) fn view_place(
        &self,
        subject: DeclarationId,
    ) -> (DeclarationId, Option<DeclarationId>) {
        let mut sibling = subject;
        let mut owner = self.storage.declaration(subject).and_then(|d| d.owner);
        while let Some(current) = owner {
            let Some(held_by) = self.storage.declaration(current) else {
                break;
            };
            if matches!(
                held_by.kind,
                DeclarationKind::Namespace
                    | DeclarationKind::Package
                    | DeclarationKind::LibraryPackage
            ) {
                break;
            }
            sibling = current;
            owner = held_by.owner;
        }
        (sibling, owner)
    }

    /// The name of `target` in the text of a member of `owner`, or of the root namespace.
    pub(super) fn spelled_at(
        &self,
        owner: Option<DeclarationId>,
        target: DeclarationId,
    ) -> Result<Box<str>, EditRefusal> {
        match owner {
            Some(owner) => self.reference_spelling(owner, target),
            None => self.normative_qualified_name(target, 0).map(Into::into),
        }
        .ok_or(EditRefusal::Ambiguous)
    }

    /// Elements of a model without authored views to suggest views of: the top-level elements
    /// of its workspace documents and the members of top-level packages, those that some view
    /// fits and none shows yet, in source order, at most `limit`. Each with where its name is
    /// declared.
    pub(crate) fn suggested_view_subjects<'t>(
        &self,
        limit: usize,
        trace: impl Fn() -> &'t TraceIndex + Copy,
    ) -> Box<[(SymbolId, crate::SourceLocation)]> {
        let top_level = |id: DeclarationId| {
            self.storage.declaration(id).is_some_and(|declaration| {
                declaration.owner.is_none_or(|owner| {
                    self.storage
                        .declaration(owner)
                        .is_some_and(|owner| owner.kind == DeclarationKind::Namespace)
                })
            })
        };
        // Workspace documents only, so the bundled libraries are never walked.
        let workspace = (0..self.storage.documents.len())
            .filter_map(|index| crate::model::DocumentIdx::from_index(index).ok())
            .filter(|document| {
                self.storage
                    .document(*document)
                    .is_some_and(|record| record.role == source_identity::SourceRole::Workspace)
            })
            .flat_map(|document| {
                self.documents
                    .document_declarations(document)
                    .iter()
                    .copied()
            })
            .filter(|id| top_level(*id))
            .collect::<Vec<_>>();
        let mut candidates = Vec::new();
        for id in workspace {
            let members = if self.view_subject_kind(id) == Some(ElementKind::Package) {
                self.child_declarations(id).to_vec()
            } else {
                Vec::new()
            };
            for candidate in std::iter::once(id).chain(members) {
                if let (Some(symbol), Some(target)) = (
                    self.symbol_id(candidate),
                    self.declaration_target(candidate),
                ) {
                    candidates.push((symbol, target.location));
                }
            }
        }
        // In source order, so the views of only as many elements as are suggested are sought.
        candidates.sort_by(|left, right| self.location_order(&left.1, &right.1));
        candidates
            .into_iter()
            .filter(|(symbol, _)| {
                self.view_suggestions(*symbol, trace)
                    .iter()
                    .any(|suggestion| suggestion.existing.is_none())
            })
            .take(limit)
            .collect()
    }

    fn view_subject_kind(&self, declaration: DeclarationId) -> Option<ElementKind> {
        self.storage
            .declaration(declaration)
            .map(|declaration| crate::model::element_kind::element_kind(declaration.kind))
    }

    /// Whether `view` has something to show of `subject` here: a requirements view needs
    /// requirements in the package, a satisfaction matrix also its rendering library, a table
    /// members to list, a sequence view lifelines, with messages if they are of a use case, and the
    /// action flow of a calculation or a case steps.
    fn view_fits(&self, subject: DeclarationId, view: SuggestedView) -> bool {
        let holds_requirements = || {
            self.child_declarations(subject).iter().any(|member| {
                matches!(
                    self.view_subject_kind(*member),
                    Some(ElementKind::RequirementUsage | ElementKind::RequirementDefinition)
                )
            })
        };
        let holds_elements = || {
            self.child_declarations(subject).iter().any(|member| {
                self.view_subject_kind(*member).is_some_and(|kind| {
                    (kind.conforms_to(ElementKind::Definition)
                        || kind.conforms_to(ElementKind::Usage))
                        && !kind.conforms_to(ElementKind::ViewUsage)
                        && !kind.conforms_to(ElementKind::ViewDefinition)
                })
            })
        };
        let library = |name: &str| self.library_element(name).is_some();
        let shows_something = match view {
            SuggestedView::ContentsTable => holds_elements() && !holds_requirements(),
            // The objective of a case, and a requirement it verifies or a concern a requirement
            // frames, are shown with the element they belong to.
            SuggestedView::Requirement | SuggestedView::Concern => matches!(
                self.storage
                    .declaration(subject)
                    .map(|declaration| declaration.kind),
                Some(
                    DeclarationKind::RequirementDefinition
                        | DeclarationKind::RequirementUsage
                        | DeclarationKind::ConcernDefinition
                        | DeclarationKind::ConcernUsage
                )
            ),
            SuggestedView::RequirementsTable | SuggestedView::SatisfactionMatrix => {
                holds_requirements()
            }
            SuggestedView::Interaction => self.is_interaction(subject),
            SuggestedView::ActionFlow => self.is_action_flow(subject),
            _ => true,
        };
        shows_something && library(view.definition()) && view.rendering().is_none_or(library)
    }

    /// Whether an action flow view is a view of `subject`. An action is a flow from the start: its
    /// steps may be still to write. A calculation and a case say what they are about without any,
    /// so they are one only with a step of their own or inherited.
    fn is_action_flow(&self, subject: DeclarationId) -> bool {
        let is_calculation = |kind: ElementKind| {
            kind.conforms_to(ElementKind::CalculationDefinition)
                || kind.conforms_to(ElementKind::CalculationUsage)
        };
        // States, flows and transitions are actions too, but no steps of an action flow.
        let is_step = |kind: ElementKind| {
            kind.conforms_to(ElementKind::ActionUsage)
                && ![
                    ElementKind::StateUsage,
                    ElementKind::FlowConnectionUsage,
                    ElementKind::TransitionUsage,
                ]
                .into_iter()
                .any(|other| kind.conforms_to(other))
        };
        !self.view_subject_kind(subject).is_some_and(is_calculation)
            || self
                .workspace_feature_members(subject)
                .iter()
                .any(|member| self.view_subject_kind(*member).is_some_and(is_step))
    }

    /// The features `owner` owns, and those it inherits from outside the standard library.
    fn workspace_feature_members(&self, owner: DeclarationId) -> Vec<DeclarationId> {
        let mut members = self.owned_feature_members(owner);
        members.extend(
            self.inherited_feature_queries_outside_standard_library()
                .members(owner),
        );
        members
    }

    /// Whether a sequence view of `subject` has lifelines to draw, of its own or inherited. A
    /// timeslice between the parts of the occurrence around it has none, and is not an interaction
    /// by itself.
    ///
    /// An occurrence with lifelines is an interaction from its first part on: its messages may be
    /// still to write. The subject and the actors of a use case are lifelines too, so a use case is
    /// one only when it has messages, of its own or in its timeslices.
    fn is_interaction(&self, subject: DeclarationId) -> bool {
        let own = self.workspace_feature_members(subject);
        if !own
            .iter()
            .filter_map(|member| self.symbol_id(*member))
            .any(|member| self.has_lifeline(member))
        {
            return false;
        }
        if matches!(
            self.view_subject_kind(subject),
            Some(ElementKind::OccurrenceDefinition | ElementKind::OccurrenceUsage)
        ) {
            return true;
        }
        let mut visited = std::collections::BTreeSet::from([subject]);
        let mut pending = own;
        while let Some(member) = pending.pop() {
            let Some(kind) = self.view_subject_kind(member) else {
                continue;
            };
            if kind.conforms_to(ElementKind::FlowConnectionUsage) {
                return true;
            }
            let timeslice = kind == ElementKind::OccurrenceUsage
                && self
                    .symbol_id(member)
                    .is_some_and(|symbol| self.is_timeslice(symbol));
            if timeslice && visited.insert(member) {
                pending.extend(self.workspace_feature_members(member));
            }
        }
        false
    }

    /// The one element a fully qualified name names from the root namespace, as a library
    /// declares it.
    pub(crate) fn library_element(&self, qualified: &str) -> Option<DeclarationId> {
        match self
            .resolve_qualifier_scopes(None, qualified)
            .ok()?
            .as_slice()
        {
            [element] => Some(*element),
            _ => None,
        }
    }

    /// A workspace view that already shows `subject` the way `view` would: typed by the same
    /// view definition, rendered the same way, and exposing the subject in the same form.
    ///
    /// Found from the subject's own references, so its cost is the number of references to the
    /// subject, never the size of the model: an `expose` names the subject, and the view owns the
    /// `expose`.
    fn existing_view(&self, subject: DeclarationId, view: SuggestedView) -> Option<SymbolId> {
        use crate::model::ReferenceKind;
        let definition = self.symbol_id(self.library_element(view.definition())?)?;
        let rendering = view
            .rendering()
            .and_then(|rendering| self.symbol_id(self.library_element(rendering)?));
        let exposure = view.exposure();
        self.reverse_references
            .references(subject)
            .iter()
            .filter_map(|id| {
                let reference = self.storage.references.get(id.index())?;
                let form = match (reference.flags.wildcard, reference.flags.recursive) {
                    (false, false) => Exposure::Element,
                    (true, false) => Exposure::Members,
                    (false, true) => Exposure::Recursive,
                    (true, true) => return None,
                };
                // A matrix exposes the members of a package, or all it holds where some are nested.
                let same_form = form == exposure
                    || (matches!(view, SuggestedView::TraceabilityMatrix { .. })
                        && form == Exposure::Recursive);
                let expose = self.storage.declaration(reference.source)?;
                (reference.kind == ReferenceKind::ViewExpose
                    && same_form
                    && expose.kind == DeclarationKind::Expose)
                    .then_some(expose.owner?)
            })
            .filter(|owner| match view {
                SuggestedView::TraceabilityMatrix { with } => {
                    self.declaration_of(with).is_some_and(|with| {
                        let exposed = self.exposed_by(*owner);
                        // Either package may be on the rows.
                        exposed == [subject, with] || exposed == [with, subject]
                    })
                }
                _ => true,
            })
            .filter(|owner| {
                self.storage
                    .declaration(*owner)
                    .is_some_and(|declaration| declaration.kind == DeclarationKind::ViewUsage)
                    && self.editable_declaration_id(*owner)
            })
            .filter_map(|owner| self.symbol_id(owner))
            .find(|candidate| {
                // `asElementTable` "renders a View as a table" (SysML 9.2.19.2.1), whatever its type.
                (matches!(
                    view,
                    SuggestedView::RequirementsTable | SuggestedView::ContentsTable
                ) || self.typed_by_definition(*candidate, definition))
                    && matches!(
                        self.view_rendering(*candidate).answer,
                        crate::QueryAnswer::Resolved(found)
                            if found.as_ref().map(|found| found.referenced_rendering) == rendering
                    )
            })
    }

    /// What each `expose` of `view` names, in the order they are written.
    fn exposed_by(&self, view: DeclarationId) -> Vec<DeclarationId> {
        self.child_declarations(view)
            .iter()
            .filter(|member| {
                self.storage
                    .declaration(**member)
                    .is_some_and(|member| member.kind == DeclarationKind::Expose)
            })
            .flat_map(|expose| {
                self.authored_references(*expose, &[crate::model::ReferenceKind::ViewExpose])
            })
            .filter_map(|(reference, _)| self.settled_target(reference))
            .collect()
    }

    /// Whether one more `expose` would change what `view` is, and not only what it shows. A Grid
    /// View without a rendering is a table, or with two `expose` a matrix whose rows are from the
    /// first and whose columns are from the second. `axesByExpose` arranges a matrix in that way
    /// too.
    pub(super) fn is_arranged_by_exposes(&self, view: SymbolId) -> bool {
        let named = |name| {
            self.library_element(name)
                .and_then(|element| self.symbol_id(element))
        };
        let count = self.view_exposure_groups(view).len();
        match self.view_rendering(view).answer {
            crate::QueryAnswer::Resolved(None) => {
                matches!(count, 1 | 2)
                    && named("StandardViewDefinitions::GridView")
                        .is_some_and(|grid| self.typed_by_definition(view, grid))
            }
            crate::QueryAnswer::Resolved(Some(rendering)) => {
                count > 0
                    && named("SysMVPViewRenderings::axesByExpose").is_some_and(|axes| {
                        matches!(
                            self.all_supertypes(
                                rendering.referenced_rendering,
                                crate::SpecializationScope::FeatureSpecialization,
                            )
                            .answer,
                            crate::QueryAnswer::Resolved(general) if general.contains(&axes)
                        )
                    })
            }
            _ => false,
        }
    }

    /// Whether `view` is typed by `definition`, directly or through a definition that
    /// specializes it.
    fn typed_by_definition(&self, view: SymbolId, definition: SymbolId) -> bool {
        let crate::QueryAnswer::Resolved(types) = self.direct_types(view).answer else {
            return false;
        };
        types.iter().any(|typing| {
            typing.symbol == definition
                || matches!(
                    self.all_supertypes(typing.symbol, crate::SpecializationScope::Subclassification)
                        .answer,
                    crate::QueryAnswer::Resolved(supertypes) if supertypes.contains(&definition)
                )
        })
    }

    fn editable_declaration_id(&self, id: DeclarationId) -> bool {
        self.storage
            .declaration(id)
            .and_then(|declaration| self.storage.document(declaration.document))
            .is_some_and(|document| document.role == source_identity::SourceRole::Workspace)
    }

    /// `<subject><Suffix>`, starting lower case as a usage's name does, with a number added
    /// when another member of `owner` has that name.
    fn unused_view_name(
        &self,
        owner: Option<DeclarationId>,
        subject: DeclarationId,
        view: SuggestedView,
    ) -> Result<String, EditRefusal> {
        let mut base = self.view_name_base(subject);
        if let SuggestedView::TraceabilityMatrix { with } = view {
            // A package may trace to several others: `needsToConcernsTrace`.
            let other = self
                .declaration_of(with)
                .filter(|with| *with != subject)
                .and_then(|with| self.effective_name(with))
                .filter(|name| crate::diagnose::valid_identifier(name));
            if let Some(other) = other {
                base.push_str("To");
                base.push_str(other);
            }
        }
        base.push_str(view.suffix());
        self.unused_name(owner, &base)
    }

    /// The name of `subject` as a view's name starts.
    pub(super) fn view_name_base(&self, subject: DeclarationId) -> String {
        lower_camel_case(
            self.effective_name(subject)
                .filter(|name| crate::diagnose::valid_identifier(name))
                .unwrap_or("element"),
        )
    }

    /// `base`, with a number added when another member of `owner` has that name.
    pub(super) fn unused_name(
        &self,
        owner: Option<DeclarationId>,
        base: &str,
    ) -> Result<String, EditRefusal> {
        (1..)
            .map(|ordinal| match ordinal {
                1 => base.to_owned(),
                ordinal => format!("{base}{ordinal}"),
            })
            .take(100)
            .find(|name| self.check_name_in(owner, name, None).is_ok())
            .ok_or(EditRefusal::InvalidName)
    }
}

/// `name` as a usage's name starts: `PumpUnit` gives `pumpUnit`, and an acronym goes to lower
/// case as a whole, `HTTPServer` to `httpServer` and `ABC_Uses` to `abc_Uses`.
fn lower_camel_case(name: &str) -> String {
    let characters = name.chars().collect::<Vec<_>>();
    let capitals = characters
        .iter()
        .take_while(|character| character.is_uppercase())
        .count();
    let next_is_lower = characters
        .get(capitals)
        .is_some_and(|character| character.is_lowercase());
    // The last capital of `HTTPServer` starts the next word.
    let lowered = if capitals > 1 && next_is_lower {
        capitals - 1
    } else {
        capitals
    };
    let mut result = String::with_capacity(name.len());
    for (position, character) in characters.into_iter().enumerate() {
        if position < lowered {
            result.extend(character.to_lowercase());
        } else {
            result.push(character);
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::lower_camel_case;

    #[test]
    fn a_view_name_starts_lower_case_and_keeps_an_acronym_readable() {
        for (name, expected) in [
            ("PumpUnit", "pumpUnit"),
            ("pump", "pump"),
            ("HTTPServer", "httpServer"),
            ("ABC_Uses", "abc_Uses"),
            ("SRR", "srr"),
            ("P2", "p2"),
        ] {
            assert_eq!(lower_camel_case(name), expected);
        }
    }
}
