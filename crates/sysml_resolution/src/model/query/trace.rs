//! The traceability neighbourhood of one element: see [`crate::trace_query`].
//!
//! [`TraceIndex`] reads every authored trace statement of a publication once, in one pass over its
//! declarations. A query then looks at the statements of one element and of what it specializes,
//! so its cost follows the element's degree and not the size of the model.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

use source_identity::SourceRole;
use sysml_contract::ElementKind;

use super::ends::ConnectorEndSource;
use super::{connector_kind, leaf_ranges_containing};
use crate::connection_query::ConnectorKind;
use crate::lower::facts::{MetadataAnnotationForm, TransitionFeatureRole};
use crate::model::element_kind::element_kind;
use crate::model::resolver::SemanticModel;
use crate::model::span::document_range;
use crate::model::{
    AuthoredReferenceId, DeclarationId, DeclarationKind, DocumentIdx, ReferenceKind, SymbolPathId,
};
use crate::resolve::results::ResolutionStatus;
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
    /// The feature chain by which the statement reaches the target.
    path: Option<Box<str>>,
    /// The chain goes through an inherited feature, so it means the target in one context only:
    /// the `engine` of `Car`, but that of `car`.
    in_context: bool,
    /// The element around the statement that inherits the target: in `part truck : Car { satisfy
    /// r by engine; }` it is `truck`, and the satisfying engine is that of `truck`.
    scope: Option<DeclarationId>,
}

impl End {
    fn element(target: DeclarationId) -> Self {
        Self {
            target: Ok(target),
            path: None,
            in_context: false,
            scope: None,
        }
    }

    /// The path, when it says in which context the target is meant.
    fn context(&self) -> Option<&str> {
        self.path.as_deref().filter(|_| self.in_context)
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
    /// The usages that subset or redefine a usage.
    specializations: BTreeMap<DeclarationId, Vec<DeclarationId>>,
    subclassifiers: BTreeMap<DeclarationId, Vec<DeclarationId>>,
}

/// The kinds of the How neighbours of some elements, kept while one level is answered.
type StatedKinds = BTreeMap<DeclarationId, BTreeSet<TraceKind>>;

/// One step from an element: a statement or a typing, and the end it leads to.
struct Link {
    kind: TraceKind,
    statement: Option<usize>,
    end: End,
    own_path: Option<Box<str>>,
    via: Option<DeclarationId>,
    /// The end is a member that the element inherits, and stands for the element's own.
    member: bool,
}

/// A name as the source writes it: in quotes unless it is a basic name (KerML 8.2.2.3).
fn spelled_name(name: &str) -> std::borrow::Cow<'_, str> {
    let is_basic = name.starts_with(|first: char| first.is_ascii_alphabetic() || first == '_')
        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    if is_basic {
        name.into()
    } else {
        format!("'{}'", name.replace('\\', "\\\\").replace('\'', "\\'")).into()
    }
}

/// The end that means `id` in one context only, unless another one names it without.
fn context_of(ends: &[End], id: DeclarationId) -> Option<&End> {
    let mut own = ends.iter().filter(|end| end.target == Ok(id));
    let end = own.next().filter(|end| end.in_context)?;
    own.all(|end| end.in_context).then_some(end)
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

fn is_definition(kind: ElementKind) -> bool {
    kind.conforms_to(ElementKind::Definition)
}

fn is_namespace(kind: ElementKind) -> bool {
    kind == ElementKind::Namespace || kind.conforms_to(ElementKind::Package)
}

/// The metadata definitions each declaration is annotated with, and the name of each annotation the
/// author wrote as a `#keyword`.
type Keywords = BTreeMap<DeclarationId, Vec<(Option<Box<str>>, Option<DeclarationId>)>>;

fn first_keyword(marks: &[(Option<Box<str>>, Option<DeclarationId>)]) -> Option<Box<str>> {
    marks.iter().find_map(|(name, _)| name.clone())
}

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
                // A definition says what its usages may relate; none of them is related by it.
                if self.trace_kind(identity).is_some_and(is_definition) {
                    continue;
                }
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

    /// The declaration kind a reader means: `:>> brake;` redefines a feature without saying again
    /// what it is.
    fn traced_declaration_kind(&self, id: DeclarationId) -> Option<DeclarationKind> {
        let mut current = id;
        for _ in 0..8 {
            match self.short_redefinition(current) {
                Some(redefined) => current = redefined,
                None => break,
            }
        }
        self.kind_of(current)
    }

    fn trace_kind(&self, id: DeclarationId) -> Option<ElementKind> {
        self.traced_declaration_kind(id).map(element_kind)
    }

    /// The feature that a redefinition without a kind of its own (`:>> brake;`) redefines.
    fn short_redefinition(&self, id: DeclarationId) -> Option<DeclarationId> {
        matches!(
            self.kind_of(id)?,
            DeclarationKind::DefaultReferenceUsage | DeclarationKind::ReferenceUsage
        )
        .then(|| self.settled_targets(id, &[ReferenceKind::Redefinition]))?
        .into_iter()
        .find(|redefined| *redefined != id)
    }

    /// A usage the author gave neither a name nor anything to know it by: the body of an `if`, or
    /// `do action { ... }`. What it contains belongs to the element around it.
    fn is_anonymous(&self, id: DeclarationId) -> bool {
        self.storage
            .declaration(id)
            .is_none_or(|declaration| declaration.name.resolved().is_none())
            && self.trace_reference(id).is_none()
            && self
                .settled_targets(
                    id,
                    &[
                        ReferenceKind::Redefinition,
                        ReferenceKind::Subsetting,
                        ReferenceKind::References,
                        ReferenceKind::FeatureTyping,
                    ],
                )
                .is_empty()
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

    /// The metadata of each declaration, with the definition each annotation names.
    fn trace_keywords(&self) -> Keywords {
        let mut keywords = BTreeMap::<_, Vec<_>>::new();
        for record in self.storage.metadata_annotations.iter() {
            if !self.is_traced(record.annotation) {
                continue;
            }
            for (reference, authored) in
                self.authored_references(record.annotation, &[ReferenceKind::MetadataAnnotation])
            {
                let name = (record.form == MetadataAnnotationForm::PrefixKeyword)
                    .then(|| self.path_segments(authored.path).last().copied())
                    .flatten()
                    .map(Into::into);
                keywords
                    .entry(record.annotated_element)
                    .or_default()
                    .push((name, self.settled_target(reference)));
            }
        }
        keywords
    }

    fn index_typing(&self, id: DeclarationId, index: &mut TraceIndex) {
        let Some(kind) = self.trace_kind(id) else {
            return;
        };
        if is_definition(kind) {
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
        for general in self.settled_targets(
            id,
            &[ReferenceKind::Subsetting, ReferenceKind::Redefinition],
        ) {
            if general != id && self.is_traced(general) {
                let general = self.trace_subject(general);
                if general != self.trace_subject(id) {
                    index.specializations.entry(general).or_default().push(id);
                }
            }
        }
    }

    // ------------------------------------------------------------------------------------------
    // Statements
    // ------------------------------------------------------------------------------------------

    fn path_segments(&self, path: SymbolPathId) -> Vec<&str> {
        let Some((segments, _)) = self.storage.paths.get(path) else {
            return Vec::new();
        };
        segments
            .iter()
            .map(|segment| self.storage.symbol(*segment).unwrap_or_default())
            .collect()
    }

    /// What an authored reference leads to: the element, or its spelling when it did not settle.
    fn trace_end(&self, reference: AuthoredReferenceId) -> End {
        let Some(authored) = self.storage.references.get(reference.index()) else {
            return End {
                target: Err("".into()),
                path: None,
                in_context: false,
                scope: None,
            };
        };
        // `a::b.c` as authored: a `.` ends each chaining feature, and `::` qualifies within one.
        // `chain` leaves out the qualifiers, which say where a feature is and not in what context.
        let ends_hop = |index: usize| {
            u32::try_from(index).is_ok_and(|index| authored.chaining_feature_ends.contains(&index))
        };
        let mut spelled = String::new();
        let mut chain = Vec::new();
        for (index, segment) in self.path_segments(authored.path).into_iter().enumerate() {
            let segment = spelled_name(segment);
            if index > 0 {
                spelled += if ends_hop(index - 1) { "." } else { "::" };
            }
            spelled += &segment;
            if ends_hop(index) {
                chain.push(segment);
            }
        }
        let dotted = authored.chaining_feature_ends.len() > 1;
        // A chain whose interior hop failed has no settled end either.
        let hops = self
            .resolution
            .member_access_paths
            .get(&reference)
            .filter(|_| dotted);
        let whole = hops.is_none_or(|hops| {
            hops.iter()
                .all(|hop| matches!(hop, ResolutionStatus::Resolved(_)))
        });
        // `station.pump` is the only pump of `station` when `station` itself declares it.
        let owns = |holder: &ResolutionStatus, member: &ResolutionStatus| match (holder, member) {
            (ResolutionStatus::Resolved(holder), ResolutionStatus::Resolved(member)) => self
                .storage
                .declaration(*member)
                .and_then(|member| member.owner)
                .is_some_and(|owner| owner == *holder || owner == self.trace_subject(*holder)),
            _ => false,
        };
        let in_context =
            hops.is_some_and(|hops| hops.windows(2).any(|pair| !owns(&pair[0], &pair[1])));
        match self.settled_target(reference).filter(|_| whole) {
            Some(target) => End {
                target: Ok(self.trace_subject(target)),
                path: dotted.then(|| chain.join(".").into()),
                in_context,
                scope: None,
            },
            None => End {
                target: Err(spelled.into()),
                path: None,
                in_context: false,
                scope: None,
            },
        }
    }

    /// The end of a statement written apart from what it relates. A name that the usage around the
    /// statement inherits means the usage's own feature.
    fn placed_end(&self, statement: DeclarationId, reference: AuthoredReferenceId) -> End {
        let mut end = self.trace_end(reference);
        let Some(scope) = end
            .target
            .is_ok()
            .then(|| self.inheriting_scope(statement, reference))
            .flatten()
        else {
            return end;
        };
        let chain = end.path.take().or_else(|| {
            self.storage
                .references
                .get(reference.index())
                .and_then(|authored| {
                    self.path_segments(authored.path)
                        .last()
                        .map(|name| spelled_name(name).into())
                })
        });
        // A longer chain means a feature of the inherited one, which nothing else inherits so.
        let dotted = self
            .storage
            .references
            .get(reference.index())
            .is_some_and(|authored| authored.chaining_feature_ends.len() > 1);
        end.scope = (!dotted).then_some(scope);
        end.in_context = true;
        end.path = chain.map(|chain| self.member_path(scope, &chain).unwrap_or(chain));
        end
    }

    /// `member` of `owner`, as the author would name it from outside.
    fn member_path(&self, owner: DeclarationId, member: &str) -> Option<Box<str>> {
        let name = spelled_name(self.effective_name(owner)?);
        let separator = match self.trace_kind(owner).is_some_and(is_definition) {
            true => "::",
            false => ".",
        };
        Some(format!("{name}{separator}{member}").into())
    }

    /// The nearest element around `statement` that inherits the feature `reference` starts at,
    /// when no nearer one declares it and the author did not qualify it.
    fn inheriting_scope(
        &self,
        statement: DeclarationId,
        reference: AuthoredReferenceId,
    ) -> Option<DeclarationId> {
        let authored = self.storage.references.get(reference.index())?;
        let feature = match &*authored.chaining_feature_ends {
            [] | [0] if self.path_segments(authored.path).len() == 1 => {
                self.settled_target(reference)?
            }
            [0, ..] => match self
                .resolution
                .member_access_paths
                .get(&reference)?
                .first()?
            {
                ResolutionStatus::Resolved(feature) => *feature,
                _ => return None,
            },
            _ => return None,
        };
        let holder = self.storage.declaration(feature)?.owner?;
        if is_namespace(element_kind(self.kind_of(holder)?)) {
            return None;
        }
        let mut current = self.storage.declaration(statement)?.owner;
        while let Some(scope) = current {
            if scope == holder || is_namespace(element_kind(self.kind_of(scope)?)) {
                return None;
            }
            if self.trace_generals(scope).contains(&holder) {
                return Some(scope);
            }
            current = self.storage.declaration(scope)?.owner;
        }
        None
    }

    /// Whether `scope`, or an element that specializes it, contains `id`.
    fn is_within(&self, id: DeclarationId, scope: DeclarationId) -> bool {
        let owner = |id| self.storage.declaration(id).and_then(|value| value.owner);
        std::iter::successors(owner(id), |current| owner(*current))
            .any(|current| current == scope || self.trace_generals(current).contains(&scope))
    }

    /// The element a reader means by `id`: `perform a;` declares a usage that stands for `a`, and
    /// so do the reference forms of `exhibit`, `frame`, `verify` and `satisfy`.
    fn trace_subject(&self, id: DeclarationId) -> DeclarationId {
        let mut current = id;
        for _ in 0..8 {
            let next = match self.trace_reference(current) {
                Some(reference) => self.settled_target(reference),
                None => self.redefined_reference(current),
            };
            match next {
                Some(next) if next != current => current = next,
                _ => break,
            }
        }
        current
    }

    /// `:>> brake;` and `perform action :>> brake;` of a `perform brake;` still stand for `brake`.
    fn redefined_reference(&self, id: DeclarationId) -> Option<DeclarationId> {
        use DeclarationKind as K;
        let declaration = self.storage.declaration(id)?;
        let relates = match self.kind_of(id)? {
            K::DefaultReferenceUsage | K::ReferenceUsage => {
                return self
                    .short_redefinition(id)
                    .filter(|redefined| self.trace_reference(*redefined).is_some());
            }
            K::PerformActionUsage | K::ExhibitStateUsage | K::Frame => true,
            K::UseCaseUsage => self
                .storage
                .declaration_facts(id)
                .is_some_and(|facts| facts.is_included_use_case),
            _ => false,
        };
        if !relates || declaration.name.resolved().is_some() {
            return None;
        }
        self.settled_targets(id, &[ReferenceKind::Redefinition])
            .into_iter()
            .find(|redefined| {
                *redefined != id
                    && (self.trace_reference(*redefined).is_some()
                        // The name may settle to the state itself and not to the inherited
                        // `exhibit` that shows it.
                        || !declaration.owner.is_some_and(|owner| {
                            let holder = self.storage.declaration(*redefined);
                            holder
                                .and_then(|holder| holder.owner)
                                .is_some_and(|holder| self.trace_generals(owner).contains(&holder))
                        }))
            })
    }

    /// The reference by which a relationship usage names the element it stands for, if it does not
    /// declare one itself.
    fn trace_reference(&self, id: DeclarationId) -> Option<AuthoredReferenceId> {
        use DeclarationKind as K;
        let facts = self.storage.declaration_facts(id);
        let mut source = id;
        let kinds: &[ReferenceKind] = match self.kind_of(id)? {
            K::UseCaseUsage if facts.is_some_and(|facts| facts.is_included_use_case) => {
                &[ReferenceKind::References]
            }
            // The transition holds the reference of `do a`.
            K::ActionUsage
                if facts.is_some_and(|facts| {
                    facts.transition_feature_role == Some(TransitionFeatureRole::Effect)
                }) =>
            {
                source = self.storage.declaration(id)?.owner?;
                &[ReferenceKind::TransitionEffect]
            }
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
        self.authored_references(source, kinds)
            .first()
            .map(|(reference, _)| *reference)
    }

    fn subject_end(&self, id: DeclarationId) -> End {
        self.trace_reference(id).map_or_else(
            || End::element(self.trace_subject(id)),
            |reference| self.trace_end(reference),
        )
    }

    /// The element a member belongs to, past what only groups its members: a transition, the
    /// objective of a case, and the body of an `if` or a loop.
    fn trace_owner(&self, id: DeclarationId) -> Option<(End, ElementKind)> {
        let mut owner = self.storage.declaration(id)?.owner?;
        loop {
            let kind = self.kind_of(owner)?;
            let groups = matches!(
                kind,
                DeclarationKind::Transition | DeclarationKind::ObjectiveRequirement
            ) || (is_behavior(element_kind(kind))
                && !is_definition(element_kind(kind))
                && self.is_anonymous(owner));
            if !groups {
                break;
            }
            owner = self.storage.declaration(owner)?.owner?;
        }
        let subject = self.trace_subject(owner);
        let kind = self.trace_kind(subject)?;
        if is_namespace(kind) {
            return None;
        }
        let mut end = End::element(subject);
        if subject != owner {
            // The body of `exhibit running { ... }` adds to `running` in this place only.
            end.in_context = true;
            end.path = self
                .storage
                .declaration(owner)?
                .owner
                .zip(self.effective_name(subject))
                .and_then(|(place, name)| self.member_path(place, &spelled_name(name)));
        }
        Some((end, kind))
    }

    /// Whether `id` is the named branch of an `if` or the named body of a loop.
    fn is_branch(&self, id: DeclarationId) -> bool {
        self.effective_membership_role(id) == Some(MembershipRole::Parameter)
            && self
                .storage
                .declaration(id)
                .and_then(|declaration| self.kind_of(declaration.owner?))
                .map(element_kind)
                .is_some_and(|kind| {
                    kind.conforms_to(ElementKind::IfActionUsage)
                        || kind.conforms_to(ElementKind::WhileLoopActionUsage)
                        || kind.conforms_to(ElementKind::ForLoopActionUsage)
                })
    }

    /// Whether the objective of a case owns `id`: the case stands for its objective.
    fn is_in_objective(&self, id: DeclarationId) -> bool {
        self.storage
            .declaration(id)
            .and_then(|declaration| self.kind_of(declaration.owner?))
            == Some(DeclarationKind::ObjectiveRequirement)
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
        let (Some(kind), Some(location)) =
            (self.traced_declaration_kind(id), self.source_location(id))
        else {
            return;
        };
        let references = |kinds: &[ReferenceKind]| {
            self.authored_references(id, kinds)
                .into_iter()
                .map(|(reference, _)| self.placed_end(id, reference))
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
                if self.is_anonymous(id) && self.short_redefinition(id).is_none() {
                    return;
                }
                let Some((owner, owner_kind)) = self.trace_owner(id) else {
                    return;
                };
                let trace = if kind == K::ExhibitStateUsage {
                    TraceKind::Exhibit
                } else {
                    TraceKind::Perform
                };
                let (owner, performed) = (vec![owner], vec![self.subject_end(id)]);
                if is_behavior(owner_kind) {
                    push(TraceKind::Call, performed, owner, Member::OfUpper, None);
                } else {
                    push(trace, owner, performed, Member::OfLower, None);
                }
            }
            K::ActionUsage if self.trace_reference(id).is_some() => {
                if let Some((owner, _)) = self.trace_owner(id) {
                    let performed = vec![self.subject_end(id)];
                    let owner = vec![owner];
                    push(TraceKind::Call, performed, owner, Member::OfUpper, None);
                }
            }
            K::ActionUsage | K::StateUsage | K::AcceptActionUsage | K::SendActionUsage => {
                if self.is_anonymous(id)
                    || !matches!(
                        self.effective_membership_role(id),
                        None | Some(MembershipRole::StateSubaction(_) | MembershipRole::Variant)
                    ) && !self.is_branch(id)
                {
                    return;
                }
                let Some((owner, owner_kind)) = self.trace_owner(id) else {
                    return;
                };
                let (owner, own) = (vec![owner], vec![End::element(id)]);
                if is_behavior(owner_kind) {
                    push(TraceKind::Step, own, owner, Member::OfUpper, None);
                } else if is_state(element_kind(kind)) {
                    push(TraceKind::Exhibit, owner, own, Member::OfLower, None);
                } else {
                    push(TraceKind::Perform, owner, own, Member::OfLower, None);
                }
            }
            K::CalcUsage
            | K::CaseUsage
            | K::AnalysisCaseUsage
            | K::VerificationCaseUsage
            | K::UseCaseUsage
                if !self
                    .storage
                    .declaration_facts(id)
                    .is_some_and(|facts| facts.is_included_use_case) =>
            {
                if self.is_anonymous(id) || self.effective_membership_role(id).is_some() {
                    return;
                }
                if let Some((owner, _)) = self
                    .trace_owner(id)
                    .filter(|(_, owner)| is_behavior(*owner))
                {
                    let (owner, own) = (vec![owner], vec![End::element(id)]);
                    push(TraceKind::Step, own, owner, Member::OfUpper, None);
                }
            }
            // A view satisfies the viewpoints it owns (SysML 7.26.3).
            K::ViewpointUsage => {
                let owner = self.trace_owner(id).filter(|(_, owner)| {
                    owner.conforms_to(ElementKind::ViewUsage)
                        || owner.conforms_to(ElementKind::ViewDefinition)
                });
                if let Some((owner, _)) = owner {
                    let (owner, own) = (vec![owner], vec![End::element(id)]);
                    push(TraceKind::Satisfy, owner, own, Member::OfLower, None);
                }
            }
            K::Allocate | K::AllocationDefinition => {
                // A named end (`allocate (x ::> a, y ::> b)`) holds the reference itself; another
                // `allocate` in the body has ends of its own.
                let wired = |kind| {
                    std::iter::once(id)
                        .chain(
                            self.child_declarations(id)
                                .iter()
                                .copied()
                                .filter(|child| self.is_connector_end(*child)),
                        )
                        .flat_map(|source| self.authored_references(source, &[kind]))
                        .map(|(reference, _)| self.placed_end(id, reference))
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
                    first_keyword(marks),
                );
            }
            K::Satisfy => {
                let lower = match references(&[
                    ReferenceKind::SatisfyTarget,
                    ReferenceKind::MemberAccessOperand,
                ]) {
                    // Without `by`, the containing definition or usage satisfies (SysML 7.21.4).
                    ends if ends.is_empty() => match self.trace_owner(id) {
                        Some((owner, _)) => vec![owner],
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
                let upper = vec![self.trace_reference(id).map_or_else(
                    || self.subject_end(id),
                    |reference| self.placed_end(id, reference),
                )];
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
                        vec![owner],
                        vec![self.subject_end(id)],
                        Member::OfLower,
                        None,
                    );
                }
            }
            K::RequirementUsage | K::ConcernUsage | K::RequireConstraintUsage => {
                let Some((owner, _)) = self.trace_owner(id).filter(|(_, owner_kind)| {
                    is_requirement(*owner_kind) || self.is_in_objective(id)
                }) else {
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
                        vec![owner],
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
                    let (owner, own) = (vec![owner], vec![self.subject_end(id)]);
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
                    let declared = self.trace_end_roles(id);
                    for (position, (role, end)) in
                        self.trace_connector_ends(id).into_iter().enumerate()
                    {
                        // The n-th end redefines the n-th end of the definition (SysML 7.13.2).
                        let roles = role.into_iter().chain(declared.get(position).copied());
                        let is =
                            |general| roles.clone().any(|role| self.specializes(role, general));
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
                            first_keyword(marks),
                        );
                        return;
                    }
                    peers.extend(original);
                    peers.extend(derived);
                } else if first_keyword(marks).is_some() {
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
                        first_keyword(marks),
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
                ConnectorEndSource::Bare(reference) => Some((None, self.placed_end(id, reference))),
                ConnectorEndSource::Declared {
                    declaration,
                    reference: Some(reference),
                } => Some((Some(declaration), self.placed_end(id, reference))),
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

    /// The ends that the definition of a connector declares, in order.
    fn trace_end_roles(&self, id: DeclarationId) -> Vec<DeclarationId> {
        self.trace_definitions(id)
            .into_iter()
            .map(|definition| {
                self.child_declarations(definition)
                    .iter()
                    .copied()
                    .filter(|member| self.is_connector_end(*member))
                    .collect::<Vec<_>>()
            })
            .find(|ends| !ends.is_empty())
            .unwrap_or_default()
    }

    // ------------------------------------------------------------------------------------------
    // Neighbours
    // ------------------------------------------------------------------------------------------

    /// What `id` specializes in the model, nearest first.
    fn trace_generals(&self, id: DeclarationId) -> Vec<DeclarationId> {
        let mut seen = BTreeSet::from([id]);
        let mut generals = Vec::new();
        let mut pending = VecDeque::from([id]);
        while let Some(current) = pending.pop_front() {
            for general in self.types.ordered_generals(current) {
                if self.is_traced(*general) && seen.insert(*general) {
                    generals.push(*general);
                    pending.push_back(*general);
                }
            }
        }
        generals
    }

    /// The members that `id` and its `generals` redefine.
    fn trace_redefined(
        &self,
        id: DeclarationId,
        generals: &[DeclarationId],
    ) -> BTreeSet<DeclarationId> {
        std::iter::once(id)
            .chain(generals.iter().copied())
            .flat_map(|current| self.child_declarations(current).iter().copied())
            .flat_map(|member| self.settled_targets(member, &[ReferenceKind::Redefinition]))
            .collect()
    }

    /// Whether the member that `statement` is belongs to the `redefined` ones. The name of an
    /// inherited `include brew;` may settle to `brew` itself.
    fn is_redefined(&self, statement: &Statement, redefined: &BTreeSet<DeclarationId>) -> bool {
        match statement.identity {
            Some(id) => {
                redefined.contains(&id)
                    || (self.trace_reference(id).is_some()
                        && redefined.contains(&self.trace_subject(id)))
            }
            None => {
                let named = match statement.member {
                    Member::OfUpper => &statement.lower,
                    Member::OfLower | Member::Apart => &statement.upper,
                };
                named
                    .iter()
                    .any(|end| end.target.as_ref().is_ok_and(|id| redefined.contains(id)))
            }
        }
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
        let generals = self.trace_generals(id);
        let redefined = self.trace_redefined(id, &generals);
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
                        !self.is_redefined(statement, &redefined)
                    }
                    // What holds of a general element holds of the ones that specialize it.
                    (TraceSide::Why, Member::Apart) => true,
                    // Whoever realizes another usage does not realize this one; whoever realizes
                    // the definition does.
                    (TraceSide::How, Member::OfLower | Member::Apart) => {
                        definitions.contains(&source)
                    }
                };
                let context = match side {
                    TraceSide::Why => context_of(&statement.lower, source),
                    TraceSide::How => context_of(&statement.upper, source),
                };
                if via.is_some() && !(inherited && self.is_context_shared(id, context)) {
                    continue;
                }
                let own_path = match via {
                    None => context.and_then(End::context),
                    Some(_) => None,
                };
                let member =
                    via.is_some() && side == TraceSide::How && statement.member == Member::OfUpper;
                let ends = match side {
                    TraceSide::Why => &statement.upper,
                    TraceSide::How => &statement.lower,
                };
                for end in ends {
                    // `allocate a to a` is a loop to show; what a general element says of its
                    // specializations is not.
                    let mut push = |end: End, via: Option<DeclarationId>| {
                        if end.target != Ok(id) || via.is_none() {
                            links.push(Link {
                                kind: statement.kind,
                                statement: Some(*position),
                                end,
                                own_path: own_path.map(Into::into),
                                via,
                                member,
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
                        // The usage may redefine the member that states it.
                        if statement.member == Member::OfLower
                            && self.is_redefined(
                                statement,
                                &self.trace_redefined(usage, &self.trace_generals(usage)),
                            )
                        {
                            continue;
                        }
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
                    own_path: None,
                    via: (definition != id).then_some(definition),
                    member: false,
                });
            }
            for usage in index.specializations.get(&id).into_iter().flatten() {
                links.push(Link {
                    kind: TraceKind::Specialization,
                    statement: None,
                    end: End::element(*usage),
                    own_path: None,
                    via: None,
                    member: false,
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

    /// Whether what a statement says of a general element in `context` holds of `id` too.
    fn is_context_shared(&self, id: DeclarationId, context: Option<&End>) -> bool {
        context.is_none_or(|end| end.scope.is_some_and(|scope| self.is_within(id, scope)))
    }

    /// Whether something states `wanted` of a requirement that contains `id`, at any depth.
    /// `stated` keeps what each container has, for the next of its members.
    fn container_has(
        &self,
        index: &TraceIndex,
        id: DeclarationId,
        wanted: TraceKind,
        stated: &mut StatedKinds,
    ) -> bool {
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
                        .stated_kinds(index, *container, stated)
                        .contains(&wanted)
                    {
                        return true;
                    }
                    pending.push(*container);
                }
            }
        }
        false
    }

    fn stated_kinds<'a>(
        &self,
        index: &TraceIndex,
        id: DeclarationId,
        stated: &'a mut StatedKinds,
    ) -> &'a BTreeSet<TraceKind> {
        stated.entry(id).or_insert_with(|| {
            let links = self.trace_links(index, id, TraceSide::How);
            links.iter().map(|link| link.kind).collect()
        })
    }

    fn trace_gaps(
        &self,
        index: &TraceIndex,
        id: DeclarationId,
        side: TraceSide,
        links: &[Link],
        stated: &mut StatedKinds,
    ) -> Box<[TraceGap]> {
        let Some(kind) = self.trace_kind(id) else {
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
        let refined = links.iter().any(|link| {
            link.kind == TraceKind::Refinement
                && link
                    .end
                    .target
                    .as_ref()
                    .is_ok_and(|target| self.trace_kind(*target).is_some_and(is_requirement))
        });
        // What a requirement is broken into is satisfied and verified there.
        if !states_a_requirement
            || has(TraceKind::Derivation)
            || has(TraceKind::Subrequirement)
            || has(TraceKind::Usage)
            || has(TraceKind::Specialization)
            || refined
        {
            return Box::default();
        }
        [
            (TraceKind::Satisfy, TraceGap::NotSatisfied),
            (TraceKind::Verification, TraceGap::NotVerified),
        ]
        .into_iter()
        // Satisfying a requirement satisfies its members (SysML 7.21.1), and so does verifying it.
        .filter(|(wanted, _)| !has(*wanted) && !self.container_has(index, id, *wanted, stated))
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
        id: DeclarationId,
        side: TraceSide,
        link: &Link,
        stated: &mut StatedKinds,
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
        let context = link.end.context().map(Into::into).or_else(|| {
            let member = link.end.target.as_ref().ok().filter(|_| link.member)?;
            self.member_path(id, &spelled_name(self.effective_name(*member)?))
        });
        let (continues, gaps) = match link.end.target {
            Ok(target) => {
                let mut links = self.trace_links(index, target, side);
                if let Some(context) = &context {
                    links.retain(|link| {
                        link.kind != TraceKind::Specialization
                            && link.own_path.as_ref().is_none_or(|path| path == context)
                    });
                }
                let mut gaps = self.trace_gaps(index, target, side, &links, stated);
                // What satisfies or verifies the element does so for the members it inherits.
                if link.member && !gaps.is_empty() {
                    let mut has = |wanted| {
                        let kinds = self.stated_kinds(index, id, stated);
                        kinds.contains(&wanted) || self.container_has(index, id, wanted, stated)
                    };
                    let covered = [
                        (TraceGap::NotSatisfied, has(TraceKind::Satisfy)),
                        (TraceGap::NotVerified, has(TraceKind::Verification)),
                    ];
                    gaps = gaps
                        .iter()
                        .copied()
                        .filter(|gap| !covered.contains(&(*gap, true)))
                        .collect();
                }
                (!links.is_empty(), gaps)
            }
            Err(_) => (false, Box::default()),
        };
        Some(TraceNeighbour {
            relation,
            target: self.trace_target(&link.end)?,
            path: link.end.path.clone(),
            own_path: link.own_path.clone(),
            context,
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
        let mut stated = StatedKinds::new();
        let (mut links, gaps) = match self.relation_only(index, id) {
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
                        own_path: None,
                        via: None,
                        member: false,
                    })
                    .collect::<Vec<_>>();
                (links, Box::default())
            }
            None => {
                let links = self.trace_links(index, id, side);
                let gaps = self.trace_gaps(index, id, side, &links, &mut stated);
                (links, gaps)
            }
        };
        // A relationship may be traced too: an action may satisfy the decision on a conflict.
        if self.relation_only(index, id).is_some() {
            let own = self.trace_links(index, id, side).into_iter();
            links.extend(own.filter(|link| link.statement.is_some() && link.via.is_none()));
        }
        self.resolved_outcome(TraceLevel {
            neighbours: links
                .iter()
                .filter_map(|link| self.trace_neighbour(index, id, side, link, &mut stated))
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
        let mut push = |statement: &Statement,
                        end: &End,
                        role,
                        own_path: Option<&str>,
                        via: Option<DeclarationId>| {
            laterals.extend(self.trace_target(end).map(|target| TraceLateral {
                relation: self.trace_relation(statement),
                target,
                path: end.path.clone(),
                own_path: own_path.map(Into::into),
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
                for end in &statement.lower {
                    push(statement, end, TraceLateralRole::Client, None, None);
                }
                for end in &statement.upper {
                    push(statement, end, supplier(statement), None, None);
                }
            }
        }
        let mut seen = BTreeSet::new();
        let generals = match self.relation_only(index, id) {
            Some(_) => Vec::new(),
            None => self.trace_generals(id),
        };
        for source in std::iter::once(id).chain(generals) {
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
                let context = context_of(&statement.lower, source)
                    .or_else(|| context_of(&statement.upper, source));
                if via.is_some() && !self.is_context_shared(id, context) {
                    continue;
                }
                let own_path = match via {
                    None => context.and_then(End::context),
                    Some(_) => None,
                };
                if depends || statement.kind == TraceKind::Connection {
                    for end in statement.upper.iter().filter(|end| !is_source(end)) {
                        push(statement, end, supplier(statement), own_path, via);
                    }
                }
                if supplies {
                    for end in statement.lower.iter().filter(|end| !is_source(end)) {
                        push(statement, end, TraceLateralRole::Client, own_path, via);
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
        let named = self
            .redefinition_at(document, position)
            .or_else(|| self.chain_hop_at(document, position))
            .or_else(|| self.referenced_at(document, position))
            .or_else(|| match self.target_at(document, position).answer {
                QueryAnswer::Resolved(target) => self.declaration_of(target.symbol),
                _ => None,
            })
            .map(|id| self.aliased(id))
            .filter(|id| match self.kind_of(*id) {
                // An objective stands for its case, which is what verifies.
                Some(DeclarationKind::ObjectiveRequirement) => false,
                // `#derivation` names its metadata definition and means the marked statement.
                Some(DeclarationKind::MetadataDefinition) => {
                    self.declaration_identifier_at(*id, document, position)
                }
                _ => self.is_traced(*id) || self.declaration_identifier_at(*id, document, position),
            });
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

    /// The element an alias is another name for.
    fn aliased(&self, id: DeclarationId) -> DeclarationId {
        if self.kind_of(id) != Some(DeclarationKind::Alias) {
            return id;
        }
        self.settled_targets(id, &[ReferenceKind::AliasBinding])
            .first()
            .copied()
            .unwrap_or(id)
    }

    /// The declaration that a redefinition names at `position`: in `requirement :>> low;` the name
    /// is that of the new element, which has no other.
    fn redefinition_at(&self, document: &str, position: TextPosition) -> Option<DeclarationId> {
        let document = self.documents.document(&self.storage, document)?;
        let id = self
            .documents
            .positions(document)?
            .spans
            .innermost_containing(position)?;
        if self.storage.declaration(id)?.name.resolved().is_some() || self.is_connector_end(id) {
            return None;
        }
        let (_, reference) = *self
            .authored_references(id, &[ReferenceKind::Redefinition])
            .first()?;
        let range = document_range(&self.storage, document, &reference.span).ok()?;
        super::range_contains(range, position).then_some(id)
    }

    /// What the references written at `position` mean. `do brake` of a transition is a reference to
    /// `brake` and to the action that performs it, which stands for it.
    fn referenced_at(&self, document: &str, position: TextPosition) -> Option<DeclarationId> {
        let document = self.documents.document(&self.storage, document)?;
        let positions = self.documents.positions(document)?;
        let mut meant = leaf_ranges_containing(&positions.references, position)
            .filter_map(|reference| self.settled_target(reference))
            .map(|target| (self.trace_subject(target), target))
            .collect::<Vec<_>>();
        meant.dedup_by_key(|(subject, _)| *subject);
        match meant.as_slice() {
            [(_, target)] => Some(*target),
            _ => None,
        }
    }

    /// The feature that the name at `position` means within a feature chain: `car` in `car.engine`.
    /// The publication holds no text, so the names are found by their
    /// lengths, and only when the chain is written without spaces or comments.
    fn chain_hop_at(&self, document: &str, position: TextPosition) -> Option<DeclarationId> {
        let document = self.documents.document(&self.storage, document)?;
        let positions = self.documents.positions(document)?;
        leaf_ranges_containing(&positions.references, position).find_map(|id| {
            let reference = self.storage.references.get(id.index())?;
            let hops = self.resolution.member_access_paths.get(&id)?;
            let range = document_range(&self.storage, document, &reference.span).ok()?;
            let segments = self.path_segments(reference.path);
            let mut found = None;
            let mut character = range.start.character;
            for (index, segment) in segments.iter().enumerate() {
                character += u32::try_from(spelled_name(segment).encode_utf16().count()).ok()?;
                if found.is_none() && position.character <= character {
                    found = Some(index);
                }
                if index + 1 < segments.len() {
                    let ends_hop = reference
                        .chaining_feature_ends
                        .contains(&u32::try_from(index).ok()?);
                    character += if ends_hop { 1 } else { 2 };
                }
            }
            if range.start.line != range.end.line
                || character != range.end.character
                || hops.len() != segments.len()
            {
                return None;
            }
            // `hops` has one entry for each segment, and a qualifier means what it qualifies.
            let found = u32::try_from(found?).ok()?;
            let feature = reference
                .chaining_feature_ends
                .iter()
                .find(|end| **end >= found)?;
            match hops.get(usize::try_from(*feature).ok()?)? {
                ResolutionStatus::Resolved(target) => Some(*target),
                _ => None,
            }
        })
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
            own_doc(id).or_else(|| self.trace_generals(id).into_iter().find_map(own_doc));
        let mut owners = Vec::new();
        let mut owner = self.storage.declaration(id)?.owner;
        while let Some(current) = owner {
            owners.extend(self.effective_name(current).map(Into::into));
            owner = self.storage.declaration(current)?.owner;
        }
        owners.reverse();
        Some(TraceElement {
            identity: symbol,
            kind: self.trace_kind(id)?,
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
