//! The conformance families a validating host reports, decided from settled facts at the barrier.
//!
//! These are the rules the legacy graph engine owned: namespace identity, connection, behavior,
//! requirement/case, view and inherited-value conformance, plus the two authoring hints a host
//! surfaces. Every one of them reads what an earlier phase settled -- a
//! declaration's kind, an authored reference's outcome, the derived redefinitions, the effective
//! type closure, the evaluated value -- and asks a structural question about it.
//!
//! # What changed relative to the legacy checks
//!
//! The legacy versions worked over a mutable graph that could not state most of these facts, so
//! they recovered them from text: an endpoint's kind by re-resolving a dotted expression per
//! diagnostic, an inherited member by walking types at report time, a payload's kind by parsing the
//! authored type reference, an enum-valued attribute by testing whether the value text started with
//! a quote, a non-standard view by testing whether the authored type name ended in `View`. Each of
//! those agrees with the model often enough to look right and is wrong exactly where a model is
//! unusual.
//!
//! Here, each rule names the settled fact it reads. Where the fact is genuinely absent, the rule
//! declines to answer and says which fact is missing, rather than guessing from a name.
//!
//! # Ordering
//!
//! None of these rules sorts. [`super::ResolvedSemanticModel::derive_diagnostics`] canonicalizes
//! each document's diagnostics by range and code once every producer has contributed, so the order
//! a rule happens to visit storage in is never observable.

use crate::lower::facts::AnnotationForm;
use crate::lower::facts::AuthoredReference;
use crate::lower::facts::MultiplicityBound;
use crate::lower::facts::OwnedEndFeature;
use crate::lower::facts::ParameterDirection;
use crate::lower::facts::TransitionFeatureRole;
use crate::model::query::ends::ConnectorEndSource;
use crate::model::render as writer;
use crate::model::resolver::SemanticModel;
use crate::model::span::document_range;
use crate::model::AuthoredReferenceId;
use crate::model::DeclarationId;
use crate::model::DeclarationKind;
use crate::model::DocumentIdx;
use crate::model::ReferenceKind;
use crate::resolve::results::ResolutionError;
use crate::resolve::results::ResolutionStatus;
use crate::type_query::Conformance;
use crate::type_query::SpecializationScope;
use crate::Diagnostic;
use crate::DiagnosticCode;
use crate::DiagnosticLocation;
use crate::DiagnosticOrigin;
use crate::DiagnosticSeverity;
use crate::TextRange;

use std::collections::{BTreeMap, BTreeSet};

use crate::check::conformance::Family;
use crate::check::flow_directions::{port_pair, PortPair};
use crate::evaluation::{EvaluatedScalar, EvaluationState};
use crate::index::types::ScopeBits;
use source_identity::SourceRole;

/// The note attached to the earlier member a duplicate name collides with.
pub(crate) const RELATED_FIRST_DECLARATION: &str = "First declared here.";
/// The note attached to the element a relationship names.
pub(crate) const RELATED_TARGET: &str = "Target resolved here.";
/// The note attached to the member a feature implicitly redefines.
pub(crate) const RELATED_INHERITED: &str = "Inherited member this feature overrides.";
/// The note on each of two inherited features a type cannot tell apart.
pub(crate) const RELATED_INHERITED_DECLARATION: &str = "Inherited feature with the same name.";
/// The note attached to the other end of a connection-like relationship.
pub(crate) const RELATED_OTHER_END: &str = "Other end declared here.";
/// Related-information note: the interface definition's end that a usage end redefines.
pub(crate) const RELATED_INTERFACE_END: &str = "Interface definition end declared here.";
/// The note attached to a flow end whose item type a payload does not match.
pub(crate) const RELATED_FLOW_END: &str = "Item at this flow end declared here.";
/// The note attached to the standard library package a workspace package hides.
pub(crate) const RELATED_HIDDEN_LIBRARY_PACKAGE: &str = "Standard library package hidden here.";

/// One end of a typed interface usage that names a port.
struct InterfaceEndPort {
    definition: DeclarationId,
    /// The end of the interface definition at this position.
    end: DeclarationId,
    /// The usage's own end feature, when the end is written with a name.
    declared: Option<DeclarationId>,
    reference: AuthoredReferenceId,
    port: DeclarationId,
}

/// The authored types of an interface end and of the port it names, none related to another.
struct UnrelatedInterfaceEnd {
    expected: BTreeSet<DeclarationId>,
    actual: BTreeSet<DeclarationId>,
    /// A name that a feature of each side has, which the end inherits twice.
    shared_name: Option<Box<str>>,
}

/// The SysML v2 standard view definitions (§9.2.20 Table 34).
///
/// A normative list of *names the specification owns*, compared against the name of the definition
/// a view usage's typing settled to -- not against the text the author wrote. A workspace's own
/// `view def` is never in this list and is never reported: the rule is about reaching for a library
/// view definition the specification does not define.
pub(crate) const STANDARD_VIEW_DEFINITIONS: &[&str] = &[
    // The abstract base definition from the normative Systems Library is the type of the
    // `views` base feature. It is not a graphical notation from Table 34, but typing a view by it
    // is necessarily valid and must not be reported as a non-standard user view definition.
    "View",
    "ActionFlowView",
    "BrowserView",
    "GeneralView",
    "GeometryView",
    "GridView",
    "InterconnectionView",
    "SequenceView",
    "StateTransitionView",
];

/// Whether a declaration kind states a state, either half of the family.
///
/// The two authored halves only. A final pseudo-state is a state a transition may name but not a
/// context that owns one, which is why the endpoint rules use [`is_state_kind`] instead.
pub(crate) fn is_state_kind(kind: DeclarationKind) -> bool {
    matches!(
        kind,
        DeclarationKind::StateDefinition
            | DeclarationKind::StateUsage
            | DeclarationKind::ExhibitStateUsage
    )
}

/// Whether a declaration kind states behavior a `perform` or a succession can name.
///
/// SysML 8.3.16: every ActionUsage or ActionDefinition qualifies, whatever its subclass. That
/// includes the control nodes (`first decide d then merge m;`), states, calculations, cases and
/// use cases (`first start;` in a use case names `UseCase::start`, a `ref use case`), and the
/// KerML Behavior and Step they specialize. The canonical metaclass conformance owns the answer.
pub(crate) fn is_action_kind(kind: DeclarationKind) -> bool {
    let metaclass = crate::model::element_kind::element_kind(kind);
    metaclass.conforms_to(crate::ElementKind::ActionUsage)
        || metaclass.conforms_to(crate::ElementKind::ActionDefinition)
        || matches!(
            kind,
            DeclarationKind::KermlBehavior | DeclarationKind::KermlStep
        )
}

/// Whether a declaration kind states a requirement a `satisfy` or a `verify` can name.
pub(crate) fn is_requirement_kind(kind: DeclarationKind) -> bool {
    matches!(
        kind,
        DeclarationKind::RequirementDefinition
            | DeclarationKind::RequirementUsage
            | DeclarationKind::VerifyRequirement
            | DeclarationKind::ObjectiveRequirement
    )
}

pub(crate) fn is_viewpoint_kind(kind: DeclarationKind) -> bool {
    matches!(
        kind,
        DeclarationKind::ViewpointDefinition | DeclarationKind::ViewpointUsage
    )
}

pub(crate) fn is_view_kind(kind: DeclarationKind) -> bool {
    matches!(
        kind,
        DeclarationKind::ViewDefinition | DeclarationKind::ViewUsage
    )
}

pub(crate) fn is_concern_kind(kind: DeclarationKind) -> bool {
    matches!(
        kind,
        DeclarationKind::ConcernDefinition | DeclarationKind::ConcernUsage | DeclarationKind::Frame
    )
}

pub(crate) fn is_use_case_kind(kind: DeclarationKind) -> bool {
    matches!(
        kind,
        DeclarationKind::UseCaseDefinition | DeclarationKind::UseCaseUsage
    )
}

/// Whether a declaration kind carries a subject and other input role members.
pub(crate) fn supports_subject_role(kind: DeclarationKind) -> bool {
    matches!(
        kind,
        DeclarationKind::RequirementDefinition
            | DeclarationKind::RequirementUsage
            | DeclarationKind::ObjectiveRequirement
            | DeclarationKind::ConcernDefinition
            | DeclarationKind::ConcernUsage
            | DeclarationKind::CaseDefinition
            | DeclarationKind::CaseUsage
            | DeclarationKind::AnalysisCaseDefinition
            | DeclarationKind::AnalysisCaseUsage
            | DeclarationKind::VerificationCaseDefinition
            | DeclarationKind::VerificationCaseUsage
            | DeclarationKind::UseCaseDefinition
            | DeclarationKind::UseCaseUsage
            | DeclarationKind::ViewpointDefinition
            | DeclarationKind::ViewpointUsage
            // `frame concern c { ... }` declares a ConcernUsage (SysML 8.3.21.5).
            | DeclarationKind::Frame
    )
}

/// Whether a declaration kind is an input role member of the declaration that owns it.
pub(crate) fn is_input_role_member(kind: DeclarationKind) -> bool {
    matches!(
        kind,
        DeclarationKind::SubjectUsage
            | DeclarationKind::RequirementActor
            | DeclarationKind::CaseActor
            | DeclarationKind::StakeholderUsage
    )
}

/// The reference families a SysML `connect` states its ends with.
///
/// `connect a to b;` names each end directly; `connect a.fill to b.fill;` names it through a
/// member access, which the resolver settles to the same declaration. Reading only the first would
/// leave every dotted connection unchecked, which is the form real models are written in.
pub(crate) const CONNECTOR_END_KINDS: &[ReferenceKind] = &[
    ReferenceKind::ConnectorEnd,
    ReferenceKind::MemberAccessOperand,
];

/// Whether a declaration is a SysML `connect`, whose ends must be connectable structure.
///
/// `KermlConnector` is deliberately absent. KerML relates any two features -- the Kernel library's
/// own `connector c1 from a to b;` relates two plain features -- so the SysML rule that a
/// connection joins ports or structural parts states nothing about it.
pub(crate) fn is_connector_kind(kind: DeclarationKind) -> bool {
    matches!(
        kind,
        DeclarationKind::ConnectionUsage
            | DeclarationKind::InterfaceUsage
            | DeclarationKind::BareConnect
    )
}

/// Whether a declaration is a SysML behavior body, where a succession sequences actions.
///
/// A succession written anywhere else -- a KerML `behavior`, whose `succession [1] ifTest then
/// [0..1] thenClause;` sequences occurrences -- states a different relationship, and the SysML
/// action rule says nothing about it.
pub(crate) fn is_action_body_kind(kind: DeclarationKind) -> bool {
    matches!(
        kind,
        DeclarationKind::ActionDefinition
            | DeclarationKind::ActionUsage
            | DeclarationKind::AcceptActionUsage
            | DeclarationKind::SendActionUsage
            | DeclarationKind::TerminateActionUsage
            | DeclarationKind::PerformActionUsage
            | DeclarationKind::VerificationCaseDefinition
            | DeclarationKind::VerificationCaseUsage
    )
}

impl<D> SemanticModel<D> {
    /// Appends host-reported checks other than the pass-scoped namespace identity check.
    pub(crate) fn collect_host_conformance(
        &self,
        document: DocumentIdx,
        declared: &[DeclarationId],
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), ResolutionError> {
        self.collect_connection_structure(declared, diagnostics)?;
        self.collect_behavior_structure(declared, diagnostics)?;
        self.collect_requirement_case_structure(declared, diagnostics)?;
        self.collect_view_structure(document, declared, diagnostics)?;
        self.collect_declaration_rules(document, declared, diagnostics)?;
        self.collect_redefinition_rules(declared, diagnostics)?;
        self.collect_connector_prose_rules(declared, diagnostics)?;
        self.collect_value_rules(declared, diagnostics)?;
        self.collect_inherited_value_rules(document, diagnostics)?;
        self.collect_analysis_status(declared, diagnostics)?;
        self.collect_unsatisfied_requirements(declared, diagnostics)?;
        Ok(())
    }

    /// The declaration kind of one declaration, or `None` when storage does not hold it.
    pub(crate) fn kind_of(&self, id: DeclarationId) -> Option<DeclarationKind> {
        self.storage.declaration(id).map(|value| value.kind)
    }

    /// The authored name of one declaration, or `<anonymous>` when it has none.
    ///
    /// Only for message text. No rule branches on it.
    pub(crate) fn display_name(&self, id: DeclarationId) -> &str {
        self.storage
            .declaration(id)
            .and_then(|declaration| declaration.name.resolved())
            .and_then(|name| self.storage.symbol(name))
            .unwrap_or("<anonymous>")
    }

    /// The name a reader knows an element by: its own, or the one it takes from what it redefines
    /// or references (KerML `effectiveName`), as in `:>> engine { ... }`.
    pub(crate) fn known_name(&self, id: DeclarationId) -> &str {
        self.effective_name(id)
            .unwrap_or_else(|| self.display_name(id))
    }

    /// The source range of one declaration, for ordering members by where they were written.
    ///
    /// `None` sorts first and means the range could not be mapped, which is a storage fault the
    /// caller's own range mapping reports; it is never a claim about authored order.
    pub(crate) fn declaration_range(&self, id: DeclarationId) -> Option<TextRange> {
        let declaration = self.storage.declaration(id)?;
        document_range(&self.storage, declaration.document, &declaration.span).ok()
    }

    /// The single settled target of one authored reference, if it settled to one.
    pub(crate) fn settled_target(&self, reference: AuthoredReferenceId) -> Option<DeclarationId> {
        match self.resolution.outcome(reference) {
            Some(ResolutionStatus::Resolved(target)) => Some(target),
            _ => None,
        }
    }

    /// The authored references of one declaration in a given family, with their identities.
    ///
    /// Implied references are excluded: every rule here judges what the author wrote.
    pub(crate) fn authored_references(
        &self,
        id: DeclarationId,
        kinds: &[ReferenceKind],
    ) -> Vec<(AuthoredReferenceId, &AuthoredReference)> {
        self.outgoing_reference_ids(id)
            .iter()
            .map(|reference_id| {
                (
                    *reference_id,
                    &self.storage.references[reference_id.index()],
                )
            })
            .filter(|(_, reference)| !reference.flags.implied && kinds.contains(&reference.kind))
            .collect()
    }

    /// The settled targets of one declaration's authored references in a given family.
    pub(crate) fn settled_targets(
        &self,
        id: DeclarationId,
        kinds: &[ReferenceKind],
    ) -> Vec<DeclarationId> {
        self.authored_references(id, kinds)
            .into_iter()
            .filter_map(|(reference_id, _)| self.settled_target(reference_id))
            .collect()
    }

    /// The nearest enclosing declaration of a given kind, following ownership.
    pub(crate) fn enclosing(
        &self,
        id: DeclarationId,
        accepts: impl Fn(DeclarationKind) -> bool,
    ) -> Option<DeclarationId> {
        let mut current = self.storage.declaration(id)?.owner;
        while let Some(owner) = current {
            let declaration = self.storage.declaration(owner)?;
            if accepts(declaration.kind) {
                return Some(owner);
            }
            current = declaration.owner;
        }
        None
    }

    /// One diagnostic reported at an authored reference, with the owner's own sentence.
    pub(crate) fn reference_message_diagnostic(
        &self,
        reference: &AuthoredReference,
        code: DiagnosticCode,
        severity: DiagnosticSeverity,
        message: String,
        related: Option<(DeclarationId, &str)>,
    ) -> Result<Diagnostic, ResolutionError> {
        let source = self
            .storage
            .declaration(reference.source)
            .ok_or(ResolutionError::InvalidStorage)?;
        Ok(Diagnostic {
            message: message.into_boxed_str(),
            payload: matches!(
                code,
                DiagnosticCode::UnresolvedTypeReference
                    | DiagnosticCode::UnresolvedSpecializesReference
                    | DiagnosticCode::UnresolvedImportTarget
                    | DiagnosticCode::UnresolvedReference
            )
            .then(
                || crate::diagnostics::DiagnosticPayload::UnresolvedReference {
                    authored_target: self.authored_path(reference.path).into_boxed_str(),
                },
            ),
            code,
            severity,
            origin: DiagnosticOrigin::Semantic,
            subject: self.symbol_id(reference.source),
            location: DiagnosticLocation {
                document: writer::document_identity(self, source.document).into(),
                range: document_range(&self.storage, source.document, &reference.span)?,
            },
            related: match related {
                Some((target, note)) => Box::from([self.related_declaration(target, note)?]),
                None => Box::default(),
            },
        })
    }

    // ------------------------------------------------------------------------------------------
    // Namespace identity
    // ------------------------------------------------------------------------------------------

    /// Reports an owned membership of a Namespace that is indistinguishable from another of its
    /// memberships, owned or inherited.
    ///
    /// Canonical effective names and short names identify memberships (`memberName` is the member's
    /// effective name, so `perform drive;` beside an owned `action drive` collides, as KerML
    /// `isDistinguishableFrom` specifies), and metaclass conformance decides whether a same-named
    /// pair is distinguishable. A pair of two inherited memberships is not reported: it is not
    /// introduced by this Namespace, it repeats on every subtype and usage below the one that
    /// introduced it, and inside the standard library it would blame user declarations for
    /// library structure. Each colliding pair is reported once, however many of its names and
    /// short names coincide, and always on the owned member, where the author can fix it.
    pub(crate) fn collect_namespace_identity(
        queries: &mut crate::model::query::InheritedFeatureQueries<'_, D>,
        declared: &[DeclarationId],
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), ResolutionError> {
        let model = queries.model();
        for owner in declared.iter().copied() {
            let owner_kind = model
                .kind_of(owner)
                .ok_or(ResolutionError::InvalidStorage)?;
            if !crate::model::element_kind::element_kind(owner_kind)
                .conforms_to(sysml_contract::ElementKind::Namespace)
            {
                continue;
            }
            // A usage whose grammar parameters lowering does not mint (a loop's body action, an
            // `if`'s clauses, ...) lacks the implicit redefinitions that would hide inherited
            // parameters, so its membership set is not a fact to judge: `perform body;` inside
            // `while` would collide with the inherited `WhileLoopAction::body` it should replace.
            if crate::resolve::parameter_positions::has_unlowered_grammar_parameters(owner_kind) {
                continue;
            }
            let owned = model.child_declarations(owner);
            let inherited = queries.members(owner);
            let mut by_identifier: BTreeMap<&str, Vec<DeclarationId>> = BTreeMap::new();
            for child in owned.iter().chain(inherited.iter()) {
                let declaration = model
                    .storage
                    .declaration(*child)
                    .ok_or(ResolutionError::InvalidStorage)?;
                // An alias is a membership too (KerML 7.2.5.2: its alias name must be
                // distinguishable from the other members); it is compared through its target.
                if declaration.kind == DeclarationKind::Import {
                    continue;
                }
                let Some(identification) = model.resolution.effective_names.get(child.index())
                else {
                    continue;
                };
                for name in [identification.name, identification.short_name]
                    .into_iter()
                    .filter_map(|name| match name {
                        crate::resolve::results::EffectiveNameOutcome::Resolved(name) => Some(name),
                        crate::resolve::results::EffectiveNameOutcome::Absent
                        | crate::resolve::results::EffectiveNameOutcome::Unresolved
                        | crate::resolve::results::EffectiveNameOutcome::NonConverged => None,
                    })
                    .filter_map(|name| model.storage.symbol(name))
                {
                    let entry = by_identifier.entry(name).or_default();
                    if !entry.contains(child) {
                        entry.push(*child);
                    }
                }
            }
            let document = model
                .storage
                .declaration(owner)
                .ok_or(ResolutionError::InvalidStorage)?
                .document;
            let owned_set: BTreeSet<DeclarationId> = owned.iter().copied().collect();
            let mut reported = BTreeSet::new();
            let mut value_pairs = BTreeSet::new();
            for (name, mut members) in by_identifier {
                if members.len() < 2 {
                    continue;
                }
                // Inherited memberships precede owned ones so an owned collision is reported
                // on the later owned member, regardless of either source's declaration order.
                members.sort_by_key(|member| {
                    (
                        owned_set.contains(member),
                        model.storage.declaration(*member).map(|declaration| {
                            writer::document_identity(model, declaration.document)
                        }),
                        model.declaration_range(*member),
                    )
                });
                let Some((first, duplicate)) = model.first_owned_collision(&members, &owned_set)
                else {
                    model.collect_inherited_collision(
                        queries,
                        owner,
                        name,
                        &members,
                        &owned_set,
                        diagnostics,
                    )?;
                    continue;
                };
                if reported.insert((first, duplicate)) {
                    let mut diagnostic = model.declaration_message_diagnostic(
                        duplicate,
                        DiagnosticCode::DuplicateNamespaceMember,
                        DiagnosticSeverity::Error,
                        Some(format!(
                            "'{}' has indistinguishable memberships named '{name}'.",
                            model.display_name(owner)
                        )),
                    )?;
                    diagnostic.related =
                        Box::from([model.related_declaration(first, RELATED_FIRST_DECLARATION)?]);
                    diagnostics.push(diagnostic);
                }
                for local in members
                    .iter()
                    .copied()
                    .filter(|member| owned_set.contains(member))
                {
                    for ancestor in members
                        .iter()
                        .copied()
                        .filter(|member| !owned_set.contains(member))
                    {
                        if model.first_collision(&[ancestor, local]).is_some()
                            && value_pairs.insert((local, ancestor))
                        {
                            model.collect_inherited_value_pair(
                                local,
                                ancestor,
                                document,
                                diagnostics,
                            )?;
                        }
                    }
                }
            }
        }
        Ok(())
    }

    /// Reports two inherited memberships of `owner` that share `name` and cannot be told apart
    /// (KerML 7.3.2.1, SysML 7.6.1: features inherited from different generals must have distinct
    /// names unless one redefines the other, which inheritance has already removed).
    ///
    /// The pair is reported once, on the type that brings it together: when one direct general
    /// already inherits or owns both, that general is the one reported, not every type below it.
    /// Library documents are not judged, and neither are library features.
    fn collect_inherited_collision(
        &self,
        queries: &mut crate::model::query::InheritedFeatureQueries<'_, D>,
        owner: DeclarationId,
        name: &str,
        members: &[DeclarationId],
        owned: &BTreeSet<DeclarationId>,
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), ResolutionError> {
        let declaration = self
            .storage
            .declaration(owner)
            .ok_or(ResolutionError::InvalidStorage)?;
        // An invocation such as `at(x)` is lowered as an anonymous feature typed by the invoked
        // function. It declares no members of its own: what it inherits comes from the function
        // and the library, and the modeler cannot rename it, so a collision there is not the
        // modeler's to fix.
        if declaration.anonymous_ordinal.is_some()
            && matches!(declaration.kind, DeclarationKind::KermlFeature)
        {
            return Ok(());
        }
        let document = declaration.document;
        if self
            .storage
            .documents
            .get(document.index())
            .ok_or(ResolutionError::InvalidStorage)?
            .role
            != source_identity::SourceRole::Workspace
        {
            return Ok(());
        }
        // Only features the workspace authors are compared. Library types meet through implicit
        // specializations (a succession's ends, `self`, `that`) whose redefinitions this
        // publication does not all derive, so two library features with one name are not
        // evidence of a modeling error.
        let inherited = members
            .iter()
            .copied()
            .filter(|member| !owned.contains(member) && self.is_workspace_declaration(*member))
            // Connector ends are matched by position: the ends of `connect a to b` redefine the
            // same-position end of every type of the connector, so same-named ends of two
            // interface definitions are one end, not two (OMG Xpect InterfaceUsage_Invalid).
            .filter(|member| {
                !self
                    .storage
                    .declaration_facts(*member)
                    .is_some_and(|facts| facts.positional_end.is_some() || facts.modifiers.end)
            })
            .collect::<Vec<_>>();
        let Some((first, second)) = self.first_collision(&inherited) else {
            return Ok(());
        };
        for general in self.types.ordered_generals(owner) {
            let mut reachable = self
                .owned_feature_members(*general)
                .into_iter()
                .collect::<BTreeSet<_>>();
            reachable.extend(queries.members(*general));
            if reachable.contains(&first) && reachable.contains(&second) {
                return Ok(());
            }
        }
        // An interface end that names a port of another type inherits the features of both types.
        // The port is what is wrong there, and `port_type_mismatch` says so.
        if declaration
            .owner
            .filter(|interface| self.kind_of(*interface) == Some(DeclarationKind::InterfaceUsage))
            .is_some_and(|interface| {
                self.interface_end_ports(interface).iter().any(|connected| {
                    connected.declared == Some(owner)
                        && self
                            .unrelated_interface_end_types(connected)
                            .is_some_and(|types| types.shared_name.is_some())
                })
            })
        {
            return Ok(());
        }
        let mut diagnostic = self.declaration_message_diagnostic(
            owner,
            DiagnosticCode::DuplicateNamespaceMember,
            DiagnosticSeverity::Error,
            Some(format!(
                "'{}' inherits two features named '{name}' that it cannot tell apart; redefine one or both.",
                self.display_name(owner)
            )),
        )?;
        diagnostic.related = Box::from([
            self.related_declaration(first, RELATED_INHERITED_DECLARATION)?,
            self.related_declaration(second, RELATED_INHERITED_DECLARATION)?,
        ]);
        diagnostics.push(diagnostic);
        Ok(())
    }

    /// Whether the workspace authors a declaration, rather than a library.
    pub(crate) fn is_workspace_declaration(&self, id: DeclarationId) -> bool {
        self.storage
            .declaration(id)
            .and_then(|declaration| self.storage.document(declaration.document))
            .is_some_and(|document| document.role == SourceRole::Workspace)
    }

    /// The first pair, in `members` order, of an owned member and an earlier member it cannot be
    /// distinguished from.
    fn first_owned_collision(
        &self,
        members: &[DeclarationId],
        owned: &BTreeSet<DeclarationId>,
    ) -> Option<(DeclarationId, DeclarationId)> {
        members
            .iter()
            .enumerate()
            .skip(1)
            .filter(|(_, member)| owned.contains(member))
            .find_map(|(index, member)| {
                members[..index]
                    .iter()
                    .find(|earlier| self.first_collision(&[**earlier, *member]).is_some())
                    .map(|earlier| (*earlier, *member))
            })
    }

    /// Each workspace root package whose name an earlier one already has, with that earlier one.
    ///
    /// The root namespace admits this (KerML 8.2.3.5.4 allows a name several global resolutions),
    /// so it is advice about the model, and says nothing about which package a name resolves to.
    /// Library roots are left out: a workspace package may shadow one on purpose.
    pub(crate) fn duplicate_root_packages(
        &self,
    ) -> Result<BTreeMap<DeclarationId, DeclarationId>, ResolutionError> {
        let mut by_name: BTreeMap<_, Vec<DeclarationId>> = BTreeMap::new();
        for (index, declaration) in self.storage.declarations.iter().enumerate() {
            let is_package = crate::model::element_kind::element_kind(declaration.kind)
                .conforms_to(sysml_contract::ElementKind::Package);
            let in_workspace = self
                .storage
                .documents
                .get(declaration.document.index())
                .ok_or(ResolutionError::InvalidStorage)?
                .role
                == source_identity::SourceRole::Workspace;
            if declaration.owner.is_some() || !is_package || !in_workspace {
                continue;
            }
            if let Some(name) = declaration.name.resolved() {
                let id = DeclarationId::from_index(index).map_err(|_| ResolutionError::Capacity)?;
                by_name.entry(name).or_default().push(id);
            }
        }
        let mut duplicates = BTreeMap::new();
        for mut roots in by_name.into_values() {
            roots.sort_by_key(|root| {
                (
                    self.storage
                        .declaration(*root)
                        .map(|declaration| writer::document_identity(self, declaration.document)),
                    self.declaration_range(*root),
                )
            });
            if let Some((first, later)) = roots.split_first() {
                duplicates.extend(later.iter().map(|root| (*root, *first)));
            }
        }
        Ok(duplicates)
    }

    /// Workspace packages named like a root package of the admitted standard library, each with
    /// the library package it hides.
    ///
    /// A nested package hides the library one for every lookup inside its owner (KerML 8.2.3.5.3:
    /// an owned member shadows anything an outer scope or the global namespace supplies), and a
    /// root package competes with it in the global namespace. Either way `ISQ::MassValue` written
    /// next to it stops naming the library. Library documents are never reported, and neither is
    /// a package whose name no workspace reference starts with.
    pub(crate) fn packages_shadowing_library(
        &self,
    ) -> Result<BTreeMap<DeclarationId, DeclarationId>, ResolutionError> {
        let role = |declaration: &crate::lower::facts::Declaration| {
            self.storage
                .documents
                .get(declaration.document.index())
                .map(|document| document.role)
                .ok_or(ResolutionError::InvalidStorage)
        };
        let is_package = |declaration: &crate::lower::facts::Declaration| {
            crate::model::element_kind::element_kind(declaration.kind)
                .conforms_to(sysml_contract::ElementKind::Package)
        };
        let mut library_roots = BTreeMap::new();
        for (index, declaration) in self.storage.declarations.iter().enumerate() {
            if declaration.owner.is_some()
                || !is_package(declaration)
                || role(declaration)? != source_identity::SourceRole::StandardLibrary
            {
                continue;
            }
            if let Some(name) = declaration.name.resolved() {
                let id = DeclarationId::from_index(index).map_err(|_| ResolutionError::Capacity)?;
                library_roots.entry(name).or_insert(id);
            }
        }
        let mut shadowing = BTreeMap::new();
        if library_roots.is_empty() {
            return Ok(shadowing);
        }
        // A package reaches a member when it owns it or exports it through a public import
        // (`ISQ` re-exports `ISQBase::*`); packages inherit nothing.
        let reaches = |package: DeclarationId, member: crate::model::NameId| {
            !self
                .direct_names
                .candidates(Some(package), member)
                .is_empty()
                || !self
                    .exported_imports
                    .candidates(Some(package), member)
                    .is_empty()
        };
        let mut workspace_packages = BTreeMap::<crate::model::NameId, Vec<DeclarationId>>::new();
        for (index, declaration) in self.storage.declarations.iter().enumerate() {
            if !is_package(declaration)
                || role(declaration)? != source_identity::SourceRole::Workspace
            {
                continue;
            }
            if let Some(name) = declaration
                .name
                .resolved()
                .filter(|name| library_roots.contains_key(name))
            {
                let id = DeclarationId::from_index(index).map_err(|_| ResolutionError::Capacity)?;
                workspace_packages.entry(name).or_default().push(id);
            }
        }
        if workspace_packages.is_empty() {
            return Ok(shadowing);
        }
        // Only a reference that wanted the library is misled. Either it names the package
        // (`ISQ::MassValue`), or a `*` import brought the workspace package in its place and a
        // simple name in the same document (`MassValue`) found nothing. It must have failed to
        // resolve, and the library package must have what it asked for while the workspace
        // package does not. A reference that resolved, that names a member the workspace package
        // has (`Parts::seatBelt`), or that stops at the package (`expose Parts::*`) asked for the
        // workspace package or for nothing the library could give.
        let workspace_document = |reference: &AuthoredReference| {
            let Some(declaration) = self.storage.declaration(reference.source) else {
                return Err(ResolutionError::InvalidStorage);
            };
            Ok(
                (role(declaration)? == source_identity::SourceRole::Workspace)
                    .then_some(declaration.document),
            )
        };
        let segments = |reference: &AuthoredReference| {
            self.storage
                .paths
                .get(reference.path)
                .map(|(segments, _)| segments)
        };
        let mut imported = BTreeMap::<_, Vec<(DeclarationId, DeclarationId)>>::new();
        for (index, reference) in self.storage.references.iter().enumerate() {
            let Some(ResolutionStatus::Resolved(target)) = self.resolution.outcomes.get(index)
            else {
                continue;
            };
            let Some(document) = workspace_document(reference)? else {
                continue;
            };
            let Some(&[root]) = reference.import.and(segments(reference)) else {
                continue;
            };
            if let (Some(library), Some(packages)) =
                (library_roots.get(&root), workspace_packages.get(&root))
            {
                if packages.contains(target) {
                    imported
                        .entry(document)
                        .or_default()
                        .push((*target, *library));
                }
            }
        }
        for (index, reference) in self.storage.references.iter().enumerate() {
            if matches!(
                self.resolution.outcomes.get(index),
                Some(ResolutionStatus::Resolved(_)) | None
            ) {
                continue;
            }
            let Some(document) = workspace_document(reference)? else {
                continue;
            };
            let Some(path) = segments(reference) else {
                continue;
            };
            if let [root, member, ..] = path {
                if let (Some(library), Some(packages)) =
                    (library_roots.get(root), workspace_packages.get(root))
                {
                    if reaches(*library, *member) {
                        for package in packages {
                            if !reaches(*package, *member) {
                                shadowing.insert(*package, *library);
                            }
                        }
                    }
                }
            }
            if let Some(first) = path.first() {
                for (package, library) in imported.get(&document).into_iter().flatten() {
                    if reaches(*library, *first) && !reaches(*package, *first) {
                        shadowing.insert(*package, *library);
                    }
                }
            }
        }
        Ok(shadowing)
    }

    /// The first pair of same-named members whose kinds must be distinguishable.
    /// KerML `Membership::memberElement`: an alias's target, any other declaration itself. An
    /// alias whose target is unsettled is compared as itself, which conforms to nothing.
    fn member_element(&self, member: DeclarationId) -> DeclarationId {
        if self.kind_of(member) != Some(DeclarationKind::Alias) {
            return member;
        }
        self.authored_references(member, &[ReferenceKind::AliasBinding])
            .into_iter()
            .find_map(|(reference_id, _)| self.settled_target(reference_id))
            .unwrap_or(member)
    }

    pub(crate) fn first_collision(
        &self,
        members: &[DeclarationId],
    ) -> Option<(DeclarationId, DeclarationId)> {
        for (index, member) in members.iter().enumerate().skip(1) {
            for earlier_id in &members[..index] {
                let (Some(earlier), Some(later)) = (
                    self.kind_of(self.member_element(*earlier_id)),
                    self.kind_of(self.member_element(*member)),
                ) else {
                    continue;
                };
                let (earlier, later) = (
                    crate::model::element_kind::element_kind(earlier),
                    crate::model::element_kind::element_kind(later),
                );
                // KerML Membership::isDistinguishableFrom compares the memberElement
                // metaclasses, including conformance across SysML families.
                if earlier.conforms_to(later) || later.conforms_to(earlier) {
                    return Some((*earlier_id, *member));
                }
            }
        }
        None
    }

    // ------------------------------------------------------------------------------------------
    // Connection conformance
    // ------------------------------------------------------------------------------------------

    /// Reports connectors whose ends are not connectable.
    pub(crate) fn collect_connection_structure(
        &self,
        declared: &[DeclarationId],
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), ResolutionError> {
        let mut reversed_ports = BTreeSet::new();
        for id in declared.iter().copied() {
            let declaration = self
                .storage
                .declaration(id)
                .ok_or(ResolutionError::InvalidStorage)?;
            if !is_connector_kind(declaration.kind) {
                continue;
            }
            let ends = self.authored_references(id, CONNECTOR_END_KINDS);
            let mut settled = Vec::with_capacity(ends.len());
            for (reference_id, reference) in &ends {
                let Some(target) = self.settled_target(*reference_id) else {
                    continue;
                };
                settled.push((target, *reference));
            }
            if settled.len() < 2 {
                // One settled end states no relationship to judge; the other end is already its
                // own unresolved-reference diagnostic.
                continue;
            }
            let families = settled
                .iter()
                .map(|(target, _)| self.declaration_family(*target))
                .collect::<Vec<_>>();
            // A metaclass family this publication does not classify -- a `#keyword`-prefixed
            // usage, a KerML feature -- states nothing about connectability, so the kind rules
            // decline to answer rather than reporting the missing classification as a fault. The
            // duplicate-pair rule below is unaffected: it compares identities, not kinds.
            let classified = families.iter().all(Option::is_some);
            let any_port = families
                .iter()
                .any(|family| matches!(family, Some((Family::Port, _))));
            // SysML 7.13.2/8.3.9: a connection links occurrences, so any end conforming to
            // OccurrenceUsage or OccurrenceDefinition (parts and items, but also actions, states,
            // constraints and requirements, as the cause-and-effect library connects them) is a
            // connectable participant. Only a non-occurrence end, such as an attribute, is the
            // modeling smell this guidance reports.
            let all_occurrences = settled.iter().all(|(target, _)| {
                self.storage.declaration(*target).is_some_and(|target| {
                    let kind = crate::model::element_kind::element_kind(target.kind);
                    kind.conforms_to(crate::ElementKind::OccurrenceUsage)
                        || kind.conforms_to(crate::ElementKind::OccurrenceDefinition)
                })
            });
            if classified && !any_port && !all_occurrences {
                diagnostics.push(self.declaration_message_diagnostic(
                    id,
                    DiagnosticCode::ConnectionContextInvalid,
                    DiagnosticSeverity::Warning,
                    None,
                )?);
            } else if classified && any_port {
                // A mixed connector states a port on one end and something else on the other; the
                // non-port end is the one that cannot carry the connection.
                for ((target, reference), family) in settled.iter().zip(families.iter()) {
                    if matches!(family, Some((Family::Port, _))) {
                        continue;
                    }
                    diagnostics.push(self.reference_message_diagnostic(
                        reference,
                        DiagnosticCode::ConnectionEndpointNotPort,
                        DiagnosticSeverity::Warning,
                        format!(
                            "Connector end '{}' does not resolve to a port.",
                            self.display_name(*target)
                        ),
                        Some((*target, RELATED_TARGET)),
                    )?);
                }
            }

            // Two connected ports must be typed by related definitions. Only settled effective
            // types are compared: a port with no effective type has nothing to conform to.
            //
            // SysML 8.4.10.2: the ends of a typed interface usage redefine the corresponding ends
            // of its interface definition, so end conformance is stated there and the pairwise
            // question does not arise here.
            let redefines_declared_ends = declaration.kind == DeclarationKind::InterfaceUsage
                && !self
                    .settled_targets(id, &[ReferenceKind::FeatureTyping])
                    .is_empty();
            if !redefines_declared_ends
                && settled.len() == 2
                && families
                    .iter()
                    .all(|family| matches!(family, Some((Family::Port, _))))
            {
                let left = settled[0].0;
                let right = settled[1].0;
                // A delegation connects a port of the connector's own context (`fuelIn`, one
                // segment) to a port of a nested part (`engine.fuelIn`): the outer port hands on
                // what it receives, so the two ends rightly share a direction.
                let segment_count = |reference: &AuthoredReference| {
                    self.storage
                        .paths
                        .get(reference.path)
                        .map_or(0, |(segments, _)| segments.len())
                };
                let delegates = matches!(
                    (segment_count(settled[0].1), segment_count(settled[1].1)),
                    (1, 2..) | (2.., 1)
                );
                let code = if self.types_are_unrelated(left, right)
                    && !self.ports_are_feature_compatible(left, right)
                {
                    Some(DiagnosticCode::PortTypeMismatch)
                } else if !delegates && self.ports_mirror_direction(left, right) {
                    reversed_ports.insert(port_pair(left, right));
                    Some(DiagnosticCode::FlowDirectionIncompatible)
                } else {
                    None
                };
                if let Some(code) = code {
                    let mut diagnostic = self.declaration_message_diagnostic(
                        id,
                        code.clone(),
                        DiagnosticSeverity::Warning,
                        Some(format!(
                            "{} Connecting '{}' to '{}'.",
                            code.describe(),
                            self.display_name(left),
                            self.display_name(right)
                        )),
                    )?;
                    diagnostic.related = Box::from([
                        self.related_declaration(left, RELATED_OTHER_END)?,
                        self.related_declaration(right, RELATED_OTHER_END)?,
                    ]);
                    diagnostics.push(diagnostic);
                }
            }
        }

        self.collect_interface_end_ports(declared, &mut reversed_ports, diagnostics)?;
        self.collect_interface_ends(declared, diagnostics)?;
        self.collect_binding_connectors(declared, diagnostics)?;
        let mismatched = self.collect_flow_payloads(declared, diagnostics)?;
        self.collect_flow_directions(declared, &reversed_ports, &mismatched, diagnostics)?;
        Ok(())
    }

    /// Reports a flow that would have to carry two unrelated item types at once: its `of` payload
    /// type is unrelated to the type of an item at its ends, or the types of its two ends are
    /// unrelated to each other.
    ///
    /// Modeling guidance, not a SysML constraint: the payload only subsets the source's output
    /// (`Transfers::sourceOutput`), and item definitions are not disjoint by default, so the OMG
    /// pilot accepts `flow of Water from tank.fuelOut.fuel to ...` when `fuel : Fuel`. A payload
    /// is reported when it neither specializes nor generalizes some settled type of the end.
    /// Only the ends that hold the payload are compared: a port, a part or an event occurrence
    /// at an end names where the payload goes, not what it is.
    ///
    /// Returns the flows it reported.
    pub(crate) fn collect_flow_payloads(
        &self,
        declared: &[DeclarationId],
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<BTreeSet<DeclarationId>, ResolutionError> {
        let mut reported = BTreeSet::new();
        for id in declared.iter().copied() {
            if !matches!(
                self.kind_of(id),
                Some(DeclarationKind::Flow) | Some(DeclarationKind::SuccessionFlow)
            ) {
                continue;
            }
            let payloads = self.authored_references(id, &[ReferenceKind::FlowPayloadType]);
            let before = diagnostics.len();
            self.collect_unrelated_payload(id, &payloads, diagnostics)?;
            if diagnostics.len() == before {
                self.collect_unrelated_flow_ends(id, &payloads, diagnostics)?;
            }
            if diagnostics.len() > before {
                reported.insert(id);
            }
        }
        Ok(reported)
    }

    /// Reports a flow whose `of` types are all unrelated to what one of its ends holds.
    ///
    /// `of x : A, B` carries one thing that is both, so an end that holds an `A` can hold it. A
    /// type that did not resolve has its own diagnostic and may be the one that fits.
    fn collect_unrelated_payload(
        &self,
        flow: DeclarationId,
        payloads: &[(AuthoredReferenceId, &AuthoredReference)],
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), ResolutionError> {
        let Some(payload_types) = self.flow_payload_types(payloads) else {
            return Ok(());
        };
        let Some((_, payload_reference)) = payloads.first() else {
            return Ok(());
        };
        let mut unrelated_ends = Vec::new();
        for end in self.settled_targets(
            flow,
            &[ReferenceKind::FlowSource, ReferenceKind::FlowTarget],
        ) {
            if !self.holds_flow_payload(end) {
                continue;
            }
            let end_types = self.types.effective_types(end);
            if end_types.is_empty() {
                continue;
            }
            // Every type of the end constrains what it holds, so the payload must be comparable
            // with each of them; the implicit library base types (`Item`) are comparable with any
            // item payload and never decide this alone.
            let related = end_types.iter().all(|(end_type, _)| {
                payload_types
                    .iter()
                    .any(|payload| self.types_may_be_related(*payload, *end_type))
            });
            if !related && !unrelated_ends.contains(&end) {
                unrelated_ends.push(end);
            }
        }
        let Some(first) = unrelated_ends.first().copied() else {
            return Ok(());
        };
        let names = payload_types
            .iter()
            .map(|payload| format!("'{}'", self.display_name(*payload)))
            .collect::<Vec<_>>()
            .join(", ");
        let mut diagnostic = self.reference_message_diagnostic(
            payload_reference,
            DiagnosticCode::FlowItemTypeIncompatible,
            DiagnosticSeverity::Warning,
            format!(
                "Flow payload {names} is unrelated to the type of '{}' at this flow's end.",
                self.known_name(first)
            ),
            None,
        )?;
        diagnostic.related = unrelated_ends
            .iter()
            .map(|end| self.related_declaration(*end, RELATED_FLOW_END))
            .collect::<Result<Vec<_>, _>>()?
            .into_boxed_slice();
        diagnostics.push(diagnostic);
        Ok(())
    }

    /// The types written after `of`, or `None` when one of them did not resolve.
    fn flow_payload_types(
        &self,
        payloads: &[(AuthoredReferenceId, &AuthoredReference)],
    ) -> Option<Vec<DeclarationId>> {
        payloads
            .iter()
            .map(|(reference, _)| self.settled_target(*reference))
            .collect()
    }

    /// Reports a streaming or succession flow whose source and target items have unrelated types.
    ///
    /// SysML 7.16.2: a flow receives its payload from the source's output feature and delivers it
    /// to the target's input feature, so what `flow a.p.fuel to b.p.exhaust;` moves is a value of
    /// both features. When neither end's type specializes the other's, nothing in the model says
    /// such a value exists. The flow is legal, because definitions are not disjoint by default.
    ///
    /// Not compared: a `message`, whose ends are events rather than the features that hold the
    /// payload; an end without an authored type; ends of which any two types are comparable; a
    /// type whose own specializations did not all resolve; a flow whose `of` type specializes both
    /// ends, which is how a model states that one thing is both; and ends that both redefine a
    /// standard library feature, because there the library chose the types (the `output` and
    /// `input` of `StateSpaceRepresentation::StateSpaceDynamics` are an `Output` and an `Input`).
    fn collect_unrelated_flow_ends(
        &self,
        flow: DeclarationId,
        payloads: &[(AuthoredReferenceId, &AuthoredReference)],
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), ResolutionError> {
        if self
            .storage
            .declaration_facts(flow)
            .is_some_and(|facts| facts.is_message)
        {
            return Ok(());
        }
        let sources = self.authored_references(flow, &[ReferenceKind::FlowSource]);
        let targets = self.authored_references(flow, &[ReferenceKind::FlowTarget]);
        let ([(source_id, _)], [(target_id, target_reference)]) = (&sources[..], &targets[..])
        else {
            return Ok(());
        };
        let (Some(source), Some(target)) = (
            self.settled_target(*source_id),
            self.settled_target(*target_id),
        ) else {
            return Ok(());
        };
        if !self.holds_flow_payload(source) || !self.holds_flow_payload(target) {
            return Ok(());
        }
        let (Some(source_types), Some(target_types)) = (
            self.authored_feature_types(source),
            self.authored_feature_types(target),
        ) else {
            return Ok(());
        };
        let comparable = source_types.iter().any(|source_type| {
            target_types
                .iter()
                .any(|target_type| self.types_may_be_related(*source_type, *target_type))
        });
        if source_types.is_empty()
            || target_types.is_empty()
            || comparable
            || (self.redefines_library_feature(source) && self.redefines_library_feature(target))
        {
            return Ok(());
        }
        let specializes_an_end = |payload: DeclarationId, end_types: &BTreeSet<DeclarationId>| {
            end_types.iter().any(|end_type| {
                self.conformance(payload, *end_type, SpecializationScope::AnySpecialization)
                    != Conformance::DoesNotConform
            })
        };
        let payload_is_both = self.flow_payload_types(payloads).is_none_or(|types| {
            [&source_types, &target_types].into_iter().all(|ends| {
                types
                    .iter()
                    .any(|payload| specializes_an_end(*payload, ends))
            })
        });
        if payload_is_both {
            return Ok(());
        }
        let names = |types| self.most_specific_type_names(types, "");
        let mut diagnostic = self.reference_message_diagnostic(
            target_reference,
            DiagnosticCode::FlowItemTypeIncompatible,
            DiagnosticSeverity::Warning,
            format!(
                "This flow carries {} from '{}', but '{}' expects {}, and neither type specializes the other (modeling guidance: SysML allows it).",
                names(&source_types),
                self.known_name(source),
                self.known_name(target),
                names(&target_types)
            ),
            None,
        )?;
        diagnostic.related = Box::from([
            self.related_declaration(source, RELATED_FLOW_END)?,
            self.related_declaration(target, RELATED_FLOW_END)?,
        ]);
        diagnostics.push(diagnostic);
        Ok(())
    }

    /// The names of the most specific of `types`, quoted and each behind `mark`: enough to tell the
    /// reader what a feature holds.
    fn most_specific_type_names(&self, types: &BTreeSet<DeclarationId>, mark: &str) -> String {
        let mut names = self
            .most_specific_types(types)
            .iter()
            .map(|id| format!("'{mark}{}'", self.display_name(*id)))
            .collect::<Vec<_>>();
        names.sort_unstable();
        names.join(", ")
    }

    /// Whether a feature at a flow's end holds the payload, so that its type says what flows.
    ///
    /// An item, a value or a parameter does, and so does a part with a direction (`out part`). A
    /// port, a part without one, or an event occurrence (`message m of Publish from a.sent to
    /// b.received;`) names who sends and receives, and its type says nothing about what flows.
    fn holds_flow_payload(&self, end: DeclarationId) -> bool {
        matches!(
            self.declaration_family(end),
            Some((Family::Item | Family::Attribute | Family::Enumeration, _))
        ) || self.kind_of(end) == Some(DeclarationKind::ParameterUsage)
            || matches!(self.declaration_family(end), Some((Family::Part, _)))
                && self
                    .storage
                    .declaration_facts(end)
                    .is_some_and(|facts| facts.direction.is_some())
    }

    /// Whether either type may specialize the other: `false` only when both directions are
    /// decided and neither holds.
    fn types_may_be_related(&self, left: DeclarationId, right: DeclarationId) -> bool {
        [(left, right), (right, left)]
            .into_iter()
            .any(|(specific, general)| {
                self.conformance(specific, general, SpecializationScope::AnySpecialization)
                    != Conformance::DoesNotConform
            })
    }

    /// The types the author gave a feature, on the feature itself or on a feature it subsets,
    /// references or redefines. Empty for a feature that states no type anywhere: the library
    /// base type every item or attribute has is implied, not authored, and is left out.
    ///
    /// `None` when the answer is not settled, because one of those references or a specialization
    /// of one of the types did not resolve.
    fn authored_feature_types(&self, feature: DeclarationId) -> Option<BTreeSet<DeclarationId>> {
        let mut types = BTreeSet::new();
        let mut visited = BTreeSet::new();
        let mut pending = vec![feature];
        while let Some(current) = pending.pop() {
            if !visited.insert(current) {
                continue;
            }
            for (reference, _) in self.authored_references(current, &[ReferenceKind::FeatureTyping])
            {
                let definition = self.settled_target(reference)?;
                if self.specialization_hierarchy_is_unsettled(definition) {
                    return None;
                }
                types.insert(definition);
            }
            for (reference, _) in self.authored_references(
                current,
                &[
                    ReferenceKind::Subsetting,
                    ReferenceKind::References,
                    ReferenceKind::Redefinition,
                ],
            ) {
                pending.push(self.settled_target(reference)?);
            }
            pending.extend(self.redefined_features(current));
        }
        Some(types)
    }

    /// Whether a feature is, or redefines at any depth, one declared by the standard library.
    fn redefines_library_feature(&self, feature: DeclarationId) -> bool {
        let mut visited = BTreeSet::new();
        let mut pending = vec![feature];
        while let Some(current) = pending.pop() {
            if !visited.insert(current) {
                continue;
            }
            if self
                .storage
                .declaration(current)
                .and_then(|declaration| self.storage.document(declaration.document))
                .is_some_and(|document| document.role == SourceRole::StandardLibrary)
            {
                return true;
            }
            pending.extend(self.redefined_features(current));
        }
        false
    }

    /// The features one feature redefines directly, stated by the author or implied (a parameter
    /// redefines the one at its position).
    fn redefined_features(
        &self,
        feature: DeclarationId,
    ) -> impl Iterator<Item = DeclarationId> + '_ {
        self.types
            .supertypes(feature)
            .iter()
            .filter(|(_, scopes)| scopes & ScopeBits::Redefinition.bit() != 0)
            .map(|(general, _)| *general)
    }

    /// Reports interface ends that declare no port type.
    ///
    /// An end that references another feature (`end e ::> p;`) inherits its type from what it
    /// references, so it is not required to declare one.
    pub(crate) fn collect_interface_ends(
        &self,
        declared: &[DeclarationId],
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), ResolutionError> {
        for id in declared.iter().copied() {
            let Some(owner) = self.storage.declaration(id).and_then(|value| value.owner) else {
                continue;
            };
            if self.kind_of(owner) != Some(DeclarationKind::InterfaceDefinition) {
                continue;
            }
            if self
                .storage
                .declaration_facts(id)
                .is_none_or(|facts| facts.positional_end.is_none())
            {
                continue;
            }
            if !self
                .authored_references(
                    id,
                    &[ReferenceKind::FeatureTyping, ReferenceKind::References],
                )
                .is_empty()
            {
                continue;
            }
            diagnostics.push(self.declaration_message_diagnostic(
                id,
                DiagnosticCode::InterfaceEndInvalid,
                DiagnosticSeverity::Warning,
                Some(format!(
                    "Interface end '{}' declares no port type.",
                    self.display_name(id)
                )),
            )?);
        }
        Ok(())
    }

    /// Reports an end of a typed interface usage whose port does not fit the definition's end at
    /// the same position.
    ///
    /// The end redefines the definition's end and reference-subsets the port (SysML 8.4.10.2), so
    /// it has the types of both, whether it is written with a name (`connect s ::> a.p to ...`) or
    /// bare (`connect a.p to ...`). Two faults follow, and at most one is reported per end:
    ///
    /// - The port definitions are unrelated ([`Self::unrelated_interface_end_types`]). When both
    ///   declare a feature of one name, the end inherits two memberships it cannot tell apart,
    ///   which KerML 8.3.2.4.5 `validateNamespaceDistinguishibility` forbids: an error. Otherwise
    ///   the model is legal, because port definitions are not disjoint by default: a warning.
    /// - The port's directed items go the other way (`end in1 : ~P` referencing a port typed `P`).
    ///   Modeling guidance, not a SysML constraint: port definitions are not disjoint from their
    ///   conjugates. But SysML 7.12.1 says a transfer goes from the `out` features of one port to
    ///   the matching `in` features of the other, and the flows the definition declares at this
    ///   end then run against the port's own directions. An end that names a port of the
    ///   connector's own context (one segment, a delegation from the boundary inward) is not
    ///   compared: seen from inside, a boundary port's directions are reversed.
    ///
    /// Adds the ports of an interface with a reversed end to `reversed_ports`.
    pub(crate) fn collect_interface_end_ports(
        &self,
        declared: &[DeclarationId],
        reversed_ports: &mut BTreeSet<PortPair>,
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), ResolutionError> {
        for id in declared.iter().copied() {
            if self.kind_of(id) != Some(DeclarationKind::InterfaceUsage) {
                continue;
            }
            let ends = self.interface_end_ports(id);
            for connected in &ends {
                let reference = self
                    .storage
                    .references
                    .get(connected.reference.index())
                    .ok_or(ResolutionError::InvalidStorage)?;
                let (end, port) = (connected.end, connected.port);
                let (code, severity, message) = if let Some(types) =
                    self.unrelated_interface_end_types(connected)
                {
                    let consequence = match &types.shared_name {
                            Some(name) => format!(
                                "both declare '{name}', so the end inherits two features it cannot tell apart"
                            ),
                            None => "modeling guidance: SysML allows it".to_owned(),
                        };
                    (
                            DiagnosticCode::PortTypeMismatch,
                            if types.shared_name.is_some() {
                                DiagnosticSeverity::Error
                            } else {
                                DiagnosticSeverity::Warning
                            },
                            format!(
                                "Interface end '{}' takes a port typed {}, but '{}' is typed {}, and neither type specializes the other ({consequence}).",
                                self.display_name(end),
                                self.authored_type_names(end, &types.expected),
                                self.display_name(port),
                                self.authored_type_names(port, &types.actual),
                            ),
                        )
                } else if let Some(item) = self.reversed_interface_item(reference, end, port) {
                    if let [left, right] = &ends[..] {
                        reversed_ports.insert(port_pair(left.port, right.port));
                    }
                    (
                            DiagnosticCode::InterfaceEndDirectionReversed,
                            DiagnosticSeverity::Warning,
                            format!(
                                "Interface end '{}' references '{}', whose '{}' goes the other way: the flows '{}' declares at this end run against the port's direction (modeling guidance: SysML allows it).",
                                self.display_name(end),
                                self.display_name(port),
                                self.storage.symbol(item).unwrap_or("<anonymous>"),
                                self.display_name(connected.definition)
                            ),
                        )
                } else {
                    continue;
                };
                let mut diagnostic = self.reference_message_diagnostic(
                    reference,
                    code,
                    severity,
                    message,
                    Some((end, RELATED_INTERFACE_END)),
                )?;
                diagnostic.related = Box::from([
                    self.related_declaration(end, RELATED_INTERFACE_END)?,
                    self.related_declaration(port, RELATED_TARGET)?,
                ]);
                diagnostics.push(diagnostic);
            }
        }
        Ok(())
    }

    /// Each end of a typed interface usage that names a port, with the end of the interface
    /// definition it redefines: the one at the same position, owned or inherited.
    ///
    /// Empty for an interface with no definition or with several, and for an end that names
    /// something other than a port, which `interface_usage_end_not_port` reports.
    fn interface_end_ports(&self, interface: DeclarationId) -> Vec<InterfaceEndPort> {
        let [definition] = self.settled_targets(interface, &[ReferenceKind::FeatureTyping])[..]
        else {
            return Vec::new();
        };
        let expected = self.types.end_features(definition).collect::<Vec<_>>();
        self.connector_end_sources(interface)
            .into_iter()
            .enumerate()
            .filter_map(|(index, source)| {
                let (declared, reference) = match source {
                    ConnectorEndSource::Bare(reference) => (None, reference),
                    ConnectorEndSource::Declared {
                        declaration,
                        reference,
                    } => (Some(declaration), reference?),
                };
                let position = declared
                    .and_then(|end| self.storage.declaration_facts(end)?.positional_end)
                    .and_then(|position| usize::try_from(position).ok())
                    .unwrap_or(index);
                let Some(OwnedEndFeature::Declared(end)) = expected.get(position) else {
                    return None;
                };
                let port = self.settled_target(reference)?;
                matches!(self.declaration_family(port), Some((Family::Port, _))).then_some(
                    InterfaceEndPort {
                        definition,
                        end: *end,
                        declared,
                        reference,
                        port,
                    },
                )
            })
            .collect()
    }

    /// The types of an interface end and of the port it names, when no type of one is related to
    /// a type of the other. An end or a port without an authored type states nothing to compare.
    fn unrelated_interface_end_types(
        &self,
        connected: &InterfaceEndPort,
    ) -> Option<UnrelatedInterfaceEnd> {
        let (expected, actual) = self.unrelated_authored_types(connected.end, connected.port)?;
        let mut queries = self.inherited_feature_queries();
        let mut features = |types: &BTreeSet<DeclarationId>| {
            types
                .iter()
                .flat_map(|ty| {
                    let mut members = self.owned_feature_members(*ty);
                    members.extend(queries.members(*ty));
                    members
                })
                .filter(|member| self.is_workspace_declaration(*member))
                .collect::<BTreeSet<_>>()
        };
        let (expected_features, actual_features) = (features(&expected), features(&actual));
        let shared_name = expected_features
            .iter()
            .filter(|feature| !actual_features.contains(feature))
            .filter_map(|feature| Some((*feature, self.effective_name(*feature)?)))
            .find(|(feature, name)| {
                actual_features.iter().any(|other| {
                    !expected_features.contains(other)
                        && self.effective_name(*other) == Some(*name)
                        && self.first_collision(&[*feature, *other]).is_some()
                })
            })
            .map(|(_, name)| name.into());
        Some(UnrelatedInterfaceEnd {
            expected,
            actual,
            shared_name,
        })
    }

    /// The first directed item of `end` that `port` declares in the opposite direction.
    fn reversed_interface_item(
        &self,
        reference: &AuthoredReference,
        end: DeclarationId,
        port: DeclarationId,
    ) -> Option<crate::model::NameId> {
        let segments = self
            .storage
            .paths
            .get(reference.path)
            .map_or(0, |(segments, _)| segments.len());
        if segments < 2 {
            return None;
        }
        let port_features = self.port_directed_features(port);
        self.port_directed_features(end)
            .into_iter()
            .find_map(
                |(name, direction)| match (direction, port_features.get(&name)?) {
                    (ParameterDirection::In, ParameterDirection::Out)
                    | (ParameterDirection::Out, ParameterDirection::In) => Some(name),
                    _ => None,
                },
            )
    }

    /// The names of the types a feature is authored with, behind the `~` of a conjugated port typing.
    fn authored_type_names(
        &self,
        feature: DeclarationId,
        types: &BTreeSet<DeclarationId>,
    ) -> String {
        let mark = if self.port_is_conjugated(feature) {
            "~"
        } else {
            ""
        };
        self.most_specific_type_names(types, mark)
    }

    /// Reports a binding connector whose two ends have unrelated types.
    pub(crate) fn collect_binding_connectors(
        &self,
        declared: &[DeclarationId],
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), ResolutionError> {
        for id in declared.iter().copied() {
            if !matches!(
                self.kind_of(id),
                Some(DeclarationKind::Bind) | Some(DeclarationKind::KermlBinding)
            ) {
                continue;
            }
            // SysML 7.13.3 (p. 72): each end of a binding reference-subsets the related feature,
            // and KerML 8.3.3.3.9 ReferenceSubsetting references a Feature, so naming a
            // definition (`bind powerUnit = Engine;`) is invalid.
            self.collect_target_kind(
                id,
                &[ReferenceKind::BindSource, ReferenceKind::BindTarget],
                |kind| {
                    crate::model::element_kind::element_kind(kind)
                        .conforms_to(sysml_contract::ElementKind::Feature)
                },
                DiagnosticCode::BindingEndNotFeature,
                DiagnosticSeverity::Error,
                diagnostics,
            )?;
            let source = self.settled_targets(id, &[ReferenceKind::BindSource]);
            let target = self.settled_targets(id, &[ReferenceKind::BindTarget]);
            let (Some(source), Some(target)) = (source.first(), target.first()) else {
                continue;
            };
            // SysML 8.2.3.13, note: "The usage-nodes at the ends of a binding-connection must be of
            // compatible types." No validation constraint says so, and two definitions that do not
            // specialize each other can still classify one thing, so it stays a warning.
            let Some((source_types, target_types)) =
                self.unrelated_authored_types(*source, *target)
            else {
                continue;
            };
            // `binding_data_type_to_class` already rejects this one.
            if self.data_type_bound_to_class(*source, *target)?.is_some() {
                continue;
            }
            let mut diagnostic = self.declaration_message_diagnostic(
                id,
                DiagnosticCode::BindingConnectorIncompatible,
                DiagnosticSeverity::Warning,
                Some(format!(
                    "This binding makes '{}' and '{}' the same thing, but one is typed {} and the other {}, and neither type specializes the other.",
                    self.display_name(*source),
                    self.display_name(*target),
                    self.authored_type_names(*source, &source_types),
                    self.authored_type_names(*target, &target_types),
                )),
            )?;
            diagnostic.related = Box::from([
                self.related_declaration(*source, RELATED_OTHER_END)?,
                self.related_declaration(*target, RELATED_OTHER_END)?,
            ]);
            diagnostics.push(diagnostic);
        }
        Ok(())
    }

    /// Whether two port types offer each other the same features.
    ///
    /// SysML connects ports whose *definitions* are unrelated all the time -- a spigot's `out item
    /// water` meets an inlet's `in item water`, and neither definition specializes the other. What
    /// makes the connection valid is that each end offers the feature the other expects, so this
    /// compares the feature sets rather than the definitions.
    ///
    /// A port with no features has nothing to match, so the question falls back to the definitions.
    pub(crate) fn ports_are_feature_compatible(
        &self,
        left: DeclarationId,
        right: DeclarationId,
    ) -> bool {
        let left_features = self.port_features(left);
        let right_features = self.port_features(right);
        if left_features.is_empty() || right_features.is_empty() {
            return false;
        }
        if left_features.keys().ne(right_features.keys()) {
            return false;
        }
        left_features.iter().all(|(name, left_types)| {
            right_features.get(name).is_some_and(|right_types| {
                left_types.is_empty()
                    || right_types.is_empty()
                    || left_types.iter().any(|left| {
                        right_types.iter().any(|right| {
                            self.conformance(*left, *right, SpecializationScope::AnySpecialization)
                                == Conformance::Conforms
                                || self.conformance(
                                    *right,
                                    *left,
                                    SpecializationScope::AnySpecialization,
                                ) == Conformance::Conforms
                        })
                    })
            })
        })
    }

    /// The named features a port offers, with the effective types of each.
    ///
    /// Read through the port's effective types and their specializations, so a port typed by a
    /// definition that inherits its features offers them too.
    pub(crate) fn port_features(
        &self,
        port: DeclarationId,
    ) -> BTreeMap<Box<str>, Vec<DeclarationId>> {
        let mut features: BTreeMap<Box<str>, Vec<DeclarationId>> = BTreeMap::new();
        let mut owners = self
            .types
            .effective_types(port)
            .iter()
            .map(|(target, _)| *target)
            .collect::<Vec<_>>();
        let direct = owners.clone();
        for owner in direct {
            owners.extend(
                self.types
                    .supertypes(owner)
                    .iter()
                    .map(|(target, _)| *target),
            );
        }
        for owner in owners {
            for child in self.child_declarations(owner) {
                let Some(name) = self
                    .storage
                    .declaration(*child)
                    .and_then(|declaration| declaration.name.resolved())
                    .and_then(|name| self.storage.symbol(name))
                else {
                    continue;
                };
                let types = self
                    .types
                    .effective_types(*child)
                    .iter()
                    .map(|(target, _)| *target)
                    .collect::<Vec<_>>();
                features.entry(name.into()).or_insert(types);
            }
        }
        features
    }

    /// Whether two connected ports present the same direction to each other.
    ///
    /// SysML conjugation is what makes a connection carry anything: one end offers `in x` and the
    /// other, conjugated, offers it as `out x`. Two ends of comparable types with the *same*
    /// conjugation therefore mirror each other, and nothing flows.
    ///
    /// The directed features the two ends share by name are compared pairwise, each seen through
    /// its own end's conjugation ([`Self::port_directed_features`]): the ends mirror when at least
    /// one such pair exists and every pair is `in`/`in` or `out`/`out`. A port definition with
    /// one feature in each direction (`out fuelSupply; in fuelReturn;`) connected to itself
    /// without `~` mirrors on both features. A shared `inout` feature, or one pair that does
    /// complement, lets something flow. Ends that share no directed feature name are compared as
    /// wholes ([`Self::port_feature_direction`]): only two ends that both flow purely in, or
    /// purely out, mirror. A port that declares no directed feature carries no direction to
    /// mirror, so the question does not arise.
    pub(crate) fn ports_mirror_direction(&self, left: DeclarationId, right: DeclarationId) -> bool {
        if self.types_are_unrelated(left, right) {
            return false;
        }
        let right_features = self.port_directed_features(right);
        let mut mirrored = false;
        for (name, left_direction) in self.port_directed_features(left) {
            let Some(right_direction) = right_features.get(&name) else {
                continue;
            };
            match (left_direction, *right_direction) {
                (ParameterDirection::In, ParameterDirection::In)
                | (ParameterDirection::Out, ParameterDirection::Out) => mirrored = true,
                (ParameterDirection::In, ParameterDirection::Out)
                | (ParameterDirection::Out, ParameterDirection::In)
                | (ParameterDirection::InOut, _)
                | (_, ParameterDirection::InOut) => return false,
            }
        }
        if mirrored {
            return true;
        }
        // Compare what each end actually lets flow, after its own conjugation: two related port
        // definitions may still declare opposite directions (`HandPort :> DriverCmdPort` with
        // `out` items against an `in` command port), and a port with both directions can always
        // exchange something. Only two ends that both flow purely in, or purely out, mirror.
        matches!(
            (
                self.port_feature_direction(left),
                self.port_feature_direction(right),
            ),
            (Some(ParameterDirection::In), Some(ParameterDirection::In))
                | (Some(ParameterDirection::Out), Some(ParameterDirection::Out))
        )
    }

    /// The named directed features of a port, each with the direction it has as seen from the
    /// port: those the port usage declares itself first, then those its definitions declare, a
    /// conjugated typing reversing a definition's directions. The first declaration of a name
    /// wins, so a usage's own feature overrides its definition's. Features a definition inherits
    /// are not followed, as in [`Self::port_feature_direction`].
    pub(crate) fn port_directed_features(
        &self,
        port: DeclarationId,
    ) -> BTreeMap<crate::model::NameId, ParameterDirection> {
        let mut features = BTreeMap::new();
        let mut collect = |owner: DeclarationId, conjugated: bool| {
            for child in self.child_declarations(owner).iter().copied() {
                let (Some(declaration), Some(direction)) = (
                    self.storage.declaration(child),
                    self.storage
                        .declaration_facts(child)
                        .and_then(|facts| facts.direction),
                ) else {
                    continue;
                };
                let Some(name) = declaration.name.resolved() else {
                    continue;
                };
                let direction = match (conjugated, direction) {
                    (true, ParameterDirection::In) => ParameterDirection::Out,
                    (true, ParameterDirection::Out) => ParameterDirection::In,
                    (_, direction) => direction,
                };
                features.entry(name).or_insert(direction);
            }
        };
        collect(port, false);
        for (definition, _) in self.types.effective_types(port) {
            collect(
                *definition,
                self.typed_through_conjugation(port, *definition),
            );
        }
        features
    }

    /// Whether a port's authored typing conjugates the definition it names (`port p : ~PD;`).
    pub(crate) fn port_is_conjugated(&self, port: DeclarationId) -> bool {
        self.authored_references(port, &[ReferenceKind::FeatureTyping])
            .iter()
            .any(|(_, reference)| reference.flags.conjugated)
    }

    /// Whether `feature` is typed by `definition` through a conjugated typing (`~PD`).
    ///
    /// The typing may be authored on the feature itself or inherited from the feature that
    /// authored it (`port :>> p { ... }` keeps `p : ~PD`): the effective-type row names which
    /// declaration authored each typing, and the conjugation is that authored reference's flag.
    pub(crate) fn typed_through_conjugation(
        &self,
        feature: DeclarationId,
        definition: DeclarationId,
    ) -> bool {
        self.types
            .effective_types(feature)
            .iter()
            .filter(|(target, _)| *target == definition)
            .any(|(_, source)| {
                let origin = match source {
                    crate::index::types::EffectiveTypeSource::Direct => feature,
                    crate::index::types::EffectiveTypeSource::Inherited(from) => *from,
                };
                self.authored_references(origin, &[ReferenceKind::FeatureTyping])
                    .iter()
                    .any(|(reference_id, reference)| {
                        reference.flags.conjugated
                            && self.settled_target(*reference_id) == Some(definition)
                    })
            })
    }

    /// The direction the directed features of a port give it as a whole: `in` when they all
    /// flow in, `out` when they all flow out, `inout` when both occur. The features are those
    /// the port usage declares itself and those its definitions declare; a conjugated typing
    /// reverses the directions of the definition's features. `None` when no directed feature
    /// is found, which says nothing either way: features a definition inherits are not
    /// followed.
    pub(crate) fn port_feature_direction(&self, port: DeclarationId) -> Option<ParameterDirection> {
        let directions = |owner: DeclarationId| {
            self.child_declarations(owner)
                .iter()
                .filter_map(|child| self.storage.declaration_facts(*child)?.direction)
                .collect::<Vec<_>>()
        };
        let mut found = directions(port);
        for (definition, _) in self.types.effective_types(port) {
            let conjugated = self.typed_through_conjugation(port, *definition);
            found.extend(directions(*definition).into_iter().map(|direction| {
                match (conjugated, direction) {
                    (true, ParameterDirection::In) => ParameterDirection::Out,
                    (true, ParameterDirection::Out) => ParameterDirection::In,
                    (_, direction) => direction,
                }
            }));
        }
        let flows_in = found.iter().any(|d| !matches!(d, ParameterDirection::Out));
        let flows_out = found.iter().any(|d| !matches!(d, ParameterDirection::In));
        match (flows_in, flows_out) {
            (true, true) => Some(ParameterDirection::InOut),
            (true, false) => Some(ParameterDirection::In),
            (false, true) => Some(ParameterDirection::Out),
            (false, false) => None,
        }
    }

    /// Whether two features both have effective types and no pair of them is comparable.
    ///
    /// Answers `false` when either side has no effective type: that is a question this publication
    /// cannot answer, and answering it as "unrelated" would report the absence of a type as a
    /// mismatch. Comparability rather than conformance in one direction, for the same reason the
    /// value rules use it: either side may legitimately be the narrower one.
    pub(crate) fn types_are_unrelated(&self, left: DeclarationId, right: DeclarationId) -> bool {
        let left_types = self.types.effective_types(left);
        let right_types = self.types.effective_types(right);
        if left_types.is_empty() || right_types.is_empty() {
            return false;
        }
        !left_types.iter().any(|(left, _)| {
            right_types.iter().any(|(right, _)| {
                self.conformance(*left, *right, SpecializationScope::AnySpecialization)
                    == Conformance::Conforms
                    || self.conformance(*right, *left, SpecializationScope::AnySpecialization)
                        == Conformance::Conforms
            })
        })
    }

    /// The authored types of two features, when both have some and no pair of them is comparable.
    ///
    /// Only the most specific types of each are compared. An end `end port s : ImagePort` also
    /// redefines `Interfaces::BinaryInterface::source : Port`, and every port definition
    /// specializes `Port`, so comparing that general too would relate any two ports.
    fn unrelated_authored_types(
        &self,
        left: DeclarationId,
        right: DeclarationId,
    ) -> Option<(BTreeSet<DeclarationId>, BTreeSet<DeclarationId>)> {
        let left = self.most_specific_types(&self.authored_feature_types(left)?);
        let right = self.most_specific_types(&self.authored_feature_types(right)?);
        let related = left.iter().any(|left| {
            right
                .iter()
                .any(|right| self.types_may_be_related(*left, *right))
        });
        (!left.is_empty() && !right.is_empty() && !related).then_some((left, right))
    }

    /// The type a feature was given that no type in `actual` is comparable with, when that holds for
    /// every type it was given. `None` for a feature without an authored type.
    pub(crate) fn unrelated_expected_type(
        &self,
        actual: &[DeclarationId],
        feature: DeclarationId,
    ) -> Option<DeclarationId> {
        let actual = self.most_specific_types(&actual.iter().copied().collect());
        let expected = self.most_specific_authored_types(feature)?;
        let related = expected.iter().any(|expected| {
            actual
                .iter()
                .any(|actual| self.types_may_be_related(*actual, *expected))
        });
        expected.first().copied().filter(|_| !related)
    }

    /// The types a feature was given, without those another of them specializes. `None` when they are
    /// not settled.
    pub(crate) fn most_specific_authored_types(
        &self,
        feature: DeclarationId,
    ) -> Option<BTreeSet<DeclarationId>> {
        Some(self.most_specific_types(&self.authored_feature_types(feature)?))
    }

    /// `types` without those another of them specializes.
    fn most_specific_types(&self, types: &BTreeSet<DeclarationId>) -> BTreeSet<DeclarationId> {
        types
            .iter()
            .copied()
            .filter(|general| {
                !types.iter().any(|specific| {
                    specific != general
                        && self.conformance(
                            *specific,
                            *general,
                            SpecializationScope::AnySpecialization,
                        ) == Conformance::Conforms
                })
            })
            .collect()
    }

    // ------------------------------------------------------------------------------------------
    // Behavior conformance
    // ------------------------------------------------------------------------------------------

    pub(crate) fn collect_behavior_structure(
        &self,
        declared: &[DeclarationId],
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), ResolutionError> {
        for id in declared.iter().copied() {
            let kind = self.kind_of(id).ok_or(ResolutionError::InvalidStorage)?;
            self.collect_succession_guard(id, diagnostics)?;
            match kind {
                DeclarationKind::PerformActionUsage => {
                    for (reference_id, reference) in self.authored_references(
                        id,
                        &[ReferenceKind::FeatureTyping, ReferenceKind::References],
                    ) {
                        let Some(target) = self.settled_target(reference_id) else {
                            continue;
                        };
                        let Some(target_kind) = self.kind_of(target) else {
                            continue;
                        };
                        // A directed parameter is undecidable here: the pinned parser consumes
                        // the kind keyword of `in action body { ... }` (`Actions.sysml`) without
                        // recording it, so an action parameter and a value parameter reach
                        // semantics as the same `ParameterUsage` (planning/UPSTREAM_PARSER_GAPS.md,
                        // gap 82). Reporting it would name a defect the author did not write.
                        // SysML 8.3.17.14 `validatePerformActionUsageReference` asks for an
                        // ActionUsage. States, calculations, cases, use cases, analyses,
                        // verifications and flows all are ActionUsages, so the family hierarchy
                        // answers it rather than a list of action kinds.
                        if is_action_kind(target_kind)
                            || crate::model::metaclass::classify(target_kind).is_some_and(
                                |(family, _)| {
                                    crate::model::metaclass::descends_from(family, Family::Action)
                                },
                            )
                            || target_kind == DeclarationKind::ParameterUsage
                        {
                            continue;
                        }
                        diagnostics.push(self.reference_message_diagnostic(
                            reference,
                            DiagnosticCode::PerformTargetInvalidKind,
                            DiagnosticSeverity::Error,
                            format!(
                                "Performed behavior '{}' does not resolve to an action.",
                                self.display_name(target)
                            ),
                            Some((target, RELATED_TARGET)),
                        )?);
                    }
                }
                DeclarationKind::Transition => {
                    self.collect_transition(id, diagnostics)?;
                }
                DeclarationKind::InitialState => {
                    for (reference_id, reference) in
                        self.authored_references(id, &[ReferenceKind::InitialState])
                    {
                        let Some(target) = self.settled_target(reference_id) else {
                            continue;
                        };
                        let Some(target_kind) = self.kind_of(target) else {
                            continue;
                        };
                        // A definition is reported as `connector_end_not_feature`.
                        if is_state_kind(target_kind)
                            || !crate::model::element_kind::element_kind(target_kind)
                                .conforms_to(crate::ElementKind::Feature)
                        {
                            continue;
                        }
                        diagnostics.push(self.reference_message_diagnostic(
                            reference,
                            DiagnosticCode::InitialStateInvalidTarget,
                            DiagnosticSeverity::Warning,
                            format!(
                                "Initial transition target '{}' does not resolve to a state.",
                                self.display_name(target)
                            ),
                            Some((target, RELATED_TARGET)),
                        )?);
                    }
                }
                DeclarationKind::Succession => {
                    // SysML 7.13.5 (p. 73): "The related features of a succession must be
                    // occurrence usages", wherever the succession is owned. Outside an action
                    // body only that rule is judged; the not-an-action warning is action-only.
                    let in_action_body = self
                        .storage
                        .declaration(id)
                        .and_then(|declaration| declaration.owner)
                        .and_then(|owner| self.kind_of(owner))
                        .is_some_and(is_action_body_kind);
                    for (reference_id, reference) in
                        self.authored_references(id, &[ReferenceKind::Succession])
                    {
                        let Some(target) = self.settled_target(reference_id) else {
                            continue;
                        };
                        let Some(target_kind) = self.kind_of(target) else {
                            continue;
                        };
                        // A parameter carries an item between actions rather than being one, so a
                        // succession naming one sequences nothing this rule can judge.
                        if is_action_kind(target_kind)
                            || target_kind == DeclarationKind::ParameterUsage
                        {
                            continue;
                        }
                        let metaclass = crate::model::element_kind::element_kind(target_kind);
                        // Reported as `connector_end_not_feature`.
                        if !metaclass.conforms_to(crate::ElementKind::Feature) {
                            continue;
                        }
                        // SysML 7.17.5: a succession orders occurrences, so an item, part or
                        // other occurrence is a legal end even when it is not an action.
                        if metaclass.conforms_to(crate::ElementKind::OccurrenceUsage) {
                            continue;
                        }
                        // An attribute is not an occurrence: the succession is invalid.
                        if metaclass.conforms_to(crate::ElementKind::AttributeUsage) {
                            diagnostics.push(self.reference_message_diagnostic(
                                reference,
                                DiagnosticCode::SuccessionEndpointNotOccurrence,
                                DiagnosticSeverity::Error,
                                format!(
                                    "Succession endpoint '{}' is an attribute, not an occurrence; a succession can only order occurrences.",
                                    self.display_name(target)
                                ),
                                Some((target, RELATED_TARGET)),
                            )?);
                            continue;
                        }
                        if !in_action_body {
                            continue;
                        }
                        diagnostics.push(self.reference_message_diagnostic(
                            reference,
                            DiagnosticCode::SuccessionEndpointInvalid,
                            DiagnosticSeverity::Warning,
                            format!(
                                "Succession endpoint '{}' does not resolve to an action.",
                                self.display_name(target)
                            ),
                            Some((target, RELATED_TARGET)),
                        )?);
                    }
                }
                _ => {}
            }

            for (reference_id, reference) in
                self.authored_references(id, &[ReferenceKind::AcceptPayloadType])
            {
                let Some(target) = self.settled_target(reference_id) else {
                    continue;
                };
                let Some((family, _)) = self.declaration_family(target) else {
                    continue;
                };
                if matches!(
                    family,
                    Family::Item | Family::Part | Family::Attribute | Family::Occurrence
                ) {
                    continue;
                }
                diagnostics.push(self.reference_message_diagnostic(
                    reference,
                    DiagnosticCode::AcceptPayloadIncompatible,
                    DiagnosticSeverity::Warning,
                    format!(
                        "Accept payload type '{}' cannot carry an item.",
                        self.display_name(target)
                    ),
                    Some((target, RELATED_TARGET)),
                )?);
            }
        }

        Ok(())
    }

    /// SysML 8.3.18.8 `validateTransitionFeatureMembershipGuardExpression` for a conditional
    /// succession, which is a `TransitionUsage` that lowering keeps on the declaration the
    /// succession is written with: a `Succession`, or whatever an inline `if ... then` declares.
    fn collect_succession_guard(
        &self,
        id: DeclarationId,
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), ResolutionError> {
        for guard in self.child_declarations(id).iter().copied().filter(|child| {
            self.storage
                .declaration_facts(*child)
                .is_some_and(|facts| facts.is_succession_guard)
        }) {
            if self.condition_is_non_boolean(guard) {
                diagnostics.push(self.declaration_diagnostic(
                    guard,
                    DiagnosticCode::TransitionGuardNonBoolean,
                    DiagnosticSeverity::Error,
                )?);
            }
        }
        Ok(())
    }

    /// The two endpoint rules and the guard rule of one transition.
    pub(crate) fn collect_transition(
        &self,
        id: DeclarationId,
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), ResolutionError> {
        let mut source = self.settled_targets(id, &[ReferenceKind::TransitionSource]);
        if let Some(implicit) = self
            .storage
            .declaration_facts(id)
            .and_then(|facts| facts.implicit_transition_source)
        {
            source.push(implicit);
        }
        let target = self.settled_targets(id, &[ReferenceKind::TransitionTarget]);
        // SysML 8.3.18.8 `validateTransitionFeatureMembershipGuardExpression`: the guard is the
        // transition's owned guard-role Boolean expression, and it settles through the same
        // expression pipeline every other condition does, so a non-Boolean guard is the same
        // fact a non-Boolean constraint is.
        for guard in self.child_declarations(id).iter().copied().filter(|child| {
            self.storage.declaration_facts(*child).is_some_and(|facts| {
                facts.transition_feature_role == Some(TransitionFeatureRole::Guard)
            })
        }) {
            if self.condition_is_non_boolean(guard) {
                diagnostics.push(self.declaration_diagnostic(
                    guard,
                    DiagnosticCode::TransitionGuardNonBoolean,
                    DiagnosticSeverity::Error,
                )?);
            }
        }
        let (Some(source), Some(target)) = (source.first(), target.first()) else {
            return Ok(());
        };
        // A transition in an action body (SysML `ActionBodyItem` admits `TransitionUsage`) moves
        // between actions, as the normative `Actions` library itself does, so the endpoint rules
        // below are state-machine rules and apply only to a transition a state owns.
        if !self
            .storage
            .declaration(id)
            .and_then(|transition| transition.owner)
            .and_then(|owner| self.kind_of(owner))
            .is_some_and(is_state_kind)
        {
            return Ok(());
        }
        let (Some(source_kind), Some(target_kind)) = (self.kind_of(*source), self.kind_of(*target))
        else {
            return Ok(());
        };
        // A definition is reported as `connector_end_not_feature`.
        if [source_kind, target_kind]
            .iter()
            .any(|kind| !crate::resolve::is_feature_declaration(*kind))
        {
            return Ok(());
        }
        // The entry action is a valid implicit source of TargetTransitionUsage (SysML 7.18.3).
        let entry_source = self.memberships.get(*source).is_some_and(|membership| {
            membership.role
                == Some(crate::MembershipRole::StateSubaction(
                    crate::StateSubactionKind::Entry,
                ))
        });
        if !(is_state_kind(source_kind) || entry_source) || !is_state_kind(target_kind) {
            let mut diagnostic = self.declaration_message_diagnostic(
                id,
                DiagnosticCode::TransitionEndpointInvalidState,
                DiagnosticSeverity::Warning,
                Some(format!(
                    "Transition endpoints '{}' and '{}' do not both resolve to states.",
                    self.display_name(*source),
                    self.display_name(*target)
                )),
            )?;
            diagnostic.related = Box::from([
                self.related_declaration(*source, RELATED_OTHER_END)?,
                self.related_declaration(*target, RELATED_OTHER_END)?,
            ]);
            diagnostics.push(diagnostic);
            return Ok(());
        }
        let source_context = self.enclosing(*source, is_state_kind);
        let target_context = self.enclosing(*target, is_state_kind);
        if let (Some(source_context), Some(target_context)) = (source_context, target_context) {
            // An inherited state is a member of the machine too, as is the `done` every state
            // inherits from `States::StateAction`: a transition to it is how a machine finishes.
            let specialization = self.types.specialization();
            let related = |specific, general| {
                specialization.reaches(
                    specific,
                    general,
                    crate::index::types::ScopeBits::AnySpecialization,
                )
            };
            // SysML 7.18.3 permits transitions across exclusive composite states. Compare
            // their enclosing state contexts as well as their immediate owners; separate
            // state definitions still have no common context. Inherited contexts retain
            // the same specialization compatibility as direct endpoints.
            let contexts = |start| {
                let mut contexts = vec![start];
                let mut current = start;
                while self.kind_of(current) != Some(DeclarationKind::StateDefinition) {
                    let Some(parent) = self.enclosing(current, is_state_kind) else {
                        break;
                    };
                    contexts.push(parent);
                    current = parent;
                }
                contexts
            };
            let source_contexts = contexts(source_context);
            let target_contexts = contexts(target_context);
            let exclusive = |contexts: &[DeclarationId]| {
                contexts.iter().all(|context| {
                    !self
                        .storage
                        .declaration_facts(*context)
                        .is_some_and(|facts| facts.modifiers.parallel)
                })
            };
            let same_machine = source_context == target_context
                || source_contexts.iter().enumerate().any(|(i, source)| {
                    target_contexts.iter().enumerate().any(|(j, target)| {
                        (source == target || related(*source, *target) || related(*target, *source))
                            && exclusive(&source_contexts[..=i])
                            && exclusive(&target_contexts[..=j])
                    })
                });
            if !same_machine {
                let mut diagnostic = self.declaration_diagnostic(
                    id,
                    DiagnosticCode::TransitionEndpointInvalidContext,
                    DiagnosticSeverity::Warning,
                )?;
                diagnostic.related = Box::from([
                    self.related_declaration(source_context, RELATED_OTHER_END)?,
                    self.related_declaration(target_context, RELATED_OTHER_END)?,
                ]);
                diagnostics.push(diagnostic);
            }
        }
        Ok(())
    }

    // ------------------------------------------------------------------------------------------
    // Requirement and case conformance
    // ------------------------------------------------------------------------------------------

    pub(crate) fn collect_requirement_case_structure(
        &self,
        declared: &[DeclarationId],
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), ResolutionError> {
        for id in declared.iter().copied() {
            let kind = self.kind_of(id).ok_or(ResolutionError::InvalidStorage)?;
            if supports_subject_role(kind) {
                self.collect_subject_roles(id, diagnostics)?;
                self.collect_objective_roles(id, diagnostics)?;
            }
            match kind {
                DeclarationKind::Satisfy => self.collect_satisfy(id, diagnostics)?,
                // A `verify` membership owned by anything but a verification case is deliberately
                // not reported here: the parser accepts an `objective { ... }` body only inside a
                // verification case, so the membership cannot be authored anywhere else and the
                // rule would be a code that can never fire.
                DeclarationKind::VerifyRequirement => {
                    self.collect_target_kind(
                        id,
                        &[ReferenceKind::VerifyRequirementTarget],
                        is_requirement_kind,
                        DiagnosticCode::VerifiedRequirementInvalidTarget,
                        DiagnosticSeverity::Error,
                        diagnostics,
                    )?;
                }
                // `frame c;` is a `FramedConcernUsage` whose `OwnedReferenceSubsetting` names the
                // framed concern (SysML 8.3.21.6), so its `referencedConcern` must be a concern.
                DeclarationKind::Frame => {
                    self.collect_target_kind(
                        id,
                        &[ReferenceKind::References],
                        is_concern_kind,
                        DiagnosticCode::FramedConcernInvalidTarget,
                        DiagnosticSeverity::Error,
                        diagnostics,
                    )?;
                    self.collect_framed_concern_hides_definition(id, diagnostics)?;
                }
                // SysML 8.3.25.2 `validateIncludeUseCaseUsageReference`: the reference subsetting of
                // `include p;` and of `include use case i references p;` names a use case.
                DeclarationKind::UseCaseUsage if self.is_included_use_case(id) => {
                    self.collect_target_kind(
                        id,
                        &[ReferenceKind::References],
                        is_use_case_kind,
                        DiagnosticCode::UseCaseIncludeInvalidTarget,
                        DiagnosticSeverity::Error,
                        diagnostics,
                    )?;
                    self.collect_include_subject(id, diagnostics)?;
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// Modeling guidance: `frame concern C;` is a complete declaration (SysML 8.2.2.21
    /// `FramedConcernUsage`), so it frames a new concern that happens to be named `C`, even next to
    /// a `concern def C`. Only a frame that says nothing else about its concern is reported: a
    /// type, a subsetting or a redefinition already ties it to one.
    fn collect_framed_concern_hides_definition(
        &self,
        frame: DeclarationId,
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), ResolutionError> {
        const RELATIONS: &[ReferenceKind] = &[
            ReferenceKind::FeatureTyping,
            ReferenceKind::Subsetting,
            ReferenceKind::Redefinition,
            ReferenceKind::References,
        ];
        if !self.authored_references(frame, RELATIONS).is_empty() {
            return Ok(());
        }
        let Some(name) = self.effective_name_id(frame) else {
            return Ok(());
        };
        let owner = self
            .storage
            .declaration(frame)
            .ok_or(ResolutionError::InvalidStorage)?
            .owner;
        let candidates = self.lexical_candidates_besides(Some(frame), owner, name)?;
        let [definition] = candidates.as_slice() else {
            return Ok(());
        };
        if self.kind_of(*definition) != Some(DeclarationKind::ConcernDefinition) {
            return Ok(());
        }
        let Some(spelling) = self.escaped_name(*definition) else {
            return Ok(());
        };
        // `frame concern brakingConcern : BrakingConcern;`, as the specification names it (7.21.3).
        let mut letters = spelling.chars();
        let usage = match letters.next() {
            Some(first) if first.is_ascii_uppercase() => {
                format!("{}{}", first.to_ascii_lowercase(), letters.as_str())
            }
            _ => "framed".to_owned(),
        };
        let mut diagnostic = self.declaration_message_diagnostic(
            frame,
            DiagnosticCode::FramedConcernHidesDefinition,
            DiagnosticSeverity::Warning,
            Some(format!(
                "This frames a new concern named `{spelling}`, not the `concern def {spelling}`. To \
                 frame the definition, write `frame concern {usage} : {spelling};` (modeling \
                 guidance: SysML allows it)."
            )),
        )?;
        diagnostic.related =
            Box::from([self.related_declaration(*definition, "Concern def declared here.")?]);
        diagnostics.push(diagnostic);
        Ok(())
    }

    /// Reports a reference family whose settled target is of the wrong kind.
    pub(crate) fn collect_target_kind(
        &self,
        id: DeclarationId,
        kinds: &[ReferenceKind],
        accepts: impl Fn(DeclarationKind) -> bool,
        code: DiagnosticCode,
        severity: DiagnosticSeverity,
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), ResolutionError> {
        for (reference_id, reference) in self.authored_references(id, kinds) {
            let Some(target) = self.settled_target(reference_id) else {
                continue;
            };
            let Some(target_kind) = self.kind_of(target) else {
                continue;
            };
            if accepts(target_kind) {
                continue;
            }
            diagnostics.push(self.reference_message_diagnostic(
                reference,
                code.clone(),
                severity,
                format!(
                    "{} It resolved to '{}'.",
                    code.describe(),
                    self.display_name(target)
                ),
                Some((target, RELATED_TARGET)),
            )?);
        }
        Ok(())
    }

    /// SysML 8.3.22.2/8.3.22.3 `validateCase{Definition,Usage}OnlyOneObjective`: at most one
    /// featureMembership is an ObjectiveMembership. `featureMembership` includes the inherited
    /// memberships that no owned objective redefines (`checkRequirementUsageObjectiveRedefinition`
    /// makes each owned objective redefine its generals' objective), so `case def C1 :> C`
    /// violates the rule when `C` declares two objectives, or when `C1` adds one beside an
    /// inherited objective it does not redefine. The Pilot's `checkAtMostOne` counts the
    /// inherited memberships ahead of the owned ones: each owned objective after the first of
    /// that sequence is reported at itself, with the first as related information. A second
    /// inherited objective is reported at the declaration that inherits it, when that declaration
    /// owns no objective: an owned objective redefines its generals' `objectiveRequirement`, which
    /// is not settled when they offer two (`resolve::objective_redefinitions`), so how many of
    /// them it leaves inherited is not settled either.
    pub(crate) fn collect_objective_roles(
        &self,
        id: DeclarationId,
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), ResolutionError> {
        let is_objective = |member: &DeclarationId| {
            self.effective_membership_role(*member) == Some(crate::MembershipRole::Objective)
        };
        let mut owned = self
            .child_declarations(id)
            .iter()
            .copied()
            .filter(is_objective)
            .collect::<Vec<_>>();
        owned.sort_by_key(|child| self.declaration_range(*child));
        let inherited = self
            .inherited_feature_members(id)
            .into_iter()
            .filter(is_objective)
            .collect::<Vec<_>>();
        let mut objectives = inherited.iter().chain(owned.iter()).copied();
        let Some(first) = objectives.next() else {
            return Ok(());
        };
        let message = format!(
            "'{}' declares more than one objective member.",
            self.display_name(id)
        );
        if inherited.len() > 1 && owned.is_empty() {
            let mut diagnostic = self.declaration_message_diagnostic(
                id,
                DiagnosticCode::DuplicateRoleMember,
                DiagnosticSeverity::Error,
                Some(message.clone()),
            )?;
            diagnostic.related =
                Box::from([self.related_declaration(first, RELATED_FIRST_DECLARATION)?]);
            diagnostics.push(diagnostic);
        }
        for objective in owned.iter().filter(|objective| **objective != first) {
            let mut diagnostic = self.declaration_message_diagnostic(
                *objective,
                DiagnosticCode::DuplicateRoleMember,
                DiagnosticSeverity::Error,
                Some(message.clone()),
            )?;
            diagnostic.related =
                Box::from([self.related_declaration(first, RELATED_FIRST_DECLARATION)?]);
            diagnostics.push(diagnostic);
        }
        Ok(())
    }

    /// The subject-cardinality and subject-order rules of one declaration.
    pub(crate) fn collect_subject_roles(
        &self,
        id: DeclarationId,
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), ResolutionError> {
        let mut roles = self
            .child_declarations(id)
            .iter()
            .filter_map(|child| {
                let declaration = self.storage.declaration(*child)?;
                // `Type::input`: the subject, actor and stakeholder parameters, and every other
                // owned feature directed `in` or `inout` (`in ref part other : P;`).
                let directed_input = self.storage.declaration_facts(*child).is_some_and(|facts| {
                    matches!(
                        facts.direction,
                        Some(ParameterDirection::In) | Some(ParameterDirection::InOut)
                    )
                });
                (is_input_role_member(declaration.kind) || directed_input)
                    .then_some((*child, declaration.kind))
            })
            .collect::<Vec<_>>();
        roles.sort_by_key(|(child, _)| self.declaration_range(*child));
        let subjects = roles
            .iter()
            .filter(|(_, kind)| *kind == DeclarationKind::SubjectUsage)
            .map(|(child, _)| *child)
            .collect::<Vec<_>>();
        if subjects.len() > 1 {
            let mut diagnostic = self.declaration_message_diagnostic(
                subjects[1],
                DiagnosticCode::DuplicateRoleMember,
                DiagnosticSeverity::Error,
                Some(format!(
                    "'{}' declares more than one subject member.",
                    self.display_name(id)
                )),
            )?;
            diagnostic.related =
                Box::from([self.related_declaration(subjects[0], RELATED_FIRST_DECLARATION)?]);
            diagnostics.push(diagnostic);
        }
        self.collect_subject_position(id, diagnostics)
    }

    /// SysML 8.3.22.2/8.3.22.3 and 8.3.21.8/8.3.21.9 `validate{Case,Requirement}{Definition,
    /// Usage}SubjectParameterPosition`: `subjectParameter <> null implies input->notEmpty() and
    /// input->first() = subjectParameter`. Both sides range over `Type::featureMembership`, the
    /// owned memberships in order and then the inherited ones, so an owned input ahead of an
    /// inherited subject (`use case u : D { actor :>> a; }`) violates the rule as much as an
    /// owned one ahead of an owned subject. An owned subject is reported at itself; an inherited
    /// one at the declaration whose inputs put another parameter first.
    ///
    /// An owned input that takes the inherited subject's position redefines that subject
    /// (KerML 8.3.3.3.4 `checkFeatureParameterRedefinition`), so the declaration is left with no
    /// subject and a non-subject first input (`include use case i : U { actor :>> a; }`, whose
    /// actor sits at position 0). The Pilot reports that too: its check is `input->first()` is a
    /// subject parameter, without the `subjectParameter <> null` guard, because a requirement or
    /// case always has a subject, declared or inherited from the library's `subj`.
    fn collect_subject_position(
        &self,
        id: DeclarationId,
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), ResolutionError> {
        let features = self.feature_members(id);
        let subject = features
            .iter()
            .copied()
            .find(|member| self.kind_of(*member) == Some(DeclarationKind::SubjectUsage));
        let Some(first_input) = features.iter().copied().find(|member| {
            // `Type::input`: the subject, actor and stakeholder parameters, and every other
            // feature directed `in` or `inout` (`in ref part other : P;`).
            self.kind_of(*member).is_some_and(is_input_role_member)
                || self
                    .storage
                    .declaration_facts(*member)
                    .is_some_and(|facts| {
                        matches!(
                            facts.direction,
                            Some(ParameterDirection::In) | Some(ParameterDirection::InOut)
                        )
                    })
        }) else {
            return Ok(());
        };
        if Some(first_input) == subject {
            return Ok(());
        }
        let is_owned = |member: DeclarationId| {
            self.storage
                .declaration(member)
                .is_some_and(|declaration| declaration.owner == Some(id))
        };
        // SysML 7.25.3 writes its own example this way (`include 'enter vehicle' { actor :>>
        // driver = ...; }`), against the constraint, so an include that only leaves the subject
        // out is a warning: other tools, the Pilot among them, refuse the file.
        if let Some((included, _)) = self
            .included_reference(id)
            .filter(|_| is_owned(first_input) && !subject.is_some_and(is_owned))
        {
            let included = self.settled_target(included);
            let inherited = included.and_then(|included| self.subject_parameter(included));
            let mut diagnostic = self.declaration_message_diagnostic(
                first_input,
                DiagnosticCode::SubjectMemberNotFirst,
                DiagnosticSeverity::Warning,
                Some(format!(
                    "The first parameter of an include must be the subject, but {} comes first \
                     here. Write `subject{};` before it.",
                    match self.effective_name(first_input) {
                        Some(name) => format!("'{name}'"),
                        // `actor :>> x;`, where `x` is reported on its own for not resolving.
                        None => "another parameter".to_owned(),
                    },
                    match inherited {
                        Some(subject) if self.is_workspace_declaration(subject) => self
                            .escaped_name(subject)
                            .map(|name| format!(" {name}"))
                            .unwrap_or_default(),
                        _ => String::new(),
                    },
                )),
            )?;
            if let Some(subject) = inherited {
                diagnostic.related =
                    Box::from([self.related_declaration(subject, RELATED_INHERITED)?]);
            }
            diagnostics.push(diagnostic);
            return Ok(());
        }
        // With no subject left, the rule applies only when a feature redefined the inherited
        // subject away (the first input, an `out` parameter at its position, or a parameter that
        // did so in a general); a declaration that never had a subject (no library loaded) has
        // nothing to place first.
        let redefined_subject = if subject.is_none() {
            let Some(redefinition) = features.iter().copied().find_map(|feature| {
                let mut redefined = std::collections::BTreeSet::new();
                self.collect_redefined_members(feature, &mut redefined);
                redefined
                    .into_iter()
                    .find(|target| self.kind_of(*target) == Some(DeclarationKind::SubjectUsage))
                    .map(|target| (feature, target))
            }) else {
                return Ok(());
            };
            Some(redefinition)
        } else {
            None
        };
        let owned_subject = subject.filter(|subject| is_owned(*subject));
        let mut diagnostic = self.declaration_message_diagnostic(
            owned_subject.unwrap_or(id),
            DiagnosticCode::SubjectMemberNotFirst,
            DiagnosticSeverity::Error,
            Some(match redefined_subject {
                None => format!(
                    "Subject member of '{}' must precede its other input role members.",
                    self.name_or_included_name(id)
                        .unwrap_or_else(|| self.display_name(id))
                ),
                Some((redefining, redefined)) => format!(
                    "The first input parameter of '{}' must be its subject, but '{}' takes the \
                     position of the inherited subject '{}' and redefines it.",
                    self.display_name(id),
                    self.effective_name(redefining)
                        .unwrap_or_else(|| self.display_name(redefining)),
                    self.display_name(redefined)
                ),
            }),
        )?;
        diagnostic.related =
            Box::from([self.related_declaration(first_input, RELATED_FIRST_DECLARATION)?]);
        diagnostics.push(diagnostic);
        Ok(())
    }

    /// The endpoint-kind rule of one satisfy relationship.
    ///
    /// A view satisfies a viewpoint and everything else satisfies a requirement; those are two
    /// different rules with two different codes, decided by what owns the relationship rather than
    /// by what it named.
    pub(crate) fn collect_satisfy(
        &self,
        id: DeclarationId,
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), ResolutionError> {
        let owner_is_view = self
            .storage
            .declaration(id)
            .and_then(|declaration| declaration.owner)
            .and_then(|owner| self.kind_of(owner))
            .is_some_and(is_view_kind);
        let satisfied_is_view = self
            .settled_targets(id, &[ReferenceKind::SatisfySource])
            .first()
            .and_then(|target| self.kind_of(*target))
            .is_some_and(is_view_kind);
        // Two authored forms of viewpoint conformance. `satisfy <viewpoint>;` inside a view body
        // names the viewpoint as the satisfied thing; `satisfy <view> by <viewpoint>;` names the
        // view as the satisfied thing and the viewpoint in the `by` clause. The conforming target
        // is whichever operand is not the view.
        match (owner_is_view, satisfied_is_view) {
            (_, true) => self.collect_target_kind(
                id,
                &[ReferenceKind::SatisfyTarget],
                is_viewpoint_kind,
                DiagnosticCode::ViewpointConformanceInvalidTargetKind,
                DiagnosticSeverity::Warning,
                diagnostics,
            ),
            (true, false) => self.collect_target_kind(
                id,
                &[ReferenceKind::SatisfySource],
                is_viewpoint_kind,
                DiagnosticCode::ViewpointConformanceInvalidTargetKind,
                DiagnosticSeverity::Warning,
                diagnostics,
            ),
            // SysML 8.3.21.10 `validateSatisfyRequirementUsageReference`: the satisfied feature
            // is a RequirementUsage. A requirement definition is not one, so `satisfy ReqDef by
            // x;` is reported; a viewpoint or concern usage is a RequirementUsage.
            (false, false) => {
                self.collect_target_kind(
                    id,
                    &[ReferenceKind::SatisfySource],
                    |kind| {
                        crate::model::element_kind::element_kind(kind)
                            .conforms_to(sysml_contract::ElementKind::RequirementUsage)
                    },
                    DiagnosticCode::SatisfyInvalidEndpointKind,
                    DiagnosticSeverity::Error,
                    diagnostics,
                )?;
                // The `by` operand is a FeatureReferenceExpression (SysML BNF
                // `SatisfyRequirementUsage`, `ownedMemberFeature = FeatureReferenceExpression`),
                // so KerML 8.3.4.8.5 `validateFeatureReferenceExpressionReferentIsFeature` holds:
                // `satisfy r by Vehicle;` naming a definition is reported.
                self.collect_target_kind(
                    id,
                    &[ReferenceKind::SatisfyTarget],
                    |kind| {
                        crate::model::element_kind::element_kind(kind)
                            .conforms_to(sysml_contract::ElementKind::Feature)
                    },
                    DiagnosticCode::FeatureReferenceReferentNotFeature,
                    DiagnosticSeverity::Error,
                    diagnostics,
                )?;
                let sources = self.settled_targets(id, &[ReferenceKind::SatisfySource]);
                let requirement = match sources.as_slice() {
                    [requirement] => *requirement,
                    [] if self
                        .authored_references(id, &[ReferenceKind::SatisfySource])
                        .is_empty() =>
                    {
                        id
                    }
                    _ => return Ok(()),
                };
                let Some(subject) = self.subject_parameter(requirement) else {
                    return Ok(());
                };
                let own_subject = self.satisfy_by_own_subject(id);
                for (reference_id, reference) in
                    self.authored_references(id, &[ReferenceKind::SatisfyTarget])
                {
                    let Some(target) = self.settled_target(reference_id) else {
                        continue;
                    };
                    if own_subject.is_some_and(|(by, _)| by == reference_id) {
                        diagnostics.push(self.own_subject_diagnostic(id, reference, subject)?);
                        continue;
                    }
                    // The by operand is a subject FeatureValue evaluated in the satisfy
                    // occurrence, so `that` denotes the occurrence featuring that check.
                    if let Some(severity) = self.reference_value_type_conflict(
                        target,
                        subject,
                        crate::index::expression_typing::ReferenceContext::Effective(id),
                        Some(reference_id),
                    ) {
                        let mut diagnostic = self.reference_diagnostic(
                            reference,
                            DiagnosticCode::SatisfySubjectTypeIncompatible,
                            severity,
                            Some(subject),
                        )?;
                        diagnostic.related =
                            Box::from([self.related_declaration(
                                subject,
                                "Required subject declared here.",
                            )?]);
                        diagnostics.push(diagnostic);
                    }
                }
                Ok(())
            }
        }
    }

    /// SysML 8.3.21.10 `checkSatisfyRequirementUsageBindingConnector`: the subject parameter of a
    /// satisfy is bound to some *other* feature. The message gives the spelling that reaches the
    /// element of that name around the satisfy, when there is one and it is unambiguous.
    fn own_subject_diagnostic(
        &self,
        satisfy: DeclarationId,
        reference: &AuthoredReference,
        subject: DeclarationId,
    ) -> Result<Diagnostic, ResolutionError> {
        let mut spelling = None;
        if let Some(name) = self.effective_name_id(subject) {
            let owner = self
                .storage
                .declaration(satisfy)
                .and_then(|value| value.owner);
            if let [outer] = self.lexical_candidates(owner, name)?.as_slice() {
                let is_feature = self.kind_of(*outer).is_some_and(|kind| {
                    crate::model::element_kind::element_kind(kind)
                        .conforms_to(sysml_contract::ElementKind::Feature)
                });
                if is_feature && *outer != subject {
                    spelling = self.spelling_from(Some(satisfy), *outer)?;
                }
            }
        }
        let name = self.known_name(subject);
        let fix = match spelling {
            Some(spelling) => {
                format!("Write `by {spelling}` to name the '{name}' declared outside.")
            }
            None => "Write the qualified name of the element that satisfies it, or a chain to it."
                .to_owned(),
        };
        self.reference_message_diagnostic(
            reference,
            DiagnosticCode::SatisfyByOwnSubject,
            DiagnosticSeverity::Error,
            format!(
                "'{name}' here is the subject of the requirement itself, so this satisfy names no \
                 element that satisfies it. {fix}"
            ),
            Some((subject, "Subject declared here.")),
        )
    }

    // ------------------------------------------------------------------------------------------
    // View conformance
    // ------------------------------------------------------------------------------------------

    pub(crate) fn collect_view_structure(
        &self,
        document: DocumentIdx,
        declared: &[DeclarationId],
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), ResolutionError> {
        for id in declared.iter().copied() {
            match self.kind_of(id) {
                Some(DeclarationKind::ViewUsage) => {
                    // Empty exposure is legal, including views under construction and views
                    // whose exposure is inherited. Validate authored targets independently.
                    for (reference_id, reference) in
                        self.authored_references(id, &[ReferenceKind::FeatureTyping])
                    {
                        let Some(target) = self.settled_target(reference_id) else {
                            continue;
                        };
                        if !self.is_non_standard_library_view(target)? {
                            continue;
                        }
                        diagnostics.push(self.reference_message_diagnostic(
                            reference,
                            DiagnosticCode::ViewTypeNonStandard,
                            DiagnosticSeverity::Warning,
                            format!(
                                "View type '{}' neither is nor specializes one of the SysML v2 \
                                 standard view definitions (§9.2.20 Table 34).",
                                self.display_name(target)
                            ),
                            Some((target, RELATED_TARGET)),
                        )?);
                    }
                }
                Some(DeclarationKind::RenderingUsage) => {
                    self.collect_target_kind(
                        id,
                        &[ReferenceKind::FeatureTyping],
                        |kind| {
                            matches!(
                                kind,
                                DeclarationKind::RenderingDefinition
                                    | DeclarationKind::RenderingUsage
                            )
                        },
                        DiagnosticCode::ViewRenderingInvalidTarget,
                        DiagnosticSeverity::Warning,
                        diagnostics,
                    )?;
                    if self.effective_membership_role(id)
                        == Some(crate::MembershipRole::ViewRendering)
                    {
                        let owner = self
                            .storage
                            .declaration(id)
                            .and_then(|declaration| declaration.owner);
                        if !owner
                            .and_then(|owner| self.kind_of(owner))
                            .is_some_and(|kind| {
                                matches!(
                                    kind,
                                    DeclarationKind::ViewDefinition | DeclarationKind::ViewUsage
                                )
                            })
                        {
                            diagnostics.push(self.declaration_diagnostic(
                                id,
                                DiagnosticCode::ViewRenderingInvalidOwner,
                                DiagnosticSeverity::Error,
                            )?);
                        }
                        if let Some(reference_id) = self
                            .storage
                            .declaration_facts(id)
                            .and_then(|facts| facts.view_rendering_reference)
                        {
                            if let Some(target) = self.settled_target(reference_id) {
                                if self.kind_of(target) != Some(DeclarationKind::RenderingUsage) {
                                    let reference = &self.storage.references[reference_id.index()];
                                    diagnostics.push(self.reference_diagnostic(
                                        reference,
                                        DiagnosticCode::ViewRenderingInvalidTarget,
                                        DiagnosticSeverity::Error,
                                        Some(target),
                                    )?);
                                }
                            }
                        }
                    }
                }
                _ => {}
            }
            if matches!(
                self.kind_of(id),
                Some(DeclarationKind::ViewDefinition | DeclarationKind::ViewUsage)
            ) {
                let mut renderings = self.owned_feature_members(id).into_iter().filter(|member| {
                    self.effective_membership_role(*member)
                        == Some(crate::MembershipRole::ViewRendering)
                });
                renderings.next();
                for extra in renderings {
                    diagnostics.push(self.declaration_diagnostic(
                        extra,
                        DiagnosticCode::ViewMultipleRenderings,
                        DiagnosticSeverity::Error,
                    )?);
                }
            }
        }

        for record in self.storage.documentation.iter() {
            if record.form != AnnotationForm::TextualRepresentation || record.language.is_some() {
                continue;
            }
            let declaration = self
                .storage
                .declaration(record.element)
                .ok_or(ResolutionError::InvalidStorage)?;
            if declaration.document != document {
                continue;
            }
            diagnostics.push(Diagnostic {
                payload: None,
                message: DiagnosticCode::ViewpointRepLanguageUnresolved
                    .describe()
                    .into(),
                code: DiagnosticCode::ViewpointRepLanguageUnresolved,
                severity: DiagnosticSeverity::Warning,
                origin: DiagnosticOrigin::Semantic,
                subject: self.symbol_id(record.element),
                location: DiagnosticLocation {
                    document: writer::document_identity(self, document).into(),
                    range: document_range(&self.storage, document, &record.span)?,
                },
                related: Box::default(),
            });
        }
        Ok(())
    }

    /// Whether a view usage's settled type is a library view definition outside the standard set.
    ///
    /// A workspace's own `view def` is its author's to define, so only a definition admitted from a
    /// library is judged against the specification's table.
    pub(crate) fn is_non_standard_library_view(
        &self,
        target: DeclarationId,
    ) -> Result<bool, ResolutionError> {
        let declaration = self
            .storage
            .declaration(target)
            .ok_or(ResolutionError::InvalidStorage)?;
        if declaration.kind != DeclarationKind::ViewDefinition {
            return Ok(false);
        }
        let role = self
            .storage
            .document(declaration.document)
            .ok_or(ResolutionError::InvalidStorage)?
            .role;
        if role == source_identity::SourceRole::Workspace {
            return Ok(false);
        }
        // A view definition that is, or specializes, a standard view definition is drawn with
        // that standard view's notation, like `view def ContextView :> GeneralView` in a domain
        // library. Only one that reaches none of them is outside the standard catalog.
        let subclassification =
            crate::model::query::internal_scope(SpecializationScope::Subclassification);
        let reaches_standard = std::iter::once(target)
            .chain(
                self.types
                    .specialization()
                    .scoped_ancestors(target)
                    .filter(|(_, scopes)| scopes.contains(&subclassification))
                    .map(|(ancestor, _)| ancestor),
            )
            .try_fold(false, |found, definition| {
                Ok::<_, ResolutionError>(found || self.is_standard_view_definition(definition)?)
            })?;
        Ok(!reaches_standard)
    }

    /// Whether `definition` is one of the standard view definitions: a view definition of the
    /// standard library with a name from `STANDARD_VIEW_DEFINITIONS`. A library outside the
    /// standard library that declares a view definition with the same name does not make it one.
    fn is_standard_view_definition(
        &self,
        definition: DeclarationId,
    ) -> Result<bool, ResolutionError> {
        let declaration = self
            .storage
            .declaration(definition)
            .ok_or(ResolutionError::InvalidStorage)?;
        if declaration.kind != DeclarationKind::ViewDefinition {
            return Ok(false);
        }
        let role = self
            .storage
            .document(declaration.document)
            .ok_or(ResolutionError::InvalidStorage)?
            .role;
        Ok(role == source_identity::SourceRole::StandardLibrary
            && STANDARD_VIEW_DEFINITIONS.contains(&self.display_name(definition)))
    }

    // ------------------------------------------------------------------------------------------
    // Declaration-local rules
    // ------------------------------------------------------------------------------------------

    pub(crate) fn collect_declaration_rules(
        &self,
        document: DocumentIdx,
        declared: &[DeclarationId],
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), ResolutionError> {
        for id in declared.iter().copied() {
            let kind = self.kind_of(id).ok_or(ResolutionError::InvalidStorage)?;

            // KerML 8.3.4.11.2 `validateMultiplicityRangeBoundResultTypes`: a model-level
            // evaluable bound must evaluate to a natural number, so a negative or non-integer
            // literal bound is `multiplicity_bound_invalid`. Otherwise, a multiplicity whose literal bounds cross
            // admits nothing at all. Both apply to the feature's own multiplicity and a connector
            // end's cross multiplicity. A non-literal bound is judged below, at its own
            // `bound` Expression, by its derived result type.
            let facts = self
                .storage
                .declaration_facts(id)
                .ok_or(ResolutionError::InvalidStorage)?;
            for multiplicity in [&facts.multiplicity, &facts.cross_multiplicity]
                .into_iter()
                .flatten()
            {
                // Pilot `checkMultiplicityRange`: a model-level evaluable bound is valid only when
                // `valueOf` yields a natural, so a negative or non-integer literal is rejected.
                // SysML 7.6.1: "The lower bound must be finite". `[*]` alone is `0..*`; only an
                // authored `*` before `..` is an infinite lower bound.
                if multiplicity.bound_spans.lower.is_some()
                    && multiplicity.lower == MultiplicityBound::Unbounded
                {
                    let span = multiplicity
                        .bound_spans
                        .lower
                        .as_ref()
                        .map_or(&multiplicity.span, |lower| &lower.span);
                    let code = DiagnosticCode::MultiplicityLowerBoundInfinite;
                    diagnostics.push(Diagnostic {
                        payload: None,
                        message: code.describe().into(),
                        code,
                        severity: DiagnosticSeverity::Error,
                        origin: DiagnosticOrigin::Semantic,
                        subject: self.symbol_id(id),
                        location: DiagnosticLocation {
                            document: writer::document_identity(self, document).into(),
                            range: document_range(&self.storage, document, span)?,
                        },
                        related: Box::default(),
                    });
                    continue;
                }
                let not_natural = |bound: MultiplicityBound| {
                    matches!(bound, MultiplicityBound::Literal(value) if value < 0)
                        || bound == MultiplicityBound::NonIntegerLiteral
                };
                let (code, severity) =
                    if not_natural(multiplicity.lower) || not_natural(multiplicity.upper) {
                        (
                            DiagnosticCode::MultiplicityBoundInvalid,
                            DiagnosticSeverity::Error,
                        )
                    } else if let (
                        MultiplicityBound::Literal(lower),
                        MultiplicityBound::Literal(upper),
                    ) = (multiplicity.lower, multiplicity.upper)
                    {
                        if upper < lower {
                            (
                                DiagnosticCode::InvalidMultiplicity,
                                DiagnosticSeverity::Warning,
                            )
                        } else {
                            continue;
                        }
                    } else {
                        continue;
                    };
                diagnostics.push(Diagnostic {
                    payload: None,
                    message: code.describe().into(),
                    code,
                    severity,
                    origin: DiagnosticOrigin::Semantic,
                    subject: self.symbol_id(id),
                    location: DiagnosticLocation {
                        document: writer::document_identity(self, document).into(),
                        range: document_range(&self.storage, document, &multiplicity.span)?,
                    },
                    related: Box::default(),
                });
            }

            // KerML 8.3.4.11.2 `validateMultiplicityRangeBoundResultTypes`, non-literal half
            // (Pilot `checkMultiplicityRange`: `!b.isInteger`): a bound whose derived result type
            // does not specialize `ScalarValues::Integer` is `multiplicity_bound_invalid`,
            // reported at the multiplicity of the declaration owning the range. Literal bounds
            // were judged above; an undecided result stays unanswered.
            if self
                .storage
                .declaration_facts(id)
                .is_some_and(|facts| facts.multiplicity_bound_form.is_some())
                && self.multiplicity_bound_result(id)?
                    == crate::check::expression::MultiplicityBoundResult::NonInteger
            {
                let owner = self
                    .storage
                    .declaration(id)
                    .and_then(|bound| bound.owner)
                    .and_then(|range| self.storage.declaration(range))
                    .and_then(|range| range.owner)
                    .ok_or(ResolutionError::InvalidStorage)?;
                let span = self
                    .storage
                    .declaration_facts(owner)
                    .and_then(|facts| facts.multiplicity.as_ref())
                    .ok_or(ResolutionError::InvalidStorage)?
                    .span;
                let code = DiagnosticCode::MultiplicityBoundInvalid;
                diagnostics.push(Diagnostic {
                    payload: None,
                    message: code.describe().into(),
                    code,
                    severity: DiagnosticSeverity::Error,
                    origin: DiagnosticOrigin::Semantic,
                    subject: self.symbol_id(owner),
                    location: DiagnosticLocation {
                        document: writer::document_identity(self, document).into(),
                        range: document_range(&self.storage, document, &span)?,
                    },
                    related: Box::default(),
                });
            }

            // A `redefines` clause naming its own feature is deliberately not its own code: the
            // lexical lookup excludes the redefining feature, so `attribute value :>> value;`
            // settles as an unresolved reference, which is already published and points at the
            // same range.

            // A part usage with no typing, and nothing to inherit one from, has no definition
            // behind it. Reported as information: it is legal SysML.
            if kind == DeclarationKind::PartUsage
                && self
                    .authored_references(
                        id,
                        &[
                            ReferenceKind::FeatureTyping,
                            ReferenceKind::Subsetting,
                            ReferenceKind::Redefinition,
                            ReferenceKind::References,
                        ],
                    )
                    .is_empty()
                && self.types.effective_types(id).is_empty()
            {
                diagnostics.push(self.declaration_message_diagnostic(
                    id,
                    DiagnosticCode::UntypedPartUsage,
                    DiagnosticSeverity::Information,
                    Some(format!(
                        "Part '{}' declares no type.",
                        self.display_name(id)
                    )),
                )?);
            }

            if kind == DeclarationKind::Allocate {
                // A named end (`function ::> logic.sensing`, SysML 8.2.2.13.1 `ConnectorEnd`) is a
                // feature of its own that carries the reference; a bare end leaves it on the
                // allocation.
                let relates =
                    |kind| {
                        std::iter::once(id)
                            .chain(self.storage.owned_end_features(id).iter().filter_map(
                                |record| match record.end {
                                    OwnedEndFeature::Declared(end) => Some(end),
                                    _ => None,
                                },
                            ))
                            .any(|owner| !self.authored_references(owner, &[kind]).is_empty())
                    };
                if relates(ReferenceKind::AllocateSource) != relates(ReferenceKind::AllocateTarget)
                {
                    diagnostics.push(self.declaration_diagnostic(
                        id,
                        DiagnosticCode::InvalidAllocationEndpoints,
                        DiagnosticSeverity::Warning,
                    )?);
                }
            }
        }

        // The typing of an allocation *usage* is deliberately not judged: this publication has no
        // allocation-usage declaration kind, so there is no declaration whose typing to read.
        Ok(())
    }

    // ------------------------------------------------------------------------------------------
    // Inherited values
    // ------------------------------------------------------------------------------------------

    /// Reports a feature that overrides an inherited member without saying so.
    ///
    /// The resolver already derived which inherited member each such feature redefines, so this
    /// rule reads that relationship rather than re-walking the type hierarchy per diagnostic. Only
    /// a feature that authored a value is reported: redeclaring an inherited name to add structure
    /// is ordinary, while binding a value to it silently overrides the inherited one.
    pub(crate) fn collect_inherited_value_rules(
        &self,
        document: DocumentIdx,
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), ResolutionError> {
        for relationship in self.resolution.implied_relationships.iter() {
            if relationship.kind == ReferenceKind::Redefinition {
                self.collect_inherited_value_pair(
                    relationship.source,
                    relationship.target,
                    document,
                    diagnostics,
                )?;
            }
        }
        Ok(())
    }

    /// Applies the same authoring policy to an implied redefinition and a collision with a
    /// canonical inherited membership. Neither path fabricates an authored relationship.
    fn collect_inherited_value_pair(
        &self,
        source: DeclarationId,
        target: DeclarationId,
        document: DocumentIdx,
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), ResolutionError> {
        let declaration = self
            .storage
            .declaration(source)
            .ok_or(ResolutionError::InvalidStorage)?;
        if declaration.document != document {
            return Ok(());
        }
        if !self.silent_name_override(source, target)? {
            return Ok(());
        }
        let value = self.implicit_value_override(source, target)?;
        let message = if value.is_some() {
            format!(
                "'{}' overrides inherited member '{}' but is missing the explicit ':>>' \
                 operator.",
                self.display_name(source),
                self.display_name(target)
            )
        } else {
            format!(
                "'{}' has the name of inherited member '{}' but does not redefine it; inherited \
                 and owned member names must be distinct, so write ':>>' (redefines).",
                self.display_name(source),
                self.display_name(target)
            )
        };
        let mut diagnostic = self.declaration_message_diagnostic(
            source,
            DiagnosticCode::ImplicitRedefinitionWithoutOperator,
            DiagnosticSeverity::Error,
            Some(message),
        )?;
        diagnostic.related = Box::from([self.related_declaration(target, RELATED_INHERITED)?]);
        diagnostics.push(diagnostic);
        let Some(value) = value else {
            return Ok(());
        };
        self.collect_inherited_enumeration_value(source, target, value, document, diagnostics)
    }

    /// The value `source` authors that silently overrides `target`, the inherited member its name
    /// implicitly redefines; `None` when the pair is not such an override.
    ///
    /// The one statement of the rule: the diagnostic reports it, and the repair that makes the
    /// redefinition explicit is offered exactly where it holds.
    pub(crate) fn implicit_value_override(
        &self,
        source: DeclarationId,
        target: DeclarationId,
    ) -> Result<Option<&crate::lower::facts::FeatureValueRecord>, ResolutionError> {
        if !self.silent_name_override(source, target)? {
            return Ok(None);
        }
        // Only a value that overrides. `default = e` states a value the specialization may
        // replace, which is exactly what redeclaring an inherited parameter to give it a
        // default means, so it is not a silent override.
        Ok(self
            .storage
            .feature_values
            .iter()
            .find(|value| value.declaration == source && !value.is_default))
    }

    /// Whether `source` reuses the name of `target`, a feature it inherits, without redefining
    /// it: KerML 1.0 7.3.2.1 (decision K2-002) requires inherited member names to be distinct
    /// from owned member names, so the owned feature must say `redefines`/`:>>`.
    pub(crate) fn silent_name_override(
        &self,
        source: DeclarationId,
        target: DeclarationId,
    ) -> Result<bool, ResolutionError> {
        let declaration = self
            .storage
            .declaration(source)
            .ok_or(ResolutionError::InvalidStorage)?;
        // KerML 8.4.4.5 specifies implicit redefinition for the parameters of a specializing
        // behavior, so a specializing function restating `in v : T` or `return u : T = ...` is
        // the authored way to give a body, not a silent override. Subject, actor and stakeholder
        // members are parameters too: SubjectMembership, ActorMembership and
        // StakeholderMembership all specialize ParameterMembership (SysML 8.3.21.2, 8.3.21.11,
        // 8.3.21.12), so `actor driver = ...;` inside a specializing case binds the inherited
        // actor parameter the way `in v = ...;` binds an inherited input.
        // Ends are redefined by position (SysML 7.13.2, KerML 8.4.4.6) whatever their names.
        let is_parameter = |id: DeclarationId| {
            self.storage
                .declaration_facts(id)
                .is_some_and(|facts| facts.direction.is_some())
                || matches!(
                    self.effective_membership_role(id),
                    Some(crate::MembershipRole::Parameter | crate::MembershipRole::ReturnParameter)
                )
        };
        if is_parameter(source)
            || is_parameter(target)
            || self.is_end_feature(source)
            || self.is_end_feature(target)
            || matches!(
                declaration.kind,
                DeclarationKind::ParameterUsage
                    | DeclarationKind::SubjectUsage
                    | DeclarationKind::CaseActor
                    | DeclarationKind::RequirementActor
                    | DeclarationKind::StakeholderUsage
                    | DeclarationKind::ObjectiveRequirement
            )
        {
            return Ok(false);
        }
        // A member with no authored name (a transition's accepter, guard or effect) is named by
        // the library feature it redefines; the name is the redefinition, not a collision.
        if declaration.name.resolved().is_none() {
            return Ok(false);
        }
        if !self
            .authored_references(source, &[ReferenceKind::Redefinition])
            .is_empty()
        {
            return Ok(false);
        }
        // Only a redefinition the *name* implies. The resolver also derives positional
        // redefinitions -- a specializing function's `return u : T = ...` redefines the return
        // parameter it inherits whatever either is called -- and those are the authored way to
        // state a body, not a silently overridden member.
        let named_collision = self
            .resolution
            .effective_names
            .get(source.index())
            .zip(self.resolution.effective_names.get(target.index()))
            .is_some_and(|(source, target)| {
                matches!(
                    source.name,
                    crate::resolve::results::EffectiveNameOutcome::Resolved(_)
                ) && source.name == target.name
            });
        Ok(named_collision)
    }

    fn collect_inherited_enumeration_value(
        &self,
        source: DeclarationId,
        target: DeclarationId,
        value: &crate::lower::facts::FeatureValueRecord,
        document: DocumentIdx,
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), ResolutionError> {
        let declaration = self
            .storage
            .declaration(source)
            .ok_or(ResolutionError::InvalidStorage)?;
        // A string bound to a member the inherited declaration types by an enumeration names
        // no enumeration literal. Read from the settled value and the settled type, not from
        // the authored text.
        // A name collision alone creates no redefinition and inherits no typing. Keep this
        // enumeration rule restricted to the canonical redefinition relationships it diagnoses.
        if !matches!(
            declaration.kind,
            DeclarationKind::AttributeUsage | DeclarationKind::DefaultReferenceUsage
        ) || !self.types.specialization().reaches(
            source,
            target,
            crate::index::types::ScopeBits::Redefinition,
        ) {
            return Ok(());
        }
        if !matches!(
            self.evaluation_for(source).value(),
            Some(EvaluatedScalar::String(_))
        ) {
            return Ok(());
        }
        let enumerated = self
            .types
            .effective_types(target)
            .iter()
            .any(|(type_id, _)| {
                self.kind_of(*type_id) == Some(DeclarationKind::EnumerationDefinition)
            });
        if !enumerated {
            return Ok(());
        }
        let mut diagnostic = self.declaration_message_diagnostic(
            source,
            DiagnosticCode::InheritedAttributeValueTypeMismatch,
            DiagnosticSeverity::Error,
            Some(format!(
                "'{}' is typed by an enumeration through '{}' but was assigned a string \
                 literal; use an enumeration value.",
                self.display_name(source),
                self.display_name(target)
            )),
        )?;
        diagnostic.location = DiagnosticLocation {
            document: writer::document_identity(self, document).into(),
            range: document_range(&self.storage, document, &value.span)?,
        };
        diagnostic.related = Box::from([self.related_declaration(target, RELATED_INHERITED)?]);
        diagnostics.push(diagnostic);
        Ok(())
    }

    // ------------------------------------------------------------------------------------------
    // Analysis status
    // ------------------------------------------------------------------------------------------

    fn required_constraint_label(&self, id: DeclarationId) -> Option<String> {
        if self.kind_of(id) != Some(DeclarationKind::RequireConstraintUsage) {
            return None;
        }
        let name = |id| {
            let declaration = self.storage.declaration(id)?;
            let name = declaration
                .name
                .resolved()
                .or_else(|| self.storage.declaration_facts(id)?.short_name.resolved())?;
            self.storage.symbol(name)
        };
        let mut label = "Required constraint".to_owned();
        if let Some(constraint) = name(id) {
            label = format!("{label} '{constraint}'");
        }
        if let Some(requirement) = self.enclosing(id, is_requirement_kind).and_then(name) {
            label = format!("{label} in requirement '{requirement}'");
        }
        Some(label)
    }

    /// `Constraint 'massLimit'`, or the definition of one without a name: `Constraint 'AtMost'`.
    fn asserted_constraint_label(&self, id: DeclarationId) -> String {
        let named = self
            .storage
            .declaration(id)
            .is_some_and(|declaration| declaration.name.resolved().is_some());
        let definition = self
            .authored_references(id, &[ReferenceKind::FeatureTyping])
            .first()
            .and_then(|(reference, _)| self.settled_target(*reference));
        let shown = definition.filter(|_| !named).unwrap_or(id);
        format!("Constraint '{}'", self.display_name(shown))
    }

    /// Reports the settled verdict of an authored analysis, and the analyses that could not settle.
    ///
    /// Authored failures are reported at their declaration. A concrete false verdict after
    /// contextual binding is reported at that context with the authored constraint related.
    /// Unsettled inherited templates remain quiet. A requirement's constraint that a satisfy usage
    /// settled is reported there, for the element it was checked against, and not at the template.
    ///
    /// The unresolved rule fires only on a genuine evaluation failure. An expression that is
    /// correctly not constant, one whose shape this evaluator does not fold, one that depends on
    /// itself, and one that was never run are each their own published state and none of them is a
    /// fault in the model.
    pub(crate) fn collect_analysis_status(
        &self,
        declared: &[DeclarationId],
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), ResolutionError> {
        let settled_by_satisfy = self
            .satisfaction
            .values()
            .flat_map(|satisfaction| satisfaction.constraints.iter())
            .filter(|check| check.outcome != crate::ConstraintOutcome::Undetermined)
            .filter_map(|check| check.constraint)
            .collect::<std::collections::BTreeSet<_>>();
        // `assert not constraint` claims that its expression is false (SysML 7.20.3).
        let denied = |id: DeclarationId| {
            self.storage
                .declaration_facts(id)
                .is_some_and(|facts| facts.negated == Some(true))
        };
        let contradicts = |id: DeclarationId, state: &EvaluationState| {
            state.value() == Some(&EvaluatedScalar::Boolean(denied(id)))
        };
        let outcome = |id: DeclarationId| {
            if denied(id) {
                "true, which this `assert not` denies"
            } else {
                "false"
            }
        };
        for id in declared.iter().copied() {
            if !self.authors_an_analysis(id)
                || self
                    .symbol_id(id)
                    .is_some_and(|symbol| settled_by_satisfy.contains(&symbol))
            {
                continue;
            }
            match self.evaluation_for(id) {
                state if contradicts(id, &state) => {
                    let label = self.required_constraint_label(id).unwrap_or_else(|| {
                        format!("Analysis constraint on '{}'", self.display_name(id))
                    });
                    diagnostics.push(self.declaration_message_diagnostic(
                        id,
                        DiagnosticCode::AnalysisConstraintFailed,
                        DiagnosticSeverity::Warning,
                        Some(format!("{label} evaluated to {}.", outcome(id))),
                    )?);
                }
                EvaluationState::Failed(failure) => {
                    diagnostics.push(self.declaration_message_diagnostic(
                        id,
                        DiagnosticCode::AnalysisEvaluationUnresolved,
                        DiagnosticSeverity::Warning,
                        Some(format!(
                            "Analysis expression on '{}' could not be evaluated: {}.",
                            self.display_name(id),
                            failure.as_str()
                        )),
                    )?);
                }
                _ => {}
            }
        }
        for found in &self.contradicted_assertions {
            let inherited = self
                .storage
                .declaration(found.assertion)
                .is_none_or(|assertion| assertion.owner != Some(found.context));
            let reported = if inherited {
                found.context
            } else {
                found.assertion
            };
            if !declared.contains(&reported) {
                continue;
            }
            let mut diagnostic = self.declaration_message_diagnostic(
                reported,
                DiagnosticCode::AnalysisConstraintFailed,
                DiagnosticSeverity::Warning,
                Some(format!(
                    "{} is asserted {}in '{}', but {}.",
                    self.asserted_constraint_label(found.assertion),
                    if denied(found.assertion) {
                        "to be false "
                    } else {
                        ""
                    },
                    self.display_name(found.context),
                    found.check,
                )),
            )?;
            if inherited {
                diagnostic.related = Box::from([
                    self.related_declaration(found.assertion, "Constraint asserted here.")?
                ]);
            }
            diagnostics.push(diagnostic);
        }
        let mut reported = std::collections::BTreeSet::new();
        for context in declared.iter().copied() {
            let satisfy = self.kind_of(context) == Some(DeclarationKind::Satisfy);
            for (_, contextual) in self
                .resolved_expressions
                .contextual
                .range((context, DeclarationId(0))..=(context, DeclarationId(u32::MAX)))
            {
                if !contradicts(contextual.authored, &contextual.evaluation)
                    || !self.authors_an_analysis(contextual.authored)
                    || (satisfy
                        && self
                            .required_constraint_label(contextual.authored)
                            .is_some())
                    || contradicts(
                        contextual.authored,
                        &self.evaluation_for(contextual.authored),
                    )
                    || !reported.insert((context, contextual.effective))
                {
                    continue;
                }
                let label = self
                    .required_constraint_label(contextual.authored)
                    .unwrap_or_else(|| {
                        format!("Constraint '{}'", self.display_name(contextual.authored))
                    });
                let mut diagnostic = self.declaration_message_diagnostic(
                    context,
                    DiagnosticCode::AnalysisConstraintFailed,
                    DiagnosticSeverity::Warning,
                    Some(format!(
                        "{label} evaluated to {} in '{}'.",
                        outcome(contextual.authored),
                        self.display_name(context)
                    )),
                )?;
                diagnostic.related = Box::from([self.related_declaration(
                    contextual.authored,
                    "Constraint evaluated in this context.",
                )?]);
                diagnostics.push(diagnostic);
            }
        }
        Ok(())
    }

    /// Reports each satisfy usage whose claim the model's values contradict (SysML 7.21.4: it
    /// asserts that the requirement is true for its subject, or false when negated).
    ///
    /// An undecided requirement stays quiet: early models have few values, and the verdict with
    /// what it is missing is published for the views to show.
    fn collect_unsatisfied_requirements(
        &self,
        declared: &[DeclarationId],
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), ResolutionError> {
        const NAMED_FAILURES: usize = 3;
        for id in declared.iter().copied() {
            let Some(satisfaction) = self.satisfaction.get(&id) else {
                continue;
            };
            let negated = self
                .storage
                .declaration_facts(id)
                .is_some_and(|facts| facts.negated == Some(true));
            if satisfaction.claim_holds(negated) != Some(false) {
                continue;
            }
            let operand = |kind| {
                self.outgoing_reference_ids(id).iter().find_map(|id| {
                    let reference = self.storage.references.get(id.index())?;
                    (reference.kind == kind).then(|| {
                        let path = self.authored_path(reference.path);
                        if reference.flags.dotted {
                            path.replace("::", ".")
                        } else {
                            path.rsplit("::").next().unwrap_or_default().to_owned()
                        }
                    })
                })
            };
            let named = self
                .storage
                .declaration(id)
                .is_some_and(|declaration| declaration.name.resolved().is_some());
            let requirement = operand(ReferenceKind::SatisfySource)
                .or_else(|| operand(ReferenceKind::FeatureTyping).filter(|_| !named))
                .unwrap_or_else(|| self.known_name(id).to_owned());
            let element = operand(ReferenceKind::SatisfyTarget).unwrap_or_else(|| {
                self.storage
                    .declaration(id)
                    .and_then(|declaration| declaration.owner)
                    .map(|owner| self.known_name(owner))
                    .unwrap_or_default()
                    .to_owned()
            });
            if negated {
                diagnostics.push(self.declaration_message_diagnostic(
                    id,
                    DiagnosticCode::RequirementNotSatisfied,
                    DiagnosticSeverity::Warning,
                    Some(format!(
                        "'{element}' does satisfy '{requirement}', which this 'not satisfy' denies."
                    )),
                )?);
                continue;
            }
            let mut failed = satisfaction.reasons();
            let more = failed.len().saturating_sub(NAMED_FAILURES);
            failed.truncate(NAMED_FAILURES);
            let mut reasons = failed.join("; ");
            if more > 0 {
                reasons.push_str(&format!("; and {more} more"));
            }
            let mut diagnostic = self.declaration_message_diagnostic(
                id,
                DiagnosticCode::RequirementNotSatisfied,
                DiagnosticSeverity::Warning,
                Some(format!(
                    "'{element}' does not satisfy '{requirement}': {reasons}."
                )),
            )?;
            diagnostic.related = satisfaction
                .constraints
                .iter()
                .filter(|check| check.fails_requirement)
                .filter_map(|check| self.declaration_of(check.constraint?))
                .map(|constraint| self.related_declaration(constraint, "Constraint not met."))
                .collect::<Result<_, _>>()?;
            diagnostics.push(diagnostic);
        }
        Ok(())
    }

    /// Reports a document whose imports cannot resolve when the host did not admit its required
    /// standard-library baseline. Availability is a typed publication prerequisite, so this rule
    /// keys on it rather than inferring host policy from source paths.
    ///
    /// A missing baseline is still not what a reader is missing when some other library source was
    /// admitted: a project that draws its language context from an authored project-library usage
    /// resolves those names even with the standard-library baseline disabled or unavailable, and an
    /// unrelated unresolved name there must not be blamed on the baseline. So the hint is also
    /// suppressed whenever any non-workspace source took part in this publication.
    ///
    /// `already` is where this document's diagnostics start, so the rule reads the unresolved
    /// outcomes the earlier producers settled instead of re-deciding them.
    pub(crate) fn collect_library_context(
        &self,
        document: DocumentIdx,
        already: usize,
        availability: sysml_contract::StandardLibraryAvailability,
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), ResolutionError> {
        if availability == sysml_contract::StandardLibraryAvailability::Available {
            return Ok(());
        }
        if self
            .storage
            .documents
            .iter()
            .any(|admitted| admitted.role != source_identity::SourceRole::Workspace)
        {
            return Ok(());
        }
        if !diagnostics[already..].iter().any(|diagnostic| {
            matches!(
                diagnostic.code,
                DiagnosticCode::UnresolvedTypeReference
                    | DiagnosticCode::UnresolvedSpecializesReference
                    | DiagnosticCode::UnresolvedImportTarget
                    | DiagnosticCode::UnresolvedReference
            )
        }) {
            return Ok(());
        }
        // Reported at the first import the document authored: that is the declaration a reader
        // would add a library for. A document with no import states no external dependency.
        let mut first: Option<(TextRange, DeclarationId)> = None;
        for (index, reference) in self.storage.references.iter().enumerate() {
            if reference.import.is_none() {
                continue;
            }
            let source = self
                .storage
                .declaration(reference.source)
                .ok_or(ResolutionError::InvalidStorage)?;
            if source.document != document {
                continue;
            }
            let _ = index;
            let range = document_range(&self.storage, document, &reference.span)?;
            if first.is_none_or(|(current, _)| range < current) {
                first = Some((range, reference.source));
            }
        }
        let Some((range, source)) = first else {
            return Ok(());
        };
        diagnostics.push(Diagnostic {
            payload: None,
            message: match availability {
                sysml_contract::StandardLibraryAvailability::Disabled => "Standard-library resolution is explicitly disabled, so imported language-library names cannot resolve. Remove --no-stdlib or no_stdlib, or configure a compatible KerML/SysML baseline.".into(),
                sysml_contract::StandardLibraryAvailability::Unavailable => "No compatible KerML/SysML standard-library baseline is available, so imported language-library names cannot resolve. Install or configure a compatible standard-library baseline.".into(),
                sysml_contract::StandardLibraryAvailability::Available => unreachable!(),
            },
            code: DiagnosticCode::MissingLibraryContext,
            severity: if availability == sysml_contract::StandardLibraryAvailability::Disabled {
                DiagnosticSeverity::Information
            } else {
                DiagnosticSeverity::Warning
            },
            origin: DiagnosticOrigin::Semantic,
            subject: self.symbol_id(source),
            location: DiagnosticLocation {
                document: writer::document_identity(self, document).into(),
                range,
            },
            related: Box::default(),
        });
        Ok(())
    }

    /// Whether a declaration authored the analysis whose verdict is reported on it.
    ///
    /// A definition is excluded: `constraint def` and `calc def` state what *would* be evaluated,
    /// and reporting a verdict for one would report the template as passing or failing rather than
    /// its usages. A usage that inherits its expression is excluded too -- it authored no analysis,
    /// and the declaration that did is reported once, where it was written.
    pub(crate) fn authors_an_analysis(&self, id: DeclarationId) -> bool {
        self.kind_of(id).is_some_and(|kind| {
            matches!(
                kind,
                DeclarationKind::AnalysisCaseUsage
                    | DeclarationKind::VerificationCaseUsage
                    | DeclarationKind::ConstraintUsage
                    | DeclarationKind::AssertConstraintUsage
                    | DeclarationKind::RequireConstraintUsage
            )
        }) && {
            // A constraint's body expression is its result expression, which owns the
            // evaluation; `evaluation_for` reads it through the same bridge.
            let value = self.value_expression(id);
            self.storage
                .evaluation_facts
                .iter()
                .any(|fact| fact.declaration == id || Some(fact.declaration) == value)
        }
    }
}
