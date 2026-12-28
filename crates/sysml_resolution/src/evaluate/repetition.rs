//! How many values a feature chain names: `wheels.mass` is four masses when `wheels : Wheel[4]`.
//!
//! A chained feature has a value for each value of the features before it (KerML 7.3.4.6), so the
//! one expression that gives `mass` its value stands for several equal values. `sum` adds each of
//! them; anything that needs one value has none.

use std::collections::{BTreeMap, BTreeSet};

use crate::lower::facts::MultiplicityBound;
use crate::lower::storage::SemanticModelStorage;
use crate::model::{AuthoredReferenceId, DeclarationId, DeclarationKind, ReferenceKind};
use crate::resolve::results::{ResolutionResults, ResolutionStatus};

/// How many values stand behind one evaluated value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Repetition {
    Times(i64),
    /// The model admits several numbers of values, or does not promise that they are equal.
    Unknown,
}

impl Repetition {
    pub(crate) const ONCE: Self = Self::Times(1);

    pub(crate) fn times(self, other: Self) -> Self {
        match (self, other) {
            (Self::Times(left), Self::Times(right)) => {
                left.checked_mul(right).map_or(Self::Unknown, Self::Times)
            }
            _ => Self::Unknown,
        }
    }
}

/// The settled relationships that decide how many values a feature has.
pub(crate) struct Repetitions {
    /// What each declaration is typed by, specializes, subsets or redefines.
    generals: BTreeMap<DeclarationId, Vec<DeclarationId>>,
    redefined: BTreeMap<DeclarationId, Vec<DeclarationId>>,
    subsetted: BTreeMap<DeclarationId, Vec<DeclarationId>>,
    subsetters: BTreeMap<DeclarationId, Vec<DeclarationId>>,
    typings: BTreeMap<DeclarationId, Vec<DeclarationId>>,
    /// Declarations that own more than a multiplicity.
    owning: BTreeSet<DeclarationId>,
}

impl Repetitions {
    pub(crate) fn new(storage: &SemanticModelStorage, resolution: &ResolutionResults) -> Self {
        let mut this = Self {
            generals: BTreeMap::new(),
            redefined: BTreeMap::new(),
            subsetted: BTreeMap::new(),
            subsetters: BTreeMap::new(),
            typings: BTreeMap::new(),
            owning: BTreeSet::new(),
        };
        for (index, reference) in storage.references.iter().enumerate() {
            if reference.flags.implied {
                continue;
            }
            if !matches!(
                reference.kind,
                ReferenceKind::FeatureTyping
                    | ReferenceKind::Redefinition
                    | ReferenceKind::Subsetting
                    | ReferenceKind::References
                    | ReferenceKind::Subclassification
            ) {
                continue;
            }
            let Some(ResolutionStatus::Resolved(target)) = AuthoredReferenceId::from_index(index)
                .ok()
                .and_then(|id| resolution.outcome(id))
            else {
                continue;
            };
            let source = reference.source;
            this.generals.entry(source).or_default().push(target);
            match reference.kind {
                ReferenceKind::FeatureTyping => {
                    this.typings.entry(source).or_default().push(target);
                }
                ReferenceKind::Redefinition => {
                    this.redefined.entry(source).or_default().push(target);
                }
                ReferenceKind::Subsetting => {
                    this.subsetted.entry(source).or_default().push(target);
                    this.subsetters.entry(target).or_default().push(source);
                }
                _ => {}
            }
        }
        for declaration in storage.declarations.iter() {
            if let Some(owner) = declaration.owner {
                if declaration.kind != DeclarationKind::KermlMultiplicityRange {
                    this.owning.insert(owner);
                }
            }
        }
        this
    }

    /// The elements an expression is read in: its owners, up to the package.
    pub(crate) fn scope_of(
        storage: &SemanticModelStorage,
        declaration: DeclarationId,
    ) -> Vec<DeclarationId> {
        owners(storage, declaration)
            .take_while(|(_, is_namespace)| !is_namespace)
            .map(|(id, _)| id)
            .collect()
    }

    /// How many values an operand's last feature has, counting only the features before it: its own
    /// value is what the expression reads.
    pub(crate) fn of_operand(
        &self,
        storage: &SemanticModelStorage,
        resolution: &ResolutionResults,
        scope: &[DeclarationId],
        reference: AuthoredReferenceId,
    ) -> Repetition {
        let (Some(path), Some(authored)) = (
            resolution.member_access_paths.get(&reference),
            storage.references.get(reference.index()),
        ) else {
            return Repetition::ONCE;
        };
        let resolved = |status: &ResolutionStatus| match status {
            ResolutionStatus::Resolved(target) => Some(*target),
            _ => None,
        };
        // A `::` segment qualifies a name; only a `.` steps through the values of a feature.
        let ends = &authored.chaining_feature_ends;
        let hops = if ends.is_empty() || ends.len() == path.len() {
            path.iter().map(resolved).collect::<Vec<_>>()
        } else {
            ends.iter()
                .map(|end| path.get(*end as usize).and_then(resolved))
                .collect()
        };
        let before_last = hops.len().saturating_sub(1);
        let mut scope = scope.to_vec();
        let mut repetition = Repetition::ONCE;
        for hop in hops.into_iter().take(before_last).flatten() {
            // An end of a connector stands for one value of the feature connected there, which
            // this path does not name: how many values that has, and which, is not known here.
            let is_end = storage
                .declaration_facts(hop)
                .is_some_and(|facts| facts.modifiers.end || facts.positional_end.is_some());
            repetition = repetition.times(if is_end {
                Repetition::Unknown
            } else {
                self.of_feature(storage, &scope, hop)
            });
            scope.push(hop);
        }
        repetition
    }

    /// How many values `feature` has within the elements of `scope`, from the multiplicity it or
    /// the feature it redefines declares. A feature that declares none is taken to have one.
    pub(crate) fn of_feature(
        &self,
        storage: &SemanticModelStorage,
        scope: &[DeclarationId],
        feature: DeclarationId,
    ) -> Repetition {
        self.count(storage, scope, feature, &mut BTreeSet::new())
    }

    fn count(
        &self,
        storage: &SemanticModelStorage,
        scope: &[DeclarationId],
        feature: DeclarationId,
        seen: &mut BTreeSet<DeclarationId>,
    ) -> Repetition {
        let mut open = vec![feature];
        while let Some(feature) = open.pop() {
            if !seen.insert(feature) {
                continue;
            }
            let declared = storage
                .declaration_facts(feature)
                .and_then(|facts| facts.multiplicity.as_ref());
            if let Some(declared) = declared {
                return match (declared.lower, declared.upper) {
                    (MultiplicityBound::Literal(1), MultiplicityBound::Literal(1)) => {
                        Repetition::ONCE
                    }
                    (MultiplicityBound::Literal(lower), MultiplicityBound::Literal(upper))
                        if lower == upper
                            && lower >= 0
                            && !self.has_distinct_value(storage, scope, seen) =>
                    {
                        Repetition::Times(lower)
                    }
                    _ => Repetition::Unknown,
                };
            }
            // A subset without a multiplicity takes some of the values, and does not say how many.
            for target in self.subsetted.get(&feature).into_iter().flatten() {
                if self.count(storage, scope, *target, seen) != Repetition::ONCE {
                    return Repetition::Unknown;
                }
            }
            open.extend(self.redefined.get(&feature).into_iter().flatten().copied());
        }
        Repetition::ONCE
    }

    /// Whether one of the values may differ from the others within `scope`:
    /// `part spare :> wheels { :>> mass = 6 [kg]; }` gives one wheel a mass of its own. The same
    /// line in another vehicle says nothing about this one.
    fn has_distinct_value(
        &self,
        storage: &SemanticModelStorage,
        scope: &[DeclarationId],
        features: &BTreeSet<DeclarationId>,
    ) -> bool {
        let types = self.generals_of(features.iter().copied());
        let mut distinct = Vec::new();
        let mut open = features.iter().copied().collect::<Vec<_>>();
        let mut seen = BTreeSet::new();
        while let Some(feature) = open.pop() {
            for subsetter in self.subsetters.get(&feature).into_iter().flatten() {
                if seen.insert(*subsetter) {
                    open.push(*subsetter);
                    let narrower = self
                        .typings
                        .get(subsetter)
                        .is_some_and(|own| own.iter().any(|own| !types.contains(own)));
                    if narrower || self.owning.contains(subsetter) {
                        distinct.push(*subsetter);
                    }
                }
            }
        }
        if distinct.is_empty() {
            return false;
        }
        let within = self.generals_of(scope.iter().copied());
        distinct.into_iter().any(|subsetter| {
            // A subset declared in a package is about whichever feature it names.
            let mut nested = false;
            for (element, is_namespace) in owners(storage, subsetter).skip(1) {
                if is_namespace {
                    break;
                }
                nested = true;
                if within.contains(&element) {
                    return true;
                }
            }
            !nested
        })
    }

    /// `elements` and everything they specialize or are typed by.
    fn generals_of(
        &self,
        elements: impl Iterator<Item = DeclarationId>,
    ) -> BTreeSet<DeclarationId> {
        let mut all = BTreeSet::new();
        let mut open = elements.collect::<Vec<_>>();
        while let Some(element) = open.pop() {
            if all.insert(element) {
                open.extend(self.generals.get(&element).into_iter().flatten().copied());
            }
        }
        all
    }
}

/// A declaration and its owners from the inside out, each with whether it is a package.
fn owners(
    storage: &SemanticModelStorage,
    declaration: DeclarationId,
) -> impl Iterator<Item = (DeclarationId, bool)> + '_ {
    let mut next = Some(declaration);
    std::iter::from_fn(move || {
        let id = next?;
        let declaration = storage.declaration(id)?;
        next = declaration.owner;
        Some((
            id,
            matches!(
                declaration.kind,
                DeclarationKind::Namespace
                    | DeclarationKind::Package
                    | DeclarationKind::LibraryPackage
            ),
        ))
    })
}
