//! Which of the occurrences a view draws an end of a relationship is.
//!
//! A relationship names its end by a feature, or by a chain of them (`jug.supply`), and a view
//! can draw that feature several times: in every part of the same type. The path tells them apart
//! (SysML 7.6.6), read in the context that the relationship is declared in:
//!
//! - What a usage declares is said of that usage (8.3.6.4 `Usage::nestedUsage`), not of another
//!   usage of the same type. A `bind` in `part wired : Kettle` binds nothing in `prototype`.
//! - In the context of a usage that redefines a feature, the redefining feature replaces it
//!   (7.6.1). So `jug.supply` is, inside `part red : Kettle { part :>> jug { … } }`, the port of
//!   the redefining `jug`, also for a connection that `red` inherits from `Kettle`.

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::rc::Rc;

use super::{
    DiagramEndpointOccurrence, DiagramOccurrenceIdentity, DiagramRelationshipEndpoint,
    DiagramRelationshipKind,
};
use crate::connection_query::ConnectorEndpoint;
use crate::{
    ElementKind, PublishedResolution, QueryAnswer, RelationshipTarget, SpecializationScope,
    SymbolEntry, SymbolId,
};

/// What a relationship means by the feature it names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum EndReading {
    /// The element itself: a relationship between declarations, such as a typing or a redefinition.
    /// A view can draw the element more than once, also in every usage that inherits it. The end is
    /// the one around the relationship, or else the declaration.
    Element,
    /// The feature in the context the relationship is declared in.
    InContext,
    /// As [`Self::InContext`], where a redefining feature replaces the one it redefines: the end
    /// of a usage, which a specializing context inherits.
    Feature,
}

impl EndReading {
    pub(super) fn of(kind: DiagramRelationshipKind) -> Self {
        use DiagramRelationshipKind as R;
        match kind {
            R::NamespaceImport
            | R::MembershipImport
            | R::FilterImport
            | R::FeatureTyping
            | R::TypeFeaturing
            | R::FeatureChaining
            | R::Specialization
            | R::Subsetting
            | R::Redefinition
            | R::CrossSubsetting
            | R::Intersects
            | R::Unioning
            | R::Intersecting
            | R::Differencing
            | R::Disjoining
            | R::Conjugation
            | R::AliasBinding
            | R::MetadataAnnotation
            | R::FilterMetadataTest
            | R::Variant
            | R::ViewExpose
            | R::InvocationCallee
            | R::AcceptPayloadType
            | R::TypeCheckTarget
            | R::MetaCastTarget
            | R::MetadataAccessTarget
            | R::FlowPayloadType => Self::Element,
            // A dependency is no feature, so nothing inherits it.
            R::DependencyClient | R::DependencySupplier => Self::InContext,
            R::ReferenceSubsetting
            | R::ConnectorEnd
            | R::Succession
            | R::EntryActionBinding
            | R::DoActionBinding
            | R::ExitActionBinding
            | R::InitialState
            | R::ExpressionOperand
            | R::TransitionSource
            | R::TransitionTarget
            | R::TransitionTrigger
            | R::TransitionEffect
            | R::SatisfySource
            | R::SatisfyTarget
            | R::AllocateSource
            | R::AllocateTarget
            | R::BindSource
            | R::BindTarget
            | R::IncludeUseCase
            | R::MemberAccessOperand
            | R::ThenTarget
            | R::AcceptVia
            | R::SendTarget
            | R::TerminateTarget
            | R::FlowSource
            | R::FlowTarget
            | R::StakeholderTarget
            | R::PurposeTarget
            | R::VerifyRequirementTarget
            | R::AssignTarget
            | R::PerformParameterTarget => Self::Feature,
        }
    }
}

/// How the exposed elements were named ([`crate::ViewExposedElements::reached_through`]).
pub(super) type ExposureContexts = BTreeMap<SymbolId, Box<[Box<[SymbolId]>]>>;

/// The features that settle which occurrence an end is, for the elements of one view.
pub(super) struct ViewEnds<'a> {
    resolution: &'a PublishedResolution,
    entries: &'a BTreeMap<SymbolId, SymbolEntry>,
    exposed_through: &'a ExposureContexts,
    redefined: RefCell<HashMap<SymbolId, Rc<[SymbolId]>>>,
    generals: RefCell<HashMap<SymbolId, Rc<HashSet<SymbolId>>>>,
}

impl<'a> ViewEnds<'a> {
    pub(super) fn new(
        resolution: &'a PublishedResolution,
        entries: &'a BTreeMap<SymbolId, SymbolEntry>,
        exposed_through: &'a ExposureContexts,
    ) -> Self {
        Self {
            resolution,
            entries,
            exposed_through,
            redefined: RefCell::default(),
            generals: RefCell::default(),
        }
    }

    /// The features that `shown` redefines, directly or through others.
    pub(super) fn redefined(&self, shown: SymbolId) -> Rc<[SymbolId]> {
        self.redefined
            .borrow_mut()
            .entry(shown)
            .or_insert_with(|| self.resolution.model.all_redefined_features(shown).into())
            .clone()
    }

    /// Whether `specific` is `general` or specializes it.
    fn conforms(&self, specific: SymbolId, general: SymbolId) -> bool {
        specific == general
            || self
                .generals
                .borrow_mut()
                .entry(specific)
                .or_insert_with(|| {
                    let generals = self
                        .resolution
                        .all_supertypes(specific, SpecializationScope::AnySpecialization);
                    Rc::new(match generals.answer {
                        QueryAnswer::Resolved(generals) => generals.iter().copied().collect(),
                        _ => HashSet::new(),
                    })
                })
                .contains(&general)
    }

    /// Whether `shown`, drawn on some path, is what a reference to `named` means there.
    fn stands_for(&self, shown: SymbolId, named: SymbolId, reading: EndReading) -> bool {
        shown == named || (reading == EndReading::Feature && self.redefined(shown).contains(&named))
    }

    /// Whether two paths agree from their ends back, as far as the shorter one goes.
    fn ends_agree(&self, shown: &[SymbolId], named: &[SymbolId], reading: EndReading) -> bool {
        shown
            .iter()
            .rev()
            .zip(named.iter().rev())
            .all(|(shown, named)| self.stands_for(*shown, *named, reading))
    }

    /// The type that has `feature` as a member of its own: `None` for a member of a package, which
    /// is the same in every context.
    fn declaring_type(&self, feature: SymbolId) -> Option<SymbolId> {
        let owner = self.entries.get(&feature)?.owner?;
        let kind = self.entries.get(&owner)?.kind;
        (!is_package(kind)).then_some(owner)
    }

    /// The nearest element around `relationship` that has `feature`, its own or inherited: the
    /// context in which the relationship names it. `None` when nothing around it has the feature,
    /// so the relationship names it in every context.
    fn context_of(&self, relationship: SymbolId, feature: SymbolId) -> Option<SymbolId> {
        let declaring = self.declaring_type(feature)?;
        let owner = |element: &SymbolId| self.entries.get(element).and_then(|entry| entry.owner);
        std::iter::successors(owner(&relationship), owner)
            .find(|around| self.conforms(*around, declaring))
    }

    /// Whether the occurrence at `shown` is an end that `relationship` names by the path `named`,
    /// as far as the elements around them tell. `shown` may start inside `named`: a view that
    /// exposes `kettle.jug` draws no `kettle`.
    pub(super) fn admits(
        &self,
        relationship: SymbolId,
        shown: &[SymbolId],
        named: &[SymbolId],
        reading: EndReading,
    ) -> bool {
        let (Some(root), Some(first)) = (shown.first(), named.first()) else {
            return false;
        };
        if !self.ends_agree(shown, named, reading) {
            return false;
        }
        let context = self.context_of(relationship, *first);
        if shown.len() > named.len() {
            let around = shown[shown.len() - named.len() - 1];
            return context.is_none_or(|context| self.conforms(around, context));
        }
        // What the view exposes has no context there, so the way it was named has to tell. It rules
        // out only a sibling: the feature that a definition declares is the end itself.
        let related = |around: SymbolId, context: SymbolId| {
            self.conforms(around, context) || self.conforms(context, around)
        };
        let outside = &named[..named.len() - shown.len()];
        let leads_there = |through: &[SymbolId]| {
            let mut through = self.told_by(through).iter().rev();
            outside
                .iter()
                .rev()
                .zip(through.by_ref())
                .all(|(named, around)| related(*around, *named))
                && match (through.next(), context) {
                    (Some(around), Some(context)) => related(*around, context),
                    _ => true,
                }
        };
        match self.exposed_through.get(root) {
            Some(ways) => ways.iter().any(|through| leads_there(through)),
            None if *root == named[outside.len()] => true,
            None => self
                .declaring_type(*root)
                .is_some_and(|declaring| leads_there(&[declaring])),
        }
    }

    /// The part of a way of naming a feature that tells whose it is: the features around it, out to
    /// the definition that declares the first of them. A definition's features belong to every
    /// usage of it, so nothing around the definition tells more, and a package never does:
    /// `Lib::Kettle::jug` and `Kettle::jug` are the same `jug`.
    fn told_by<'t>(&self, through: &'t [SymbolId]) -> &'t [SymbolId] {
        let kind = |element: &SymbolId| self.entries.get(element).map(|entry| entry.kind);
        let namespace = through.iter().rposition(|element| {
            kind(element).is_some_and(|kind| !kind.conforms_to(ElementKind::Feature))
        });
        match namespace {
            Some(index) if kind(&through[index]).is_some_and(is_package) => &through[index + 1..],
            Some(index) => &through[index..],
            None => through,
        }
    }

    /// Whether the occurrence shows the whole of the path that `relationship` names an end by.
    pub(super) fn shows_whole(
        &self,
        relationship: SymbolId,
        occurrence: &DiagramOccurrenceIdentity,
        named: &[SymbolId],
    ) -> bool {
        let (shown, named) = (&occurrence.semantic_path, self.features(named));
        shown.len() >= named.len() && self.admits(relationship, shown, named, EndReading::Feature)
    }

    /// The part of a path that is features, without the packages and definitions that qualify the
    /// first of them (`Lib::car.engine`): they tell where it is declared, not in what context.
    pub(super) fn features<'p>(&self, path: &'p [SymbolId]) -> &'p [SymbolId] {
        let qualifiers = path
            .iter()
            .take(path.len().saturating_sub(1))
            .take_while(|element| {
                self.entries
                    .get(element)
                    .is_some_and(|entry| !entry.kind.conforms_to(ElementKind::Feature))
            })
            .count();
        &path[qualifiers..]
    }

    /// The features a connector end goes through, or `None` where one of them did not settle.
    pub(super) fn path(&self, endpoint: &ConnectorEndpoint) -> Option<Vec<SymbolId>> {
        let hops = endpoint_hops(endpoint);
        let settled = settled(hops);
        (!hops.is_empty() && settled.len() == hops.len()).then(|| self.features(&settled).to_vec())
    }

    /// The features a connector end goes through, as far as they settled.
    pub(super) fn settled_path(&self, endpoint: &ConnectorEndpoint) -> Option<Vec<SymbolId>> {
        let settled = settled(endpoint_hops(endpoint));
        (!settled.is_empty()).then(|| self.features(&settled).to_vec())
    }

    /// Which of `occurrences` the end `named` means, for a relationship drawn at `source`: the one
    /// that its path leads to in the context around the relationship.
    pub(super) fn occurrence_among<'o>(
        &self,
        source: &DiagramOccurrenceIdentity,
        occurrences: impl Iterator<Item = &'o DiagramOccurrenceIdentity>,
        named: &[SymbolId],
        reading: EndReading,
    ) -> DiagramEndpointOccurrence {
        let mut best = Vec::new();
        let mut best_rank = None;
        for occurrence in self.among(source, occurrences, named, reading) {
            let shown = &occurrence.semantic_path;
            // The declaration itself comes before a redefinition of it, and more of the path
            // before less.
            let exact = shown
                .iter()
                .rev()
                .zip(named.iter().rev())
                .take_while(|(shown, named)| shown == named)
                .count();
            let shared = source
                .semantic_path
                .iter()
                .zip(shown.iter())
                .take_while(|(left, right)| left == right)
                .count();
            // Of two occurrences equally close to the source, one that is a member of their common
            // owner is the one the source's scope names.
            let in_scope = shown.len() == shared + 1;
            let rank = Some(match reading {
                EndReading::Element => (exact, usize::from(in_scope), shared),
                _ => (exact, shared, usize::from(in_scope)),
            });
            if rank > best_rank {
                best_rank = rank;
                best.clear();
            }
            if rank == best_rank {
                best.push(occurrence.clone());
            }
        }
        match best.as_slice() {
            [] => DiagramEndpointOccurrence::OutsideProjection,
            [occurrence] => DiagramEndpointOccurrence::Resolved(occurrence.clone()),
            _ => {
                best.sort();
                DiagramEndpointOccurrence::Ambiguous(best.into_boxed_slice())
            }
        }
    }

    /// Whether the occurrence at `shown` is where its element is declared: each element on the path
    /// is a member that the one before it owns, and none is inherited.
    fn is_declaration(&self, shown: &[SymbolId]) -> bool {
        shown.windows(2).all(|pair| {
            self.entries
                .get(&pair[1])
                .is_some_and(|entry| entry.owner == Some(pair[0]))
        })
    }

    /// The occurrences that the end `named` can be, for a relationship drawn at `source`.
    fn among<'o, 's>(
        &'s self,
        source: &'s DiagramOccurrenceIdentity,
        occurrences: impl Iterator<Item = &'o DiagramOccurrenceIdentity> + 's,
        named: &'s [SymbolId],
        reading: EndReading,
    ) -> impl Iterator<Item = &'o DiagramOccurrenceIdentity> + 's
    where
        'o: 's,
    {
        let around = &source.semantic_path[..source.semantic_path.len() - 1];
        // The nearest occurrence around the relationship that has the first feature is where its
        // path starts. What is drawn elsewhere belongs to another occurrence.
        let start = named
            .first()
            .filter(|_| reading != EndReading::Element)
            .and_then(|first| self.declaring_type(*first))
            .and_then(|declaring| {
                around
                    .iter()
                    .rposition(|element| self.conforms(*element, declaring))
            });
        occurrences.filter(move |occurrence| {
            let shown = &occurrence.semantic_path;
            match (reading, start) {
                (EndReading::Element, _) => shown.split_last().is_some_and(|(last, owner)| {
                    named.last() == Some(last)
                        && (around.starts_with(owner) || self.is_declaration(shown))
                }),
                (_, Some(start)) => {
                    shown.len() == start + 1 + named.len()
                        && shown[..=start] == around[..=start]
                        && self.ends_agree(shown, named, reading)
                }
                (_, None) => self.admits(source.semantic_id(), shown, named, reading),
            }
        })
    }

    /// The occurrences a view draws, for the ends of its relationships.
    pub(super) fn drawn<'o>(
        &'o self,
        occurrences: impl IntoIterator<Item = &'o DiagramOccurrenceIdentity>,
    ) -> DrawnEnds<'o, 'a> {
        let mut by_feature = HashMap::<SymbolId, Vec<&DiagramOccurrenceIdentity>>::new();
        for occurrence in occurrences {
            let shown = occurrence.semantic_id();
            by_feature.entry(shown).or_default().push(occurrence);
            for redefined in self.redefined(shown).iter() {
                by_feature.entry(*redefined).or_default().push(occurrence);
            }
        }
        DrawnEnds {
            ends: self,
            by_feature,
        }
    }
}

/// Whether an element of this kind only holds others: what it holds is the same in every context.
fn is_package(kind: ElementKind) -> bool {
    matches!(
        kind,
        ElementKind::Package | ElementKind::LibraryPackage | ElementKind::Namespace
    )
}

/// One outcome for each hop of an end's path.
fn endpoint_hops(endpoint: &ConnectorEndpoint) -> &[RelationshipTarget] {
    match endpoint {
        ConnectorEndpoint::Feature(target) => std::slice::from_ref(target),
        ConnectorEndpoint::FeatureChain { path, .. } => path,
        ConnectorEndpoint::Unconnected => &[],
    }
}

fn settled(hops: &[RelationshipTarget]) -> Vec<SymbolId> {
    hops.iter()
        .map_while(|hop| match hop {
            RelationshipTarget::Resolved(feature) => Some(*feature),
            _ => None,
        })
        .collect()
}

/// The occurrences a view draws, by every feature each of them stands for.
pub(super) struct DrawnEnds<'o, 'a> {
    ends: &'o ViewEnds<'a>,
    by_feature: HashMap<SymbolId, Vec<&'o DiagramOccurrenceIdentity>>,
}

impl<'o> DrawnEnds<'o, '_> {
    /// The occurrences whose element is, or redefines, the feature that `named` ends at.
    fn of_feature<'n>(
        &'n self,
        named: &[SymbolId],
    ) -> impl Iterator<Item = &'o DiagramOccurrenceIdentity> + 'n {
        named
            .last()
            .and_then(|feature| self.by_feature.get(feature))
            .into_iter()
            .flatten()
            .copied()
    }

    /// Whether an occurrence whose path has at least `length` elements is the end `named`.
    pub(super) fn shows(
        &self,
        source: &DiagramOccurrenceIdentity,
        named: &[SymbolId],
        reading: EndReading,
        length: usize,
    ) -> bool {
        self.ends
            .among(source, self.of_feature(named), named, reading)
            .any(|occurrence| occurrence.semantic_path.len() >= length)
    }

    /// The occurrence that the end `named` means, for a relationship drawn at `source`.
    pub(super) fn occurrence(
        &self,
        source: &DiagramOccurrenceIdentity,
        named: &[SymbolId],
        reading: EndReading,
    ) -> DiagramEndpointOccurrence {
        self.ends
            .occurrence_among(source, self.of_feature(named), named, reading)
    }

    /// The occurrence that a connector drawn at `source` connects at `endpoint`.
    pub(super) fn connected(
        &self,
        source: &DiagramOccurrenceIdentity,
        endpoint: &ConnectorEndpoint,
    ) -> Option<DiagramOccurrenceIdentity> {
        match self.occurrence(source, &self.ends.path(endpoint)?, EndReading::Feature) {
            DiagramEndpointOccurrence::Resolved(occurrence) => Some(occurrence),
            _ => None,
        }
    }

    /// As [`Self::occurrence`], for the end that the relationship publishes as `target`.
    pub(super) fn endpoint(
        &self,
        source: &DiagramOccurrenceIdentity,
        target: SymbolId,
        named: &[SymbolId],
        reading: EndReading,
    ) -> DiagramRelationshipEndpoint {
        DiagramRelationshipEndpoint {
            semantic_id: target,
            occurrence: self.occurrence(source, named, reading),
        }
    }

    /// The occurrence that carries the feature `named` ends at when the view does not draw that
    /// feature: for `tank.outlet.fuel`, the `outlet` of `tank`. `None` when nothing on the path is
    /// drawn, or the choice is not unique.
    pub(super) fn carrier(
        &self,
        source: &DiagramOccurrenceIdentity,
        named: &[SymbolId],
        reading: EndReading,
    ) -> Option<DiagramOccurrenceIdentity> {
        let found = (1..named.len())
            .rev()
            .map(|length| self.occurrence(source, &named[..length], reading))
            .find(|found| *found != DiagramEndpointOccurrence::OutsideProjection)?;
        match found {
            DiagramEndpointOccurrence::Resolved(carrier) => Some(carrier),
            _ => None,
        }
    }
}
