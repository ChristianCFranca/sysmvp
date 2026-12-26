//! The traceability neighbourhood of one element: see [`crate::trace_query`].
//!
//! [`TraceIndex`] reads every authored trace statement of a publication once, in one pass over its
//! declarations. A query then looks at the statements of one element and of what it specializes,
//! so its cost follows the element's degree and not the size of the model.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

use source_identity::SourceRole;
use sysml_contract::ElementKind;

use super::connector_kind;
use super::ends::ConnectorEndSource;
use crate::connection_query::ConnectorKind;
use crate::lower::facts::MetadataAnnotationForm;
use crate::model::element_kind::element_kind;
use crate::model::resolver::SemanticModel;
use crate::model::span::document_range;
use crate::model::{
    AuthoredReferenceId, DeclarationId, DeclarationKind, DocumentIdx, ReferenceKind,
};
use crate::trace_query::{
    TraceElement, TraceFocus, TraceGap, TraceKind, TraceLateral, TraceLateralRole, TraceLevel,
    TraceNeighbour, TraceRelation, TraceSide, TraceTarget,
};
use crate::type_query::{Conformance, SpecializationScope};
use crate::{
    AnnotationForm, MembershipRole, OccurrenceRole, QueryAnswer, QueryOutcome, SourceLocation,
    SymbolId, TextPosition,
};

/// Which end of a statement declares it. A specialization inherits what its general declares, and
/// replaces what it redefines; a statement written apart from its ends is nobody's member.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Member {
    OfLower,
    OfUpper,
    Apart,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct End {
    target: Result<DeclarationId, Box<str>>,
    path: Option<Box<str>>,
}

impl End {
    fn element(target: DeclarationId) -> Self {
        Self {
            target: Ok(target),
            path: None,
        }
    }
}

/// One authored trace statement. `upper` is the end the relationship comes from and `lower` the
/// one that realizes it; a lateral statement keeps its suppliers and clients there, and the ends
/// of an undirected connection are all in `upper`.
#[derive(Debug)]
struct Statement {
    kind: TraceKind,
    identity: Option<DeclarationId>,
    keyword: Option<Box<str>>,
    location: SourceLocation,
    lower: Vec<End>,
    upper: Vec<End>,
    member: Member,
}

impl Statement {
    fn is_lateral(&self) -> bool {
        matches!(self.kind, TraceKind::Dependency | TraceKind::Connection)
    }

    /// Whether the statement relates elements without being one a reader would trace from:
    /// `satisfy a by b` is, `satisfy requirement r : R by b` also declares `r`.
    fn only_relates(&self) -> bool {
        self.identity.is_some_and(|identity| {
            !self
                .lower
                .iter()
                .chain(&self.upper)
                .any(|end| end.target == Ok(identity))
        })
    }
}

/// Every trace statement of one publication, by the elements it relates.
///
/// Depends on the settled storage, reference outcomes, memberships and specialization closure of
/// the publication it was built from, none of which change after publication.
#[derive(Debug, Default)]
pub(crate) struct TraceIndex {
    statements: Vec<Statement>,
    by_lower: BTreeMap<DeclarationId, Vec<usize>>,
    by_upper: BTreeMap<DeclarationId, Vec<usize>>,
    by_identity: BTreeMap<DeclarationId, usize>,
    /// The usages the author typed by a definition.
    usages: BTreeMap<DeclarationId, Vec<DeclarationId>>,
    subclassifiers: BTreeMap<DeclarationId, Vec<DeclarationId>>,
}

/// One step from an element: a statement or a typing, and the end it leads to.
struct Link {
    kind: TraceKind,
    statement: Option<usize>,
    end: End,
    via: Option<DeclarationId>,
}

/// The declarations and conformance roles of the `RequirementDerivation` library.
pub(super) struct DerivationAnchors {
    pub(super) derivation: DeclarationId,
    pub(super) original: DeclarationId,
    pub(super) derived: DeclarationId,
}

fn is_requirement(kind: ElementKind) -> bool {
    kind.conforms_to(ElementKind::RequirementUsage)
        || kind.conforms_to(ElementKind::RequirementDefinition)
}

fn is_concern(kind: ElementKind) -> bool {
    kind.conforms_to(ElementKind::ConcernUsage) || kind.conforms_to(ElementKind::ConcernDefinition)
}

fn is_use_case(kind: ElementKind) -> bool {
    kind.conforms_to(ElementKind::UseCaseUsage) || kind.conforms_to(ElementKind::UseCaseDefinition)
}

fn is_behavior(kind: ElementKind) -> bool {
    kind.conforms_to(ElementKind::ActionUsage) || kind.conforms_to(ElementKind::ActionDefinition)
}

fn is_state(kind: ElementKind) -> bool {
    kind.conforms_to(ElementKind::StateUsage) || kind.conforms_to(ElementKind::StateDefinition)
}

fn is_namespace(kind: ElementKind) -> bool {
    kind == ElementKind::Namespace || kind.conforms_to(ElementKind::Package)
}

/// The keywords each declaration is marked with: as authored, and the metadata definition each
/// one settles to.
type Keywords = BTreeMap<DeclarationId, Vec<(Box<str>, Option<DeclarationId>)>>;

impl<D> SemanticModel<D> {
    // ------------------------------------------------------------------------------------------
    // The index
    // ------------------------------------------------------------------------------------------

    pub(crate) fn trace_index(&self) -> TraceIndex {
        let mut index = TraceIndex::default();
        let keywords = self.trace_keywords();
        let derivation = self.derivation_anchors();
        let refinement = self.library_declaration("ModelingMetadata::Refinement");
        for document in (0..self.storage.documents.len())
            .filter_map(|index| DocumentIdx::from_index(index).ok())
            .filter(|document| self.is_traced_document(*document))
        {
            for id in self.documents.document_declarations(document) {
                self.index_typing(*id, &mut index);
                self.index_statements(
                    *id,
                    &keywords,
                    derivation.as_ref(),
                    refinement,
                    &mut index.statements,
                );
            }
        }
        index.statements.sort_by(|left, right| {
            left.kind
                .cmp(&right.kind)
                .then_with(|| self.source_order(&left.location, &right.location))
        });
        for (position, statement) in index.statements.iter().enumerate() {
            if let Some(identity) = statement.identity {
                index.by_identity.entry(identity).or_insert(position);
            }
            for (ends, map) in [
                (&statement.lower, &mut index.by_lower),
                (&statement.upper, &mut index.by_upper),
            ] {
                for end in ends {
                    if let Ok(target) = end.target {
                        let row = map.entry(target).or_default();
                        if row.last() != Some(&position) {
                            row.push(position);
                        }
                    }
                }
            }
        }
        index
    }

    /// The standard library states no trace of its own, and every model specializes it.
    fn is_traced_document(&self, document: DocumentIdx) -> bool {
        self.storage
            .document(document)
            .is_some_and(|record| record.role != SourceRole::StandardLibrary)
    }

    fn is_traced(&self, id: DeclarationId) -> bool {
        self.storage
            .declaration(id)
            .is_some_and(|declaration| self.is_traced_document(declaration.document))
    }

    /// An end stands for what the connection relates, and is not an element of its own.
    fn is_connector_end(&self, id: DeclarationId) -> bool {
        self.storage
            .declaration_facts(id)
            .is_some_and(|facts| facts.positional_end.is_some() || facts.modifiers.end)
    }

    fn source_order(&self, left: &SourceLocation, right: &SourceLocation) -> Ordering {
        self.document_order(left.document, right.document)
            .then_with(|| left.range.cmp(&right.range))
    }

    fn library_declaration(&self, name: &str) -> Option<DeclarationId> {
        match self.resolve_qualifier_scopes(None, name).ok()?.as_slice() {
            [declaration] => Some(*declaration),
            _ => None,
        }
    }

    pub(super) fn derivation_anchors(&self) -> Option<DerivationAnchors> {
        Some(DerivationAnchors {
            derivation: self.library_declaration("DerivationConnections::Derivation")?,
            original: self.library_declaration("DerivationConnections::originalRequirements")?,
            derived: self.library_declaration("DerivationConnections::derivedRequirements")?,
        })
    }

    pub(super) fn specializes(&self, specific: DeclarationId, general: DeclarationId) -> bool {
        self.conformance(specific, general, SpecializationScope::AnySpecialization)
            == Conformance::Conforms
    }

    /// The `#keyword` annotations of each declaration, with the definition each one names.
    fn trace_keywords(&self) -> Keywords {
        let mut keywords = BTreeMap::<_, Vec<_>>::new();
        for record in self.storage.metadata_annotations.iter() {
            if record.form != MetadataAnnotationForm::PrefixKeyword
                || !self.is_traced(record.annotation)
            {
                continue;
            }
            for (reference, authored) in
                self.authored_references(record.annotation, &[ReferenceKind::MetadataAnnotation])
            {
                let path = self.authored_path(authored.path);
                let name = path.rsplit("::").next().unwrap_or(&path).into();
                keywords
                    .entry(record.annotated_element)
                    .or_default()
                    .push((name, self.settled_target(reference)));
            }
        }
        keywords
    }

    fn index_typing(&self, id: DeclarationId, index: &mut TraceIndex) {
        let Some(kind) = self.kind_of(id).map(element_kind) else {
            return;
        };
        if kind.conforms_to(ElementKind::Definition) {
            for general in self.settled_targets(id, &[ReferenceKind::Subclassification]) {
                index.subclassifiers.entry(general).or_default().push(id);
            }
            return;
        }
        if !kind.conforms_to(ElementKind::Usage)
            || kind.conforms_to(ElementKind::AttributeUsage)
            || self.is_connector_end(id)
            || !matches!(
                self.effective_membership_role(id),
                None | Some(
                    MembershipRole::FramedConcern
                        | MembershipRole::RequirementVerification
                        | MembershipRole::StateSubaction(_)
                        | MembershipRole::Variant
                )
            )
        {
            return;
        }
        for definition in self.settled_targets(id, &[ReferenceKind::FeatureTyping]) {
            if self.is_traced(definition) {
                index.usages.entry(definition).or_default().push(id);
            }
        }
    }

    // ------------------------------------------------------------------------------------------
    // Statements
    // ------------------------------------------------------------------------------------------

    /// What an authored reference leads to: the element, or its spelling when it did not settle.
    fn trace_end(&self, reference: AuthoredReferenceId) -> End {
        let Some(authored) = self.storage.references.get(reference.index()) else {
            return End {
                target: Err("".into()),
                path: None,
            };
        };
        // `a::b.c` as authored: a `.` ends each chaining feature, and `::` qualifies within one.
        let mut spelled = String::new();
        for (index, segment) in self.authored_path(authored.path).split("::").enumerate() {
            let hop = index > 0
                && u32::try_from(index - 1)
                    .is_ok_and(|last| authored.chaining_feature_ends.contains(&last));
            spelled += match index {
                0 => "",
                _ if hop => ".",
                _ => "::",
            };
            spelled += segment;
        }
        let dotted = authored.chaining_feature_ends.len() > 1;
        // A chain whose interior hop failed has no settled end either.
        let whole = !dotted
            || self
                .resolution
                .member_access_paths
                .get(&reference)
                .is_none_or(|hops| {
                    hops.iter().all(|hop| {
                        matches!(hop, crate::resolve::results::ResolutionStatus::Resolved(_))
                    })
                });
        match self.settled_target(reference).filter(|_| whole) {
            Some(target) => End {
                target: Ok(self.trace_subject(target)),
                path: dotted.then(|| spelled.into()),
            },
            None => End {
                target: Err(spelled.into()),
                path: None,
            },
        }
    }

    /// The element a reader means by `id`: `perform a;` declares a usage that stands for `a`, and
    /// so do the reference forms of `exhibit`, `frame`, `verify` and `satisfy`.
    fn trace_subject(&self, id: DeclarationId) -> DeclarationId {
        let mut current = id;
        for _ in 0..8 {
            let next = self
                .trace_reference(current)
                .and_then(|reference| self.settled_target(reference));
            match next {
                Some(next) if next != current => current = next,
                _ => break,
            }
        }
        current
    }

    /// The reference by which a relationship usage names the element it stands for, if it does not
    /// declare one itself.
    fn trace_reference(&self, id: DeclarationId) -> Option<AuthoredReferenceId> {
        use DeclarationKind as K;
        let kinds: &[ReferenceKind] = match self.kind_of(id)? {
            K::PerformActionUsage | K::ExhibitStateUsage | K::Frame => &[
                ReferenceKind::References,
                ReferenceKind::EntryActionBinding,
                ReferenceKind::DoActionBinding,
                ReferenceKind::ExitActionBinding,
            ],
            K::EntryActionBinding => &[ReferenceKind::EntryActionBinding],
            K::DoActionBinding => &[ReferenceKind::DoActionBinding],
            K::ExitActionBinding => &[ReferenceKind::ExitActionBinding],
            K::VerifyRequirement => &[ReferenceKind::VerifyRequirementTarget],
            K::Satisfy => &[ReferenceKind::SatisfySource],
            _ => return None,
        };
        self.authored_references(id, kinds)
            .first()
            .map(|(reference, _)| *reference)
    }

    fn subject_end(&self, id: DeclarationId) -> End {
        self.trace_reference(id)
            .map_or_else(|| End::element(id), |reference| self.trace_end(reference))
    }

    /// The element a member belongs to, past the transition that carries an effect.
    fn trace_owner(&self, id: DeclarationId) -> Option<(DeclarationId, ElementKind)> {
        let mut owner = self.storage.declaration(id)?.owner?;
        while self.kind_of(owner) == Some(DeclarationKind::Transition) {
            owner = self.storage.declaration(owner)?.owner?;
        }
        let owner = self.trace_subject(owner);
        let kind = element_kind(self.kind_of(owner)?);
        (!is_namespace(kind)).then_some((owner, kind))
    }

    fn index_statements(
        &self,
        id: DeclarationId,
        keywords: &Keywords,
        derivation: Option<&DerivationAnchors>,
        refinement: Option<DeclarationId>,
        statements: &mut Vec<Statement>,
    ) {
        use DeclarationKind as K;
        let (Some(kind), Some(location)) = (self.kind_of(id), self.source_location(id)) else {
            return;
        };
        let references = |kinds: &[ReferenceKind]| {
            self.authored_references(id, kinds)
                .into_iter()
                .map(|(reference, _)| self.trace_end(reference))
                .collect::<Vec<_>>()
        };
        let mut push = |kind, lower: Vec<End>, upper: Vec<End>, member, keyword| {
            statements.push(Statement {
                kind,
                identity: Some(id),
                keyword,
                location,
                lower,
                upper,
                member,
            });
        };
        match kind {
            K::PerformActionUsage
            | K::EntryActionBinding
            | K::DoActionBinding
            | K::ExitActionBinding
            | K::ExhibitStateUsage => {
                let Some((owner, owner_kind)) = self.trace_owner(id) else {
                    return;
                };
                let trace = if kind == K::ExhibitStateUsage {
                    TraceKind::Exhibit
                } else {
                    TraceKind::Perform
                };
                let (owner, performed) = (vec![End::element(owner)], vec![self.subject_end(id)]);
                if is_behavior(owner_kind) {
                    push(TraceKind::Call, performed, owner, Member::OfUpper, None);
                } else {
                    push(trace, owner, performed, Member::OfLower, None);
                }
            }
            K::ActionUsage | K::StateUsage | K::AcceptActionUsage | K::SendActionUsage => {
                if self.effective_name(id).is_none()
                    || !matches!(
                        self.effective_membership_role(id),
                        None | Some(MembershipRole::StateSubaction(_) | MembershipRole::Variant)
                    )
                {
                    return;
                }
                let Some((owner, owner_kind)) = self.trace_owner(id) else {
                    return;
                };
                let (owner, own) = (vec![End::element(owner)], vec![End::element(id)]);
                if is_behavior(owner_kind) {
                    push(TraceKind::Step, own, owner, Member::OfUpper, None);
                } else if is_state(element_kind(kind)) {
                    push(TraceKind::Exhibit, owner, own, Member::OfLower, None);
                } else {
                    push(TraceKind::Perform, owner, own, Member::OfLower, None);
                }
            }
            K::Allocate | K::AllocationDefinition => {
                // A named end (`allocate (x ::> a, y ::> b)`) holds the reference itself.
                let wired = |kind| {
                    std::iter::once(id)
                        .chain(self.child_declarations(id).iter().copied())
                        .flat_map(|source| self.authored_references(source, &[kind]))
                        .map(|(reference, _)| self.trace_end(reference))
                        .collect::<Vec<_>>()
                };
                let mut upper = wired(ReferenceKind::AllocateSource);
                let mut lower = wired(ReferenceKind::AllocateTarget);
                if upper.is_empty() && lower.is_empty() {
                    let mut ends = self
                        .trace_connector_ends(id)
                        .into_iter()
                        .map(|(_, end)| end);
                    upper.extend(ends.next());
                    lower.extend(ends);
                }
                if !upper.is_empty() && !lower.is_empty() {
                    push(TraceKind::Allocation, lower, upper, Member::Apart, None);
                }
            }
            K::Dependency => {
                let marks = keywords.get(&id).map(Vec::as_slice).unwrap_or_default();
                let refines = refinement.is_some_and(|refinement| {
                    marks.iter().any(|(_, definition)| {
                        definition.is_some_and(|definition| {
                            definition == refinement || self.specializes(definition, refinement)
                        })
                    })
                });
                push(
                    if refines {
                        TraceKind::Refinement
                    } else {
                        TraceKind::Dependency
                    },
                    references(&[ReferenceKind::DependencyClient]),
                    references(&[ReferenceKind::DependencySupplier]),
                    Member::Apart,
                    marks.first().map(|(name, _)| name.clone()),
                );
            }
            K::Satisfy => {
                let lower = match references(&[
                    ReferenceKind::SatisfyTarget,
                    ReferenceKind::MemberAccessOperand,
                ]) {
                    // Without `by`, the containing definition or usage satisfies (SysML 7.21.4).
                    ends if ends.is_empty() => match self.trace_owner(id) {
                        Some((owner, _)) => vec![End::element(owner)],
                        None => Vec::new(),
                    },
                    ends => ends,
                };
                let negated = self
                    .storage
                    .declaration_facts(id)
                    .is_some_and(|facts| facts.negated == Some(true));
                let trace = if negated {
                    TraceKind::NotSatisfy
                } else {
                    TraceKind::Satisfy
                };
                let upper = vec![self.subject_end(id)];
                push(trace, lower, upper, Member::Apart, None);
            }
            K::VerifyRequirement => {
                let case = self.enclosing(id, |kind| {
                    let kind = element_kind(kind);
                    kind.conforms_to(ElementKind::VerificationCaseUsage)
                        || kind.conforms_to(ElementKind::VerificationCaseDefinition)
                });
                if let Some(case) = case {
                    push(
                        TraceKind::Verification,
                        vec![End::element(case)],
                        vec![self.subject_end(id)],
                        Member::OfLower,
                        None,
                    );
                }
            }
            K::Frame => {
                if let Some((owner, _)) = self.trace_owner(id) {
                    push(
                        TraceKind::Frame,
                        vec![End::element(owner)],
                        vec![self.subject_end(id)],
                        Member::OfLower,
                        None,
                    );
                }
            }
            K::RequirementUsage | K::ConcernUsage | K::RequireConstraintUsage => {
                let Some((owner, _)) = self
                    .trace_owner(id)
                    .filter(|(_, owner_kind)| is_requirement(*owner_kind))
                else {
                    return;
                };
                let lower = if kind == K::RequireConstraintUsage {
                    // `require r;` makes `r` a condition of the owner, as a member would be.
                    let mut required =
                        references(&[ReferenceKind::References, ReferenceKind::Subsetting]);
                    required.retain(|end| {
                        end.target.as_ref().is_ok_and(|target| {
                            self.kind_of(*target)
                                .is_some_and(|kind| is_requirement(element_kind(kind)))
                        })
                    });
                    required
                } else {
                    vec![End::element(id)]
                };
                if !lower.is_empty() {
                    push(
                        TraceKind::Subrequirement,
                        lower,
                        vec![End::element(owner)],
                        Member::OfUpper,
                        None,
                    );
                }
            }
            K::UseCaseUsage
                if self
                    .storage
                    .declaration_facts(id)
                    .is_some_and(|facts| facts.is_included_use_case) =>
            {
                if let Some((owner, owner_kind)) = self.trace_owner(id) {
                    let (owner, own) = (vec![End::element(owner)], vec![End::element(id)]);
                    if is_behavior(owner_kind) {
                        push(TraceKind::Include, own, owner, Member::OfUpper, None);
                    } else {
                        push(TraceKind::Include, owner, own, Member::OfLower, None);
                    }
                }
            }
            _ if connector_kind(kind) == Some(ConnectorKind::Connection) => {
                if self.is_connector_end(id) {
                    return;
                }
                let marks = keywords.get(&id).map(Vec::as_slice).unwrap_or_default();
                let mut peers = Vec::new();
                if let Some(anchors) =
                    derivation.filter(|anchors| self.specializes(id, anchors.derivation))
                {
                    let (mut original, mut derived) = (Vec::new(), Vec::new());
                    for (role, end) in self.trace_connector_ends(id) {
                        let is = |general| role.is_some_and(|role| self.specializes(role, general));
                        if is(anchors.original) {
                            original.push(end);
                        } else if is(anchors.derived) {
                            derived.push(end);
                        } else {
                            peers.push(end);
                        }
                    }
                    if !original.is_empty() && !derived.is_empty() {
                        push(
                            TraceKind::Derivation,
                            derived,
                            original,
                            Member::Apart,
                            marks.first().map(|(name, _)| name.clone()),
                        );
                        return;
                    }
                    peers.extend(original);
                    peers.extend(derived);
                } else if !marks.is_empty() {
                    peers.extend(
                        self.trace_connector_ends(id)
                            .into_iter()
                            .map(|(_, end)| end),
                    );
                }
                if peers.len() > 1 {
                    push(
                        TraceKind::Connection,
                        Vec::new(),
                        peers,
                        Member::Apart,
                        marks.first().map(|(name, _)| name.clone()),
                    );
                }
            }
            _ => {}
        }
        // `include u;` has no declaration of its own: the reference is the owner's.
        for (reference, authored) in self.authored_references(id, &[ReferenceKind::IncludeUseCase])
        {
            let Some(document) = self.storage.declaration(id).map(|value| value.document) else {
                continue;
            };
            let (Some(handle), Ok(range)) = (
                self.document_handle(document),
                document_range(&self.storage, document, &authored.span),
            ) else {
                continue;
            };
            let (owner, included) = (vec![End::element(id)], vec![self.trace_end(reference)]);
            let (lower, upper, member) = if is_behavior(element_kind(kind)) {
                (included, owner, Member::OfUpper)
            } else {
                (owner, included, Member::OfLower)
            };
            statements.push(Statement {
                kind: TraceKind::Include,
                identity: None,
                keyword: None,
                location: SourceLocation {
                    document: handle,
                    range,
                    role: OccurrenceRole::Reference,
                },
                lower,
                upper,
                member,
            });
        }
    }

    /// The ends of a connector in authored order, each with the feature that declares it. An end
    /// of a definition is wired to nothing: the author relates the types of the ends.
    fn trace_connector_ends(&self, id: DeclarationId) -> Vec<(Option<DeclarationId>, End)> {
        let definition = self
            .kind_of(id)
            .is_some_and(|kind| element_kind(kind).conforms_to(ElementKind::Definition));
        self.connector_end_sources(id)
            .into_iter()
            .filter_map(|source| match source {
                ConnectorEndSource::Bare(reference) => Some((None, self.trace_end(reference))),
                ConnectorEndSource::Declared {
                    declaration,
                    reference: Some(reference),
                } => Some((Some(declaration), self.trace_end(reference))),
                ConnectorEndSource::Declared {
                    declaration,
                    reference: None,
                } => self
                    .authored_references(declaration, &[ReferenceKind::FeatureTyping])
                    .first()
                    .filter(|_| definition)
                    .map(|(reference, _)| (Some(declaration), self.trace_end(*reference))),
            })
            .collect()
    }

    // ------------------------------------------------------------------------------------------
    // Neighbours
    // ------------------------------------------------------------------------------------------

    /// What `id` specializes in the model, nearest first, and the members it redefines on the way.
    fn trace_generals(&self, id: DeclarationId) -> (Vec<DeclarationId>, BTreeSet<DeclarationId>) {
        let mut seen = BTreeSet::from([id]);
        let mut redefined = BTreeSet::new();
        let mut generals = Vec::new();
        let mut pending = VecDeque::from([id]);
        while let Some(current) = pending.pop_front() {
            for member in self.child_declarations(current) {
                redefined.extend(self.settled_targets(*member, &[ReferenceKind::Redefinition]));
            }
            for general in self.types.ordered_generals(current) {
                if self.is_traced(*general) && seen.insert(*general) {
                    generals.push(*general);
                    pending.push_back(*general);
                }
            }
        }
        (generals, redefined)
    }

    /// The definitions of a usage, with what those specialize.
    fn trace_definitions(&self, id: DeclarationId) -> BTreeSet<DeclarationId> {
        let mut seen = BTreeSet::new();
        let mut pending = self.settled_targets(id, &[ReferenceKind::FeatureTyping]);
        while let Some(current) = pending.pop() {
            if self.is_traced(current) && seen.insert(current) {
                pending.extend(self.settled_targets(current, &[ReferenceKind::Subclassification]));
            }
        }
        seen
    }

    /// The usages of a definition and of what specializes it, each with the one that types it.
    fn trace_usages(
        &self,
        index: &TraceIndex,
        definition: DeclarationId,
    ) -> Vec<(DeclarationId, DeclarationId)> {
        let mut seen = BTreeSet::from([definition]);
        let mut pending = VecDeque::from([definition]);
        let mut usages = Vec::new();
        while let Some(current) = pending.pop_front() {
            for usage in index.usages.get(&current).into_iter().flatten() {
                usages.push((*usage, current));
            }
            for specific in index.subclassifiers.get(&current).into_iter().flatten() {
                if seen.insert(*specific) {
                    pending.push_back(*specific);
                }
            }
        }
        usages
    }

    fn trace_links(&self, index: &TraceIndex, id: DeclarationId, side: TraceSide) -> Vec<Link> {
        let (generals, redefined) = self.trace_generals(id);
        let definitions = match side {
            TraceSide::Why => BTreeSet::new(),
            TraceSide::How => self.trace_definitions(id),
        };
        let own = match side {
            TraceSide::Why => &index.by_lower,
            TraceSide::How => &index.by_upper,
        };
        let mut links = Vec::new();
        for source in std::iter::once(id).chain(generals) {
            let via = (source != id).then_some(source);
            for position in own.get(&source).into_iter().flatten() {
                let statement = &index.statements[*position];
                if statement.is_lateral() {
                    continue;
                }
                let inherited = match (side, statement.member) {
                    // A member of the container is not itself the container's.
                    (TraceSide::Why, Member::OfUpper) => false,
                    (TraceSide::Why, Member::OfLower) | (TraceSide::How, Member::OfUpper) => {
                        !statement
                            .identity
                            .is_some_and(|identity| redefined.contains(&identity))
                    }
                    // What holds of a general element holds of the ones that specialize it.
                    (TraceSide::Why, Member::Apart) => true,
                    // Whoever realizes another usage does not realize this one; whoever realizes
                    // the definition does.
                    (TraceSide::How, Member::OfLower | Member::Apart) => {
                        definitions.contains(&source)
                    }
                };
                if via.is_some() && !inherited {
                    continue;
                }
                let ends = match side {
                    TraceSide::Why => &statement.upper,
                    TraceSide::How => &statement.lower,
                };
                for end in ends {
                    let mut push = |end: End, via| {
                        if end.target != Ok(id) {
                            links.push(Link {
                                kind: statement.kind,
                                statement: Some(*position),
                                end,
                                via,
                            });
                        }
                    };
                    // A definition realizes something through its usages.
                    let usages = match (side, &end.target) {
                        (TraceSide::How, Ok(target)) => self.trace_usages(index, *target),
                        _ => Vec::new(),
                    };
                    if usages.is_empty() {
                        push(end.clone(), via);
                    }
                    for (usage, _) in usages {
                        push(End::element(usage), end.target.as_ref().ok().copied());
                    }
                }
            }
        }
        if side == TraceSide::How {
            for (usage, definition) in self.trace_usages(index, id) {
                links.push(Link {
                    kind: TraceKind::Usage,
                    statement: None,
                    end: End::element(usage),
                    via: (definition != id).then_some(definition),
                });
            }
        }
        // The same neighbour may be stated here and by a general element: the nearest one counts.
        let mut seen = BTreeSet::new();
        links.retain(|link| {
            seen.insert((
                link.kind,
                link.end.target.clone(),
                link.end.path.clone(),
                // Two statements in the model stay two rows when both are the element's own.
                link.via.is_none().then_some(link.statement),
            ))
        });
        let stated = links
            .iter()
            .filter(|link| link.via.is_none())
            .map(|link| (link.kind, link.end.target.clone()))
            .collect::<BTreeSet<_>>();
        links.retain(|link| {
            link.via.is_none() || !stated.contains(&(link.kind, link.end.target.clone()))
        });
        links.sort_by_key(|link| (link.kind, link.statement));
        links
    }

    /// Whether something states `wanted` of a requirement that contains `id`, at any depth.
    fn container_has(&self, index: &TraceIndex, id: DeclarationId, wanted: TraceKind) -> bool {
        let mut seen = BTreeSet::from([id]);
        let mut pending = vec![id];
        while let Some(current) = pending.pop() {
            for position in index.by_lower.get(&current).into_iter().flatten() {
                let statement = &index.statements[*position];
                if statement.kind != TraceKind::Subrequirement {
                    continue;
                }
                for container in statement
                    .upper
                    .iter()
                    .filter_map(|end| end.target.as_ref().ok())
                {
                    if !seen.insert(*container) {
                        continue;
                    }
                    if self
                        .trace_links(index, *container, TraceSide::How)
                        .iter()
                        .any(|link| link.kind == wanted)
                    {
                        return true;
                    }
                    pending.push(*container);
                }
            }
        }
        false
    }

    fn trace_gaps(
        &self,
        index: &TraceIndex,
        id: DeclarationId,
        side: TraceSide,
        links: &[Link],
    ) -> Box<[TraceGap]> {
        let Some(kind) = self.kind_of(id).map(element_kind) else {
            return Box::default();
        };
        if side == TraceSide::Why {
            let ends_here = !links.is_empty() || is_concern(kind) || is_use_case(kind);
            // What a definition is for is stated where it is used.
            return if ends_here || !self.trace_usages(index, id).is_empty() {
                Box::default()
            } else {
                Box::new([TraceGap::ChainStops])
            };
        }
        let states_a_requirement = kind == ElementKind::RequirementUsage
            || kind == ElementKind::RequirementDefinition
            || kind == ElementKind::SatisfyRequirementUsage;
        let has = |wanted| links.iter().any(|link| link.kind == wanted);
        // What a requirement is broken into is satisfied and verified there.
        if !states_a_requirement
            || has(TraceKind::Derivation)
            || has(TraceKind::Subrequirement)
            || has(TraceKind::Usage)
        {
            return Box::default();
        }
        [
            (TraceKind::Satisfy, TraceGap::NotSatisfied),
            (TraceKind::Verification, TraceGap::NotVerified),
        ]
        .into_iter()
        // Satisfying a requirement satisfies its members (SysML 7.21.1), and so does verifying it.
        .filter(|(wanted, _)| !has(*wanted) && !self.container_has(index, id, *wanted))
        .map(|(_, gap)| gap)
        .collect()
    }

    // ------------------------------------------------------------------------------------------
    // Queries
    // ------------------------------------------------------------------------------------------

    fn trace_relation(&self, statement: &Statement) -> TraceRelation {
        TraceRelation {
            kind: statement.kind,
            identity: statement.identity.and_then(|id| self.symbol_id(id)),
            keyword: statement.keyword.clone(),
            location: statement.location,
        }
    }

    fn trace_target(&self, end: &End) -> Option<TraceTarget> {
        Some(match &end.target {
            Ok(target) => TraceTarget::Element(self.symbol_id(*target)?),
            Err(authored) => TraceTarget::Unresolved {
                authored: authored.clone(),
            },
        })
    }

    fn trace_neighbour(
        &self,
        index: &TraceIndex,
        side: TraceSide,
        link: &Link,
    ) -> Option<TraceNeighbour> {
        let relation = match link.statement {
            Some(position) => self.trace_relation(&index.statements[position]),
            None => {
                let usage = *link.end.target.as_ref().ok()?;
                TraceRelation {
                    kind: link.kind,
                    identity: self.symbol_id(usage),
                    keyword: None,
                    location: self.source_location(usage)?,
                }
            }
        };
        let (continues, gaps) = match link.end.target {
            Ok(target) => {
                let links = self.trace_links(index, target, side);
                (
                    !links.is_empty(),
                    self.trace_gaps(index, target, side, &links),
                )
            }
            Err(_) => (false, Box::default()),
        };
        Some(TraceNeighbour {
            relation,
            target: self.trace_target(&link.end)?,
            path: link.end.path.clone(),
            via: link.via.and_then(|via| self.symbol_id(via)),
            continues,
            gaps,
        })
    }

    pub(crate) fn trace_level(
        &self,
        index: &TraceIndex,
        symbol: SymbolId,
        side: TraceSide,
    ) -> QueryOutcome<TraceLevel> {
        let id = match self.single_declaration(symbol) {
            Ok(id) => id,
            Err(outcome) => return outcome,
        };
        let (links, gaps) = match self.relation_only(index, id) {
            Some(position) => {
                let statement = &index.statements[position];
                let ends = match side {
                    _ if statement.is_lateral() => &[][..],
                    TraceSide::Why => &statement.upper,
                    TraceSide::How => &statement.lower,
                };
                let links = ends
                    .iter()
                    .map(|end| Link {
                        kind: statement.kind,
                        statement: Some(position),
                        end: end.clone(),
                        via: None,
                    })
                    .collect::<Vec<_>>();
                (links, Box::default())
            }
            None => {
                let links = self.trace_links(index, id, side);
                let gaps = self.trace_gaps(index, id, side, &links);
                (links, gaps)
            }
        };
        self.resolved_outcome(TraceLevel {
            neighbours: links
                .iter()
                .filter_map(|link| self.trace_neighbour(index, side, link))
                .collect(),
            gaps,
        })
    }

    pub(crate) fn trace_laterals(
        &self,
        index: &TraceIndex,
        symbol: SymbolId,
    ) -> QueryOutcome<Box<[TraceLateral]>> {
        let id = match self.single_declaration(symbol) {
            Ok(id) => id,
            Err(outcome) => return outcome,
        };
        let mut laterals = Vec::new();
        let mut push = |statement: &Statement, end: &End, role, via: Option<DeclarationId>| {
            laterals.extend(self.trace_target(end).map(|target| TraceLateral {
                relation: self.trace_relation(statement),
                target,
                path: end.path.clone(),
                via: via.and_then(|via| self.symbol_id(via)),
                role,
            }));
        };
        let supplier = |statement: &Statement| match statement.kind {
            TraceKind::Connection => TraceLateralRole::Peer,
            _ => TraceLateralRole::Supplier,
        };
        if let Some(position) = self.relation_only(index, id) {
            let statement = &index.statements[position];
            if statement.is_lateral() {
                for end in &statement.upper {
                    push(statement, end, supplier(statement), None);
                }
                for end in &statement.lower {
                    push(statement, end, TraceLateralRole::Client, None);
                }
            }
            return self.resolved_outcome(laterals.into_boxed_slice());
        }
        let mut seen = BTreeSet::new();
        for source in std::iter::once(id).chain(self.trace_generals(id).0) {
            let via = (source != id).then_some(source);
            let positions = [&index.by_lower, &index.by_upper]
                .into_iter()
                .flat_map(|map| map.get(&source).into_iter().flatten().copied())
                .filter(|position| index.statements[*position].is_lateral())
                .collect::<BTreeSet<_>>();
            for position in positions {
                if !seen.insert(position) {
                    continue;
                }
                let statement = &index.statements[position];
                let is_source = |end: &&End| end.target == Ok(source);
                let depends = statement.lower.iter().any(|end| is_source(&end));
                let supplies = statement.upper.iter().any(|end| is_source(&end));
                if depends || statement.kind == TraceKind::Connection {
                    for end in statement.upper.iter().filter(|end| !is_source(end)) {
                        push(statement, end, supplier(statement), via);
                    }
                }
                if supplies {
                    for end in statement.lower.iter().filter(|end| !is_source(end)) {
                        push(statement, end, TraceLateralRole::Client, via);
                    }
                }
            }
        }
        self.resolved_outcome(laterals.into_boxed_slice())
    }

    /// The statement a declaration is, when it only relates other elements.
    fn relation_only(&self, index: &TraceIndex, id: DeclarationId) -> Option<usize> {
        index
            .by_identity
            .get(&id)
            .copied()
            .filter(|position| index.statements[*position].only_relates())
    }

    pub(crate) fn trace_focus(
        &self,
        index: &TraceIndex,
        symbol: SymbolId,
    ) -> QueryOutcome<TraceFocus> {
        match self.single_declaration(symbol) {
            Ok(id) => self.resolved_outcome(match self.relation_only(index, id) {
                Some(position) => {
                    TraceFocus::Relation(self.trace_relation(&index.statements[position]))
                }
                None => TraceFocus::Element(symbol),
            }),
            Err(outcome) => outcome,
        }
    }

    /// What a trace is centred on for a cursor: the element the name under it means or, away from
    /// a name, the innermost statement or named element around it. `None` in the blank space of a
    /// package, which is not something a reader traces.
    pub(crate) fn trace_focus_at(
        &self,
        index: &TraceIndex,
        document: &str,
        position: TextPosition,
    ) -> QueryOutcome<Option<TraceFocus>> {
        let named = match self.target_at(document, position).answer {
            QueryAnswer::Resolved(target) => self.declaration_of(target.symbol).filter(|id| {
                match self.kind_of(*id) {
                    // An objective stands for its case, which is what verifies.
                    Some(DeclarationKind::ObjectiveRequirement) => false,
                    // `#derivation` names its metadata definition and means the marked statement.
                    Some(DeclarationKind::MetadataDefinition) => {
                        self.declaration_identifier_at(*id, document, position)
                    }
                    _ => {
                        self.is_traced(*id)
                            || self.declaration_identifier_at(*id, document, position)
                    }
                }
            }),
            _ => None,
        };
        let around = || {
            let document = self.documents.document(&self.storage, document)?;
            let mut current = self
                .documents
                .positions(document)?
                .spans
                .innermost_containing(position)?;
            loop {
                let kind = self.kind_of(current)?;
                if is_namespace(element_kind(kind)) {
                    return None;
                }
                if self.relation_only(index, current).is_some()
                    || (self.effective_name(current).is_some()
                        && !self.is_connector_end(current)
                        && kind != DeclarationKind::ObjectiveRequirement)
                {
                    return Some(current);
                }
                current = self.storage.declaration(current)?.owner?;
            }
        };
        let focus = named
            .map(|id| match self.relation_only(index, id) {
                // The name in `perform a;` means `a`; the name of a dependency means itself.
                Some(_) => self.trace_subject(id),
                None => id,
            })
            .or_else(around)
            .and_then(|id| self.symbol_id(id));
        match focus {
            Some(symbol) => {
                let QueryOutcome {
                    completeness,
                    answer,
                } = self.trace_focus(index, symbol);
                match answer {
                    QueryAnswer::Resolved(focus) => {
                        QueryOutcome::new(completeness, QueryAnswer::Resolved(Some(focus)))
                    }
                    _ => self.query_outcome(QueryAnswer::Unresolved),
                }
            }
            None => self.resolved_outcome(None),
        }
    }

    fn declaration_identifier_at(
        &self,
        id: DeclarationId,
        document: &str,
        position: TextPosition,
    ) -> bool {
        self.declaration_document_identity(id) == Some(document)
            && self
                .declaration_identifier_range(id)
                .is_some_and(|range| super::range_contains(range, position))
    }

    pub(crate) fn trace_element(&self, symbol: SymbolId) -> Option<TraceElement> {
        let id = self.declaration_of(symbol)?;
        let own_doc = |id: DeclarationId| {
            self.documentation(id)
                .iter()
                .find(|doc| doc.form == AnnotationForm::Documentation)
                .map(|doc| doc.text)
        };
        let documentation =
            own_doc(id).or_else(|| self.trace_generals(id).0.into_iter().find_map(own_doc));
        let mut owners = Vec::new();
        let mut owner = self.storage.declaration(id)?.owner;
        while let Some(current) = owner {
            owners.extend(self.effective_name(current).map(Into::into));
            owner = self.storage.declaration(current)?.owner;
        }
        owners.reverse();
        Some(TraceElement {
            identity: symbol,
            kind: element_kind(self.kind_of(id)?),
            name: self.effective_name(id).map(Into::into),
            short_name: self.effective_short_name(id).map(Into::into),
            types: self
                .settled_targets(id, &[ReferenceKind::FeatureTyping])
                .into_iter()
                .filter_map(|definition| self.effective_name(definition).map(Into::into))
                .collect(),
            documentation,
            owners: owners.into_boxed_slice(),
            location: self.source_location(id)?,
        })
    }
}
