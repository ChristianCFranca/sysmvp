//! Phase 3: the name and scope indexes the solver looks names up in.

use std::collections::HashMap;
use std::collections::HashSet;

use crate::index::documents::record_visited_index_entries;
use crate::lower::facts::Declaration;
use crate::lower::facts::DeclarationFacts;
use crate::lower::facts::MembershipRecord;
use crate::model::DeclarationId;
use crate::model::DeclarationKind;
use crate::model::DocumentIdx;
use crate::model::MembershipKind;
use crate::model::NameId;
use crate::model::ReferenceKind;
use crate::model::Visibility;
use crate::resolve::record_lookup;
use crate::resolve::results::EffectiveNameFacts;
use crate::resolve::results::EffectiveNameOutcome;
use crate::resolve::results::ResolutionError;
use crate::resolve::results::ResolutionStatus;
use crate::resolve::results::ResolutionWork;
use crate::resolve::DeclarationDomain;
use crate::resolve::ResolutionIndexes;
use crate::resolve::ResolutionReferenceFact;
use crate::MembershipRole;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct NameKey {
    pub(crate) owner: Option<DeclarationId>,
    pub(crate) name: NameId,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct CandidateRange {
    pub(crate) start: u32,
    pub(crate) len: u32,
    /// Whether every candidate came from the import tier of one lexical scope, with no owned or
    /// inherited member of that name in between: `import A::*; import B::*;` reaching two
    /// different `M`s. KerML 8.2.3.5 leaves the reference ambiguous either way; the provenance is
    /// kept so a host can report this form, which other tools resolve to the first import, apart
    /// from two owned or inherited members with one name.
    pub(crate) between_imports: bool,
}

impl CandidateRange {
    pub(crate) fn from_bounds(start: usize, end: usize) -> Result<Self, ResolutionError> {
        let start = u32::try_from(start).map_err(|_| ResolutionError::Capacity)?;
        let len = u32::try_from(
            end.checked_sub(start as usize)
                .ok_or(ResolutionError::InvalidStorage)?,
        )
        .map_err(|_| ResolutionError::Capacity)?;
        start.checked_add(len).ok_or(ResolutionError::Capacity)?;
        Ok(Self {
            start,
            len,
            between_imports: false,
        })
    }

    pub(crate) fn slice<'a, T>(&self, values: &'a [T]) -> Option<&'a [T]> {
        let end = self.start.checked_add(self.len)?;
        values.get(self.start as usize..end as usize)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct NameIndex {
    pub(crate) keys: Box<[NameKey]>,
    pub(crate) ranges: Box<[CandidateRange]>,
    pub(crate) candidates: Box<[DeclarationId]>,
    /// Standard-library roots a workspace root of the same name shadows, by name, sorted. They
    /// are not ordinary candidates (see [`build_direct_name_index`]); from the workspace only a
    /// global qualification `$::Name::member` reaches them, and only through a member (see
    /// [`NameIndex::shadowed_root_candidates`]). A library document reads them as its own roots
    /// (see [`NameIndex::library_root_candidates`]).
    pub(crate) shadowed_roots: Box<[(NameId, DeclarationId)]>,
    /// The documents that are not workspace sources, sorted; empty when no root is shadowed.
    pub(crate) library_documents: Box<[DocumentIdx]>,
    /// The anonymous usages that what they reference names (`perform a;`, `include u;`, `exhibit
    /// s;`, `require c;`...), sorted. Each carries the name of its target in its own scope. The
    /// reference that names the target must not find such a usage: it would find itself, or a
    /// sibling that references the same element, and the name would then depend on itself.
    pub(crate) named_by_reference: Box<[DeclarationId]>,
}

/// Effective member enumeration for every lexical scope, including the root scope.
///
/// This is the persistent, frequently-enumerated scope-map family: owned, imported and inherited
/// candidates are merged once at publication. Lookup by a particular name continues to use the
/// canonical origin-specific indexes so shadowing and ambiguity retain their semantic meaning.
#[derive(Debug)]
pub(crate) struct EffectiveScopeIndex {
    pub(crate) ranges: Box<[(u32, u32)]>,
    pub(crate) members: Box<[DeclarationId]>,
}

impl EffectiveScopeIndex {
    pub(crate) fn build(
        declarations: usize,
        direct: &NameIndex,
        imported: &NameIndex,
        inherited: &InheritedNameIndex,
    ) -> Result<Self, ResolutionError> {
        let mut ranges = Vec::with_capacity(declarations.saturating_add(1));
        let mut members = Vec::new();
        for slot in 0..=declarations {
            let owner = if slot == 0 {
                None
            } else {
                Some(DeclarationId::from_index(slot - 1).map_err(|_| ResolutionError::Capacity)?)
            };
            let mut scope_members = Vec::new();
            for index in [direct, imported] {
                for (_, candidates) in index.entries_for_owner(owner) {
                    scope_members.extend_from_slice(candidates);
                }
            }
            for (_, candidates) in inherited.entries_for_owner(owner) {
                scope_members.extend_from_slice(candidates);
            }
            scope_members.sort_unstable();
            scope_members.dedup();
            let start = u32::try_from(members.len()).map_err(|_| ResolutionError::Capacity)?;
            members.extend(scope_members);
            let end = u32::try_from(members.len()).map_err(|_| ResolutionError::Capacity)?;
            ranges.push((start, end));
        }
        Ok(Self {
            ranges: ranges.into_boxed_slice(),
            members: members.into_boxed_slice(),
        })
    }

    pub(crate) fn members(&self, owner: Option<DeclarationId>) -> &[DeclarationId] {
        let slot = owner.map_or(0usize, |owner| owner.index().saturating_add(1));
        let Some(&(start, end)) = self.ranges.get(slot) else {
            return &[];
        };
        let members = self
            .members
            .get(start as usize..end as usize)
            .unwrap_or_default();
        record_visited_index_entries(members.len());
        members
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum EffectiveVisibility {
    Public,
    Private,
    Protected,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct EffectiveMembership {
    pub(crate) visibility: EffectiveVisibility,
    /// The authored membership kind, retained so inspection need not rescan the record table.
    pub(crate) kind: MembershipKind,
    /// Whether the visibility above was written or defaulted.
    pub(crate) authored: bool,
    pub(crate) role: Option<MembershipRole>,
}

/// Dense, declaration-aligned membership facts used by resolution. Authored `Default` is settled
/// once here, with its owning declaration context, rather than being reinterpreted by each lookup.
#[derive(Debug)]
pub(crate) struct MembershipIndex {
    pub(crate) by_declaration: Box<[EffectiveMembership]>,
}

impl MembershipIndex {
    pub(crate) fn build(
        declarations: &[Declaration],
        memberships: &[MembershipRecord],
    ) -> Result<Self, ResolutionError> {
        let mut by_declaration = vec![None; declarations.len()];
        for membership in memberships {
            let declaration = declarations
                .get(membership.member.index())
                .ok_or(ResolutionError::InvalidStorage)?;
            let slot = by_declaration
                .get_mut(membership.member.index())
                .ok_or(ResolutionError::InvalidStorage)?;
            if slot.is_some()
                || matches!(declaration.kind, DeclarationKind::Import)
                    != matches!(membership.kind, MembershipKind::Import)
            {
                return Err(ResolutionError::InvalidStorage);
            }
            let visibility = match membership.visibility {
                Visibility::Public => EffectiveVisibility::Public,
                Visibility::Private => EffectiveVisibility::Private,
                Visibility::Protected => EffectiveVisibility::Protected,
                // KerML/SysML: a membership without authored visibility is public, whatever kind
                // of namespace owns it; only an import defaults to private (sysmvp issue #231).
                Visibility::Default if membership.kind == MembershipKind::Import => {
                    EffectiveVisibility::Private
                }
                Visibility::Default => EffectiveVisibility::Public,
            };
            *slot = Some(EffectiveMembership {
                visibility,
                kind: membership.kind,
                authored: membership.visibility != Visibility::Default,
                role: membership.role,
            });
        }
        let by_declaration = by_declaration
            .into_iter()
            .collect::<Option<Vec<_>>>()
            .ok_or(ResolutionError::InvalidStorage)?;
        Ok(Self {
            by_declaration: by_declaration.into_boxed_slice(),
        })
    }

    pub(crate) fn get(&self, declaration: DeclarationId) -> Option<EffectiveMembership> {
        self.by_declaration.get(declaration.index()).copied()
    }

    pub(crate) fn is_public(&self, declaration: DeclarationId) -> bool {
        self.get(declaration)
            .is_some_and(|membership| membership.visibility == EffectiveVisibility::Public)
    }
}

impl NameIndex {
    /// Merge ephemeral private memberships without changing the exported import index.
    pub(crate) fn with_additional(
        self,
        additional: &[(NameKey, DeclarationId)],
    ) -> Result<Self, ResolutionError> {
        if additional.is_empty() {
            return Ok(self);
        }
        let mut entries = additional.to_vec();
        for (key, range) in self.keys.iter().zip(self.ranges.iter()) {
            for candidate in range
                .slice(&self.candidates)
                .ok_or(ResolutionError::InvalidStorage)?
            {
                entries.push((*key, *candidate));
            }
        }
        let mut merged = Self::build(entries)?;
        merged.shadowed_roots = self.shadowed_roots;
        merged.library_documents = self.library_documents;
        merged.named_by_reference = self.named_by_reference;
        Ok(merged)
    }

    /// The shadowed standard-library roots named `name`. The global namespace holds every root
    /// namespace's top-level elements (SysML 7.5.5), so a workspace package `Parts` and the
    /// library's `Parts` are both global members; ordinary lookup sees only the workspace one.
    pub(crate) fn shadowed_root_candidates(
        &self,
        name: NameId,
    ) -> impl Iterator<Item = DeclarationId> + '_ {
        let start = self.shadowed_roots.partition_point(|(key, _)| *key < name);
        let end = self.shadowed_roots.partition_point(|(key, _)| *key <= name);
        self.shadowed_roots[start..end]
            .iter()
            .map(|(_, root)| *root)
    }

    pub(crate) fn is_named_by_reference(&self, entry: DeclarationId) -> bool {
        self.named_by_reference.binary_search(&entry).is_ok()
    }

    /// The library root a reference written in a library document names with `name`, when a
    /// workspace root of the same name shadows it for the workspace. A workspace package named
    /// `Actions` is no reason for the standard `Calculations` to lose the `Actions::Action` it
    /// imports, so what a library reference means does not depend on the workspace.
    pub(crate) fn library_root_candidates(
        &self,
        document: DocumentIdx,
        name: NameId,
    ) -> Vec<DeclarationId> {
        if self.library_documents.binary_search(&document).is_err() {
            return Vec::new();
        }
        self.shadowed_root_candidates(name).collect()
    }

    pub(crate) fn build(
        mut entries: Vec<(NameKey, DeclarationId)>,
    ) -> Result<Self, ResolutionError> {
        entries.sort_unstable_by_key(name_entry_sort_key);
        entries.dedup();

        let mut keys = Vec::new();
        let mut ranges = Vec::new();
        let mut candidates = Vec::new();
        keys.try_reserve(entries.len())
            .map_err(|_| ResolutionError::Capacity)?;
        ranges
            .try_reserve(entries.len())
            .map_err(|_| ResolutionError::Capacity)?;
        candidates
            .try_reserve(entries.len())
            .map_err(|_| ResolutionError::Capacity)?;

        let mut cursor = 0;
        while cursor < entries.len() {
            let key = entries[cursor].0;
            let start = candidates.len();
            while cursor < entries.len() && entries[cursor].0 == key {
                candidates.push(entries[cursor].1);
                cursor += 1;
            }
            keys.push(key);
            ranges.push(CandidateRange::from_bounds(start, candidates.len())?);
        }

        Ok(Self {
            keys: keys.into_boxed_slice(),
            ranges: ranges.into_boxed_slice(),
            candidates: candidates.into_boxed_slice(),
            shadowed_roots: Box::default(),
            library_documents: Box::default(),
            named_by_reference: Box::default(),
        })
    }

    pub(crate) fn candidates(
        &self,
        owner: Option<DeclarationId>,
        name: NameId,
    ) -> &[DeclarationId] {
        let key = NameKey { owner, name };
        let Ok(index) = self.keys.binary_search(&key) else {
            return &[];
        };
        let candidates = self.ranges[index]
            .slice(&self.candidates)
            .unwrap_or_default();
        record_visited_index_entries(candidates.len());
        candidates
    }

    pub(crate) fn entries_for_owner(
        &self,
        owner: Option<DeclarationId>,
    ) -> impl Iterator<Item = (NameId, &[DeclarationId])> {
        let start = self.keys.partition_point(|key| key.owner < owner);
        let end = self.keys.partition_point(|key| key.owner <= owner);
        self.keys[start..end]
            .iter()
            .zip(&self.ranges[start..end])
            .filter_map(|(key, range)| {
                range
                    .slice(&self.candidates)
                    .map(|candidates| (key.name, candidates))
            })
    }
}

/// The tuple's canonical `Ord` encoded as one integer comparison.
///
/// `None` sorts before every owner and `Some(u32::MAX)` still fits because the owner occupies 33
/// bits above the two complete 32-bit name/candidate fields. The encoding is injective, so this is
/// purely a cheaper sorting representation rather than a hash or a competing identity policy.
pub(crate) fn name_entry_sort_key((key, candidate): &(NameKey, DeclarationId)) -> u128 {
    let owner = key.owner.map_or(0, |owner| u128::from(owner.0) + 1);
    (owner << 64) | (u128::from(key.name.0) << 32) | u128::from(candidate.0)
}

/// Ancestor-scoped inherited-member lookup, keyed by `(child declaration, name)`.
///
/// Every child with a non-empty ancestor closure maps to the representative child that shares its
/// closure; the entries are stored once per distinct closure. Lookups are observably identical to
/// a per-child materialization.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct InheritedNameIndex {
    representative: Box<[Option<DeclarationId>]>,
    names: NameIndex,
    /// Inherited result parameters a child's own result redefines (see
    /// [`ResultParameterScope`]). They are not inherited memberships, but the Redefinition that
    /// names one (`return :>> result;`) is scoped from the general Types' memberships, where they
    /// are visible.
    redefined_results: NameIndex,
}

impl InheritedNameIndex {
    pub(crate) fn empty() -> Result<Self, ResolutionError> {
        Ok(Self {
            representative: Box::default(),
            names: NameIndex::build(Vec::new())?,
            redefined_results: NameIndex::build(Vec::new())?,
        })
    }

    /// The inherited result parameters `owner`'s own result redefines, named `name`.
    pub(crate) fn redefined_result_candidates(
        &self,
        owner: Option<DeclarationId>,
        name: NameId,
    ) -> &[DeclarationId] {
        match self.representative(owner) {
            Some(representative) => self
                .redefined_results
                .candidates(Some(representative), name),
            None => &[],
        }
    }

    fn representative(&self, owner: Option<DeclarationId>) -> Option<DeclarationId> {
        owner.and_then(|owner| self.representative.get(owner.index()).copied().flatten())
    }

    pub(crate) fn candidates(
        &self,
        owner: Option<DeclarationId>,
        name: NameId,
    ) -> &[DeclarationId] {
        match self.representative(owner) {
            Some(representative) => self.names.candidates(Some(representative), name),
            None => &[],
        }
    }

    pub(crate) fn entries_for_owner(
        &self,
        owner: Option<DeclarationId>,
    ) -> impl Iterator<Item = (NameId, &[DeclarationId])> {
        let representative = self.representative(owner);
        representative
            .into_iter()
            .flat_map(move |representative| self.names.entries_for_owner(Some(representative)))
    }
}

/// The features each type's own features redefine, by the owning type.
///
/// KerML 8.3.3.1.10 `Type::inheritedMemberships` removes from what a type inherits every feature
/// that one of its owned features redefines (`removeRedefinedFeatures`), and a type inherits its
/// general types' memberships already filtered that way. So `item :> shapes : Box { length1 :>>
/// length; }` does not inherit `Box`'s `length` by name, and a `**` import of the item does not
/// bring it in to shadow `ISQ::length`.
///
/// Built from the authored Redefinition references settled so far. Implied redefinitions are not
/// included: they rename nothing the author wrote, and their settlement is a later pass.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct RedefinedMembers {
    by_owner: std::collections::BTreeMap<DeclarationId, Vec<DeclarationId>>,
}

impl RedefinedMembers {
    pub(crate) fn build<R: ResolutionReferenceFact>(
        declarations: &[Declaration],
        references: &[R],
        outcomes: &[ResolutionStatus],
    ) -> Self {
        let mut by_owner: std::collections::BTreeMap<DeclarationId, Vec<DeclarationId>> =
            std::collections::BTreeMap::new();
        for (reference, outcome) in references.iter().zip(outcomes) {
            // A dotted or narrowed redefinition (`x :>> a.b`) redefines the chain, not the
            // inherited feature its last segment resolves to.
            if reference.kind() != ReferenceKind::Redefinition
                || reference.flags().implied
                || reference.flags().dotted
                || crate::resolve::root_narrowing(reference).is_some()
            {
                continue;
            }
            let ResolutionStatus::Resolved(redefined) = outcome else {
                continue;
            };
            let Some(owner) = declarations
                .get(reference.source().index())
                .and_then(|declaration| declaration.owner)
            else {
                continue;
            };
            by_owner.entry(owner).or_default().push(*redefined);
        }
        for redefined in by_owner.values_mut() {
            redefined.sort_unstable();
            redefined.dedup();
        }
        Self { by_owner }
    }

    fn owned_by(&self, owner: DeclarationId) -> &[DeclarationId] {
        self.by_owner.get(&owner).map_or(&[], Vec::as_slice)
    }
}

/// Builds the ancestor-scoped inherited-member lookup index: for each non-cyclic declaration with
/// a non-empty ancestor closure, every name directly owned by any ancestor becomes a candidate for
/// that declaration. `NameIndex::build` sorts and dedups `(owner, name, candidate)` triples, so a
/// member reached through two different ancestor paths to the same target (the diamond case)
/// collapses to one candidate. When multiple ancestors contribute same-named members, the member
/// owned by the most-specific ancestor shadows members owned by its ancestors; members from
/// incomparable ancestors remain distinct candidates and therefore resolve as ambiguous.
pub(crate) fn build_inherited_name_index(
    declarations: &[Declaration],
    direct_names: &NameIndex,
    ancestor_closures: &[Box<[DeclarationId]>],
    results: Option<&ResultParameterScope>,
    redefined: Option<&RedefinedMembers>,
) -> Result<InheritedNameIndex, ResolutionError> {
    build_inherited_name_index_for_scopes(
        declarations,
        direct_names,
        ancestor_closures,
        None,
        results,
        redefined,
    )
}

/// The result parameters of Functions and Expressions, for inherited-member scope.
///
/// KerML `checkFeatureResultRedefinition` (8.3.3.3.4): the result a Function or Expression owns
/// redefines the result of each of its supertypes, and inherited memberships exclude redefined
/// features. So a calculation that declares its own `return` does not inherit its definition's
/// result parameter by name: `calc def C { return T; } calc c : C { return r : T; }` types `r`
/// by the outer `T`, not by `C`'s result.
#[derive(Debug, Clone, Default)]
pub(crate) struct ResultParameterScope {
    owns_result: Vec<bool>,
    is_result: Vec<bool>,
}

impl ResultParameterScope {
    pub(crate) fn new(
        declarations: &[Declaration],
        owned: &crate::resolve::inherited_members::OwnedMembers,
    ) -> Self {
        let mut scope = Self {
            owns_result: vec![false; declarations.len()],
            is_result: vec![false; declarations.len()],
        };
        let function_or_expression = |id: DeclarationId| {
            declarations.get(id.index()).is_some_and(|declaration| {
                crate::resolve::result_parameters::is_function_or_expression(declaration.kind)
            })
        };
        let owners = owned
            .iter()
            .map(|(owner, _)| owner)
            .chain(owned.owners_with_several())
            .collect::<Vec<_>>();
        for owner in owners {
            if function_or_expression(owner) {
                if let Some(slot) = scope.owns_result.get_mut(owner.index()) {
                    *slot = true;
                }
            }
        }
        for (owner, result) in owned.iter() {
            if function_or_expression(owner) {
                if let Some(slot) = scope.is_result.get_mut(result.index()) {
                    *slot = true;
                }
            }
        }
        scope
    }

    fn excludes(&self, child: DeclarationId, candidate: DeclarationId) -> bool {
        self.owns_result
            .get(child.index())
            .copied()
            .unwrap_or(false)
            && self
                .is_result
                .get(candidate.index())
                .copied()
                .unwrap_or(false)
    }

    fn owns_result(&self, child: DeclarationId) -> bool {
        self.owns_result
            .get(child.index())
            .copied()
            .unwrap_or(false)
    }
}

pub(crate) fn build_inherited_name_index_for_scopes(
    declarations: &[Declaration],
    direct_names: &NameIndex,
    ancestor_closures: &[Box<[DeclarationId]>],
    scope_filter: Option<&std::collections::BTreeSet<DeclarationId>>,
    results: Option<&ResultParameterScope>,
    redefined: Option<&RedefinedMembers>,
) -> Result<InheritedNameIndex, ResolutionError> {
    // The visible inherited members of a child are a function of its ancestor closure alone: the
    // candidates come from `direct_names` of the closure's members, and shadowing compares only
    // the candidates' owners against *their* ancestor closures. Children with identical closures
    // (for example the many anonymous MultiplicityRanges and bound Expressions that all
    // specialize the same library types) therefore share one entry set, materialized once under
    // the lowest-indexed such child as its representative.
    let mut representative = vec![None; ancestor_closures.len()];
    // A child that owns a result parameter sees a different entry set than one with the same
    // closure that does not, so that fact is part of the sharing key.
    // The features a child's own features redefine are removed from its inherited scope, so a
    // child that owns such a redefinition shares its entry set only with children redefining the
    let mut representatives: HashMap<(&[DeclarationId], bool, &[DeclarationId]), DeclarationId> =
        HashMap::new();
    let mut entries = Vec::new();
    let mut redefined_results = Vec::new();
    // The redefined features each representative child does not inherit by name, sorted.
    let mut excluded: HashMap<DeclarationId, Vec<DeclarationId>> = HashMap::new();
    for (index, ancestors) in ancestor_closures.iter().enumerate() {
        if ancestors.is_empty() {
            continue;
        }
        let child = DeclarationId::from_index(index).map_err(|_| ResolutionError::Capacity)?;
        if scope_filter.is_some_and(|filter| !filter.contains(&child)) {
            continue;
        }
        let owns_result = results.is_some_and(|results| results.owns_result(child));
        let own_redefined = redefined.map_or(&[][..], |redefined| redefined.owned_by(child));
        match representatives.entry((&ancestors[..], owns_result, own_redefined)) {
            std::collections::hash_map::Entry::Occupied(shared) => {
                representative[index] = Some(*shared.get());
                continue;
            }
            std::collections::hash_map::Entry::Vacant(slot) => {
                slot.insert(child);
                representative[index] = Some(child);
            }
        }
        // Only the child's own redefinitions are removed. A general type's redefinition hides the
        // feature on that path only: with `C :> A, B` where `A :> B` redefines `B::g`, KerML still
        // inherits `g` through `B`, and the flattened closure cannot tell the paths apart. Leaving
        // ancestors' redefinitions visible keeps the earlier behaviour there (it under-hides).
        if !own_redefined.is_empty() {
            excluded.insert(child, own_redefined.to_vec());
        }
        for &ancestor in ancestors.iter() {
            for (name, candidates) in direct_names.entries_for_owner(Some(ancestor)) {
                for &candidate in candidates {
                    entries.push((
                        NameKey {
                            owner: Some(child),
                            name,
                        },
                        candidate,
                    ));
                }
            }
        }
    }
    entries.sort_unstable_by_key(name_entry_sort_key);
    let mut visible = Vec::with_capacity(entries.len());
    let mut cursor = 0;
    while cursor < entries.len() {
        let key = entries[cursor].0;
        let end = entries[cursor..]
            .partition_point(|entry| entry.0 == key)
            .checked_add(cursor)
            .ok_or(ResolutionError::Capacity)?;
        for &(entry_key, candidate) in &entries[cursor..end] {
            let candidate_owner = declarations
                .get(candidate.index())
                .ok_or(ResolutionError::InvalidStorage)?
                .owner;
            let shadowed_by_more_specific_owner =
                entries[cursor..end].iter().any(|(_, other_candidate)| {
                    let other_owner = declarations
                        .get(other_candidate.index())
                        .and_then(|declaration| declaration.owner);
                    match (candidate_owner, other_owner) {
                        (Some(candidate_owner), Some(other_owner))
                            if candidate_owner != other_owner =>
                        {
                            ancestor_closures
                                .get(other_owner.index())
                                .is_some_and(|ancestors| {
                                    ancestors.binary_search(&candidate_owner).is_ok()
                                })
                        }
                        _ => false,
                    }
                });
            if shadowed_by_more_specific_owner {
                continue;
            }
            // A redefined result parameter, or a feature an owned feature of the child
            // redefines: not inherited by name, but still the target the
            // Redefinition that names it resolves to (see `redefined_result_candidates`).
            let redefined = entry_key.owner.is_some_and(|child| {
                results.is_some_and(|results| results.excludes(child, candidate))
                    || excluded
                        .get(&child)
                        .is_some_and(|removed| removed.binary_search(&candidate).is_ok())
            });
            if redefined {
                redefined_results.push((entry_key, candidate));
            } else {
                visible.push((entry_key, candidate));
            }
        }
        cursor = end;
    }
    Ok(InheritedNameIndex {
        representative: representative.into_boxed_slice(),
        names: NameIndex::build(visible)?,
        redefined_results: NameIndex::build(redefined_results)?,
    })
}

pub(crate) fn build_direct_name_index(
    declarations: &[Declaration],
    declaration_facts: Option<&[DeclarationFacts]>,
    effective_names: Option<&[EffectiveNameFacts]>,
    public_only: Option<&MembershipIndex>,
    // Standard-library root declarations a workspace root of the same name shadows: kept in storage
    // for role-filtered library-anchor resolution, but excluded here so a bare `import <Name>::*`
    // over the workspace package does not resolve to both and report ambiguous.
    shadowed: Option<&crate::resolve::library_seed::ShadowedLibraryRoots>,
) -> Result<NameIndex, ResolutionError> {
    let mut entries = Vec::new();
    let mut shadowed_roots = Vec::new();
    let mut named_by_reference = Vec::new();
    entries
        .try_reserve(declarations.len())
        .map_err(|_| ResolutionError::Capacity)?;
    for (index, declaration) in declarations.iter().enumerate() {
        let declaration_id =
            DeclarationId::from_index(index).map_err(|_| ResolutionError::Capacity)?;
        if declaration.name == crate::lower::facts::DeclaredName::Absent
            && is_named_by(
                declarations,
                declaration_facts,
                declaration_id,
                ReferenceKind::References,
            )
        {
            named_by_reference.push(declaration_id);
        }
        if public_only.is_some_and(|memberships| !memberships.is_public(declaration_id)) {
            continue;
        }
        if shadowed.is_some_and(|shadowed| shadowed.roots.binary_search(&declaration_id).is_ok()) {
            if let (None, Some(name)) = (declaration.owner, declaration.name.resolved()) {
                shadowed_roots.push((name, declaration_id));
            }
            continue;
        }
        if let Some(name) = declaration.name.resolved() {
            entries.push((
                NameKey {
                    owner: declaration.owner,
                    name,
                },
                declaration_id,
            ));
        }
        if let Some(short_name) = declaration_facts
            .and_then(|facts| facts.get(index))
            .and_then(|facts| facts.short_name.resolved())
        {
            entries.push((
                NameKey {
                    owner: declaration.owner,
                    name: short_name,
                },
                declaration_id,
            ));
        }
        if let Some(facts) = effective_names.and_then(|facts| facts.get(index)) {
            for name in [facts.name, facts.short_name]
                .into_iter()
                .filter_map(|outcome| {
                    let EffectiveNameOutcome::Resolved(name) = outcome else {
                        return None;
                    };
                    Some(name)
                })
            {
                entries.push((
                    NameKey {
                        owner: declaration.owner,
                        name,
                    },
                    declaration_id,
                ));
            }
        }
    }
    let mut index = NameIndex::build(entries)?;
    shadowed_roots.sort_unstable();
    shadowed_roots.dedup();
    index.shadowed_roots = shadowed_roots.into_boxed_slice();
    index.named_by_reference = named_by_reference.into_boxed_slice();
    if let Some(shadowed) = shadowed {
        index.library_documents = shadowed.library_documents.clone();
    }
    Ok(index)
}

/// The names an import can reach, from the previous fixed-point iteration. An ordinary import
/// reads the exported pair, which holds public memberships only. `import all` reads the direct
/// and effective pair, which hold all of them (KerML 8.3.2.4 `isImportAll`).
/// Inherited scopes come from the preceding construction pass and obey the same visibility
/// and owned-name precedence as ordinary namespace lookup.
pub(crate) struct ImportNameSources<'a> {
    pub(crate) direct_names: &'a NameIndex,
    pub(crate) exported_names: &'a NameIndex,
    pub(crate) effective_imports: &'a NameIndex,
    pub(crate) exported_imports: &'a NameIndex,
    pub(crate) inherited_names: Option<&'a InheritedNameIndex>,
}

/// Importable memberships of one namespace. Owned memberships shadow inherited ones;
/// visibility applies to the member identity, including members reached by inheritance.
#[derive(Clone, Copy)]
struct NamespaceImportSources<'a> {
    owned: &'a NameIndex,
    direct: &'a NameIndex,
    imported: &'a NameIndex,
    inherited: Option<&'a InheritedNameIndex>,
    memberships: &'a MembershipIndex,
    import_all: bool,
}

impl NamespaceImportSources<'_> {
    fn inherited_entries(&self, namespace: DeclarationId) -> Vec<(NameId, Vec<DeclarationId>)> {
        let Some(inherited) = self.inherited else {
            return Vec::new();
        };
        inherited
            .entries_for_owner(Some(namespace))
            .filter(|(name, _)| self.direct.candidates(Some(namespace), *name).is_empty())
            .filter_map(|(name, candidates)| {
                let candidates = candidates
                    .iter()
                    .copied()
                    .filter(|candidate| self.import_all || self.memberships.is_public(*candidate))
                    .collect::<Vec<_>>();
                (!candidates.is_empty()).then_some((name, candidates))
            })
            .collect()
    }

    fn for_each_entry(
        &self,
        namespace: DeclarationId,
        mut visit: impl FnMut(NameId, &[DeclarationId]),
    ) {
        for (name, candidates) in self.owned.entries_for_owner(Some(namespace)) {
            visit(name, candidates);
        }
        for (name, candidates) in self.inherited_entries(namespace) {
            visit(name, &candidates);
        }
        for (name, candidates) in self.imported.entries_for_owner(Some(namespace)) {
            visit(name, candidates);
        }
    }
}

pub(crate) fn build_effective_import_indexes<R: ResolutionReferenceFact>(
    declarations: &[Declaration],
    declaration_facts: Option<&[DeclarationFacts]>,
    memberships: &MembershipIndex,
    references: &[R],
    import_slots: &[usize],
    sources: ImportNameSources<'_>,
    outcomes: &[ResolutionStatus],
) -> Result<(NameIndex, NameIndex), ResolutionError> {
    let mut entries = Vec::new();
    let mut exported_entries = Vec::new();
    // A recursive import (`::**`) re-exports the importable members of the target namespace's whole
    // subtree, so it needs the owner -> nested-namespace map. Built once, and only when at least
    // one authored import is recursive. `import all` also descends through non-public namespaces.
    let is_recursive = |all: bool| {
        import_slots.iter().copied().any(|index| {
            references.get(index).is_some_and(|reference| {
                reference.flags().recursive && reference.flags().import_all == all
            })
        })
    };
    let public_sources = NamespaceImportSources {
        owned: sources.exported_names,
        direct: sources.direct_names,
        imported: sources.exported_imports,
        inherited: sources.inherited_names,
        memberships,
        import_all: false,
    };
    let all_sources = NamespaceImportSources {
        owned: sources.direct_names,
        imported: sources.effective_imports,
        import_all: true,
        ..public_sources
    };
    let public_children =
        is_recursive(false).then(|| namespace_children(declarations, public_sources));
    let all_children = is_recursive(true).then(|| namespace_children(declarations, all_sources));
    for index in import_slots.iter().copied() {
        let reference = references
            .get(index)
            .ok_or(ResolutionError::InvalidStorage)?;
        let ResolutionStatus::Resolved(target) = outcomes[index] else {
            continue;
        };
        let import_owner = declarations
            .get(reference.source().index())
            .ok_or(ResolutionError::InvalidStorage)?
            .owner;
        let import_is_public = memberships.is_public(reference.source());
        let import_all = reference.flags().import_all;
        let (namespace_sources, recursive_children) = if import_all {
            (all_sources, &all_children)
        } else {
            (public_sources, &public_children)
        };
        // Local patch: a filtered import brings in what its unfiltered form would; the filter
        // conditions select among those memberships after resolution (`check::filtered_imports`).
        let kind = match reference.kind() {
            ReferenceKind::FilterImport if reference.flags().wildcard => {
                ReferenceKind::NamespaceImport
            }
            ReferenceKind::FilterImport => ReferenceKind::MembershipImport,
            kind => kind,
        };
        match kind {
            ReferenceKind::NamespaceImport => {
                // `::*` re-exports the target's own members; `::*::**` additionally re-exports the
                // members of every namespace nested under it.
                if reference.flags().recursive {
                    extend_from_recursive_namespaces(
                        &mut entries,
                        &mut exported_entries,
                        namespace_sources,
                        import_owner,
                        &recursive_import_owners(
                            recursive_children.as_deref().unwrap_or(&[]),
                            target,
                        ),
                        import_is_public,
                    );
                } else {
                    extend_from_namespace(
                        &mut entries,
                        &mut exported_entries,
                        namespace_sources,
                        import_owner,
                        target,
                        import_is_public,
                    );
                }
            }
            ReferenceKind::MembershipImport => {
                let declaration = declarations
                    .get(target.index())
                    .ok_or(ResolutionError::InvalidStorage)?;
                if import_all || memberships.is_public(target) {
                    // A membership resolves by its short name as well as its name (KerML
                    // 8.2.3.5.1), so `import SI::ampere` brings in `A` too.
                    let short_name = declaration_facts
                        .and_then(|facts| facts.get(target.index()))
                        .and_then(|facts| facts.short_name.resolved());
                    for name in declaration.name.resolved().into_iter().chain(short_name) {
                        extend_import_entries(
                            &mut entries,
                            &mut exported_entries,
                            import_owner,
                            name,
                            std::slice::from_ref(&target),
                            import_is_public,
                        );
                    }
                }
                // `::**` also re-exports the members of the target namespace and of every namespace
                // nested under it. The named membership itself is added above.
                if reference.flags().recursive {
                    extend_from_recursive_namespaces(
                        &mut entries,
                        &mut exported_entries,
                        namespace_sources,
                        import_owner,
                        &recursive_import_owners(
                            recursive_children.as_deref().unwrap_or(&[]),
                            target,
                        ),
                        import_is_public,
                    );
                }
            }
            ReferenceKind::FilterImport
            | ReferenceKind::ExplicitRelationshipEndpoint
            | ReferenceKind::FeatureTyping
            | ReferenceKind::TypeFeaturing
            | ReferenceKind::FeatureChaining
            | ReferenceKind::Subclassification
            | ReferenceKind::Conjugation
            | ReferenceKind::FeatureInverting
            | ReferenceKind::Subsetting
            | ReferenceKind::Redefinition
            | ReferenceKind::References
            | ReferenceKind::Crosses
            | ReferenceKind::Intersects
            | ReferenceKind::Unioning
            | ReferenceKind::Intersecting
            | ReferenceKind::Differencing
            | ReferenceKind::Disjoining
            | ReferenceKind::AliasBinding
            | ReferenceKind::ConnectorEnd
            | ReferenceKind::Succession
            | ReferenceKind::EntryActionBinding
            | ReferenceKind::DoActionBinding
            | ReferenceKind::ExitActionBinding
            | ReferenceKind::InitialState
            | ReferenceKind::ExpressionOperand
            | ReferenceKind::QuantityUnit
            | ReferenceKind::TransitionSource
            | ReferenceKind::TransitionTarget
            | ReferenceKind::TransitionTrigger
            | ReferenceKind::TransitionEffect
            | ReferenceKind::MetadataAnnotation
            | ReferenceKind::FilterMetadataTest
            | ReferenceKind::SatisfySource
            | ReferenceKind::SatisfyTarget
            | ReferenceKind::AllocateSource
            | ReferenceKind::AllocateTarget
            | ReferenceKind::BindSource
            | ReferenceKind::BindTarget
            | ReferenceKind::ViewExpose
            | ReferenceKind::MemberAccessOperand
            | ReferenceKind::InvocationCallee
            | ReferenceKind::ThenTarget
            | ReferenceKind::AcceptVia
            | ReferenceKind::SendTarget
            | ReferenceKind::AcceptPayloadType
            | ReferenceKind::TerminateTarget
            | ReferenceKind::FlowSource
            | ReferenceKind::FlowTarget
            | ReferenceKind::TypeCheckTarget
            | ReferenceKind::MetaCastTarget
            | ReferenceKind::MetadataAccessTarget
            | ReferenceKind::StakeholderTarget
            | ReferenceKind::PurposeTarget
            | ReferenceKind::VerifyRequirementTarget
            | ReferenceKind::AssignTarget
            | ReferenceKind::DependencyClient
            | ReferenceKind::DependencySupplier
            | ReferenceKind::PerformParameterTarget
            | ReferenceKind::MetadataAnnotationAbout
            | ReferenceKind::Annotation
            | ReferenceKind::FlowPayloadType => {}
        }
    }
    Ok((
        NameIndex::build(entries)?,
        NameIndex::build(exported_entries)?,
    ))
}

/// Re-exports one namespace's own members and the members it already re-exports by import into
/// the importing scope. Shared by plain `::*` and by each namespace a recursive import reaches.
fn extend_from_namespace(
    entries: &mut Vec<(NameKey, DeclarationId)>,
    exported_entries: &mut Vec<(NameKey, DeclarationId)>,
    sources: NamespaceImportSources<'_>,
    import_owner: Option<DeclarationId>,
    namespace: DeclarationId,
    import_is_public: bool,
) {
    sources.for_each_entry(namespace, |name, candidates| {
        extend_import_entries(
            entries,
            exported_entries,
            import_owner,
            name,
            candidates,
            import_is_public,
        );
    });
}

/// Re-exports the namespaces a recursive import reaches, in recursion order, giving each name
/// only the candidates of the *first* reached namespace that has it.
///
/// KerML 8.3.2.4 (and the Pilot's `KerMLScope.resolveIfUnvisited`/`resolveRecursive`): a
/// recursive NamespaceImport resolves a name in the imported namespace first and only otherwise
/// descends, depth first and in ownership order, into its public owned Namespaces, stopping at
/// the first one that has a visible membership of that name. A deeper same-named member is
/// therefore hidden by a shallower or earlier one rather than ambiguous with it.
#[allow(clippy::too_many_arguments)]
fn extend_from_recursive_namespaces(
    entries: &mut Vec<(NameKey, DeclarationId)>,
    exported_entries: &mut Vec<(NameKey, DeclarationId)>,
    sources: NamespaceImportSources<'_>,
    import_owner: Option<DeclarationId>,
    namespaces: &[DeclarationId],
    import_is_public: bool,
) {
    let mut taken = HashSet::new();
    let mut reached = Vec::new();
    for namespace in namespaces.iter().copied() {
        reached.clear();
        sources.for_each_entry(namespace, |name, candidates| {
            if taken.contains(&name) {
                return;
            }
            reached.push(name);
            extend_import_entries(
                entries,
                exported_entries,
                import_owner,
                name,
                candidates,
                import_is_public,
            );
        });
        taken.extend(reached.iter().copied());
    }
}

/// `owner index -> its owned Namespaces`, in source order. Every Package, Type and Feature is a
/// Namespace. An ordinary recursive import passes `public_only` and descends only through public
/// ones; `import all` passes `None` and descends through all of them.
fn namespace_children(
    declarations: &[Declaration],
    sources: NamespaceImportSources<'_>,
) -> Vec<Vec<DeclarationId>> {
    let mut children = vec![Vec::new(); declarations.len()];
    for (index, declaration) in declarations.iter().enumerate() {
        if !DeclarationDomain::Namespace.accepts(declaration.kind) {
            continue;
        }
        let Ok(child) = DeclarationId::from_index(index) else {
            continue;
        };
        if !sources.import_all && !sources.memberships.is_public(child) {
            continue;
        }
        if let Some(slot) = declaration
            .owner
            .and_then(|owner| children.get_mut(owner.index()))
        {
            slot.push(child);
        }
    }
    for slot in &mut children {
        slot.sort_by_key(|child| {
            declarations
                .get(child.index())
                .map(|declaration| (declaration.document, declaration.span.offset, *child))
        });
    }
    children
}

/// `target` followed by every namespace nested under it in recursion order: depth first, each
/// namespace before its owned namespaces, siblings in source order, following only the visible
/// owned-namespace edges in `children`.
///
/// KerML 8.3.2.4.5 `Namespace::visibleMemberships` recurses through `ownedMember` namespaces
/// only. Each reached Type contributes its inherited memberships as names
/// (`Type::visibleMemberships`, 8.3.3.1.10, via `NamespaceImportSources::for_each_entry`), but an
/// inherited namespace is not itself descended into: otherwise `P::**` would reach every library
/// namespace an occurrence inherits, such as the parameters of `Clocks::Clock`'s invariant through
/// `Occurrence::localClock`. Ownership is a tree; the visited guard is defensive.
fn recursive_import_owners(
    children: &[Vec<DeclarationId>],
    target: DeclarationId,
) -> Vec<DeclarationId> {
    if children.is_empty() {
        return vec![target];
    }
    let mut visited = vec![false; children.len()];
    let mut owners = Vec::new();
    let mut stack = vec![target];
    while let Some(current) = stack.pop() {
        match visited.get_mut(current.index()) {
            Some(seen) if !*seen => *seen = true,
            _ => continue,
        }
        owners.push(current);
        if let Some(next) = children.get(current.index()) {
            stack.extend(next.iter().rev().copied());
        }
    }
    owners
}

pub(crate) fn extend_import_entries(
    local: &mut Vec<(NameKey, DeclarationId)>,
    exported: &mut Vec<(NameKey, DeclarationId)>,
    owner: Option<DeclarationId>,
    name: NameId,
    candidates: &[DeclarationId],
    import_is_public: bool,
) {
    let key = NameKey { owner, name };
    local.extend(candidates.iter().copied().map(|candidate| (key, candidate)));
    if import_is_public {
        exported.extend(candidates.iter().copied().map(|candidate| (key, candidate)));
    }
}

/// Walks the enclosing-namespace chain from `owner` outward. At each level, owned members take
/// precedence over inherited (ancestor-scoped) members, which take precedence over imports, per
/// the canonical scope-origin precedence ("owned members, then
/// inherited/general members, then imports"). `inherited_names` is `None` for reference kinds that
/// do not read inherited scope (for example Subclassification itself).
///
/// `domain` is the broad metamodel-domain filter for the reference's final target (section 6 step
/// 8). Per section 11.1 ("an incompatible inner `Type` still shadows a compatible outer type,
/// followed by validation"), domain compatibility never changes *which* precedence tier wins: at
/// each tier, a domain-compatible candidate is preferred when one exists, but a tier that has any
/// same-name binding still shadows lower-precedence tiers even if every candidate at that tier is
/// domain-incompatible. Passing `DeclarationDomain::Any` disables this preference entirely (every
/// candidate matches), which is what callers use when this lookup does not produce the reference's
/// final target (an interior segment of a qualified name).
/// What a lexical lookup is looking for, as opposed to where it looks.
#[derive(Debug, Clone, Copy)]
pub(crate) struct LookupTarget {
    /// The broad metamodel-domain filter for the reference's final target.
    pub(crate) domain: DeclarationDomain,
    /// A declaration that is not in its own scope for this reference, if any.
    pub(crate) excluded: Option<DeclarationId>,
    /// Anonymous usages named by what they reference are not in scope for this reference. See
    /// [`NameIndex::named_by_reference`].
    pub(crate) excludes_usages_named_by_reference: bool,
    /// An owned Redefinition is scoped from the general Types of its owning Type, excluding
    /// that Type's owned memberships. Other reference kinds use owned-before-inherited lookup.
    pub(crate) first_scope: FirstScopePolicy,
    /// The document that writes the name, when it is not that of the first scope: a top-level
    /// element looks its names up in the global namespace, which is no declaration.
    pub(crate) document: Option<DocumentIdx>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FirstScopePolicy {
    OwnedThenInherited,
    InheritedOnly,
}

/// Whether the reference of kind `reference` that `source` owns names `source` when it declares no
/// name (see [`ReferenceKind::names_usage`]).
pub(crate) fn is_named_by(
    declarations: &[Declaration],
    declaration_facts: Option<&[DeclarationFacts]>,
    source: DeclarationId,
    reference: ReferenceKind,
) -> bool {
    declarations.get(source.index()).is_some_and(|declaration| {
        reference.names_usage(declaration.kind)
            && (declaration.kind != DeclarationKind::UseCaseUsage
                || declaration_facts
                    .and_then(|facts| facts.get(source.index()))
                    .is_some_and(|facts| facts.is_included_use_case))
    })
}

/// The tier of one lexical scope that supplied a simple name's candidates (KerML 8.2.3.5.3):
/// owned memberships shadow inherited ones, which shadow imported ones.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum NameTier {
    /// No scope had a membership of that name.
    None,
    Owned,
    Inherited,
    Imported,
}

pub(crate) fn lookup_lexical_into(
    declarations: &[Declaration],
    indexes: &ResolutionIndexes<'_>,
    mut owner: Option<DeclarationId>,
    name: NameId,
    target: LookupTarget,
    candidates: &mut Vec<DeclarationId>,
    work: &mut ResolutionWork,
) -> Result<NameTier, ResolutionError> {
    let LookupTarget {
        domain,
        excluded,
        excludes_usages_named_by_reference,
        first_scope,
        document,
    } = target;
    let select_tier = |raw: &[DeclarationId], out: &mut Vec<DeclarationId>| {
        let compatible = raw
            .iter()
            .copied()
            .filter(|candidate| {
                declarations
                    .get(candidate.index())
                    .is_some_and(|declaration| domain.accepts(declaration.kind))
            })
            .collect::<Vec<_>>();
        if compatible.is_empty() {
            out.extend_from_slice(raw);
        } else {
            out.extend(compatible);
        }
    };
    // Applied before the tier is tested for emptiness, so a tier whose only binding is the
    // excluded declaration does not shadow the tiers below it.
    let hidden = |entry: DeclarationId| {
        excluded == Some(entry)
            || (excludes_usages_named_by_reference
                && indexes.direct_names.is_named_by_reference(entry))
    };
    let visible = |raw: &[DeclarationId], scratch: &mut Vec<DeclarationId>| -> bool {
        if !raw.iter().copied().any(hidden) {
            return false;
        }
        scratch.clear();
        scratch.extend(raw.iter().copied().filter(|entry| !hidden(*entry)));
        true
    };
    let mut filtered = Vec::new();
    let mut merged: Vec<DeclarationId> = Vec::new();
    let mut is_first_scope = true;
    let document = document.or_else(|| {
        owner
            .and_then(|scope| declarations.get(scope.index()))
            .map(|scope| scope.document)
    });
    loop {
        record_lookup(work)?;
        if let (None, Some(document)) = (owner, document) {
            let library_roots = indexes.direct_names.library_root_candidates(document, name);
            if !library_roots.is_empty() {
                select_tier(&library_roots, candidates);
                return Ok(NameTier::Owned);
            }
        }
        if !is_first_scope || first_scope == FirstScopePolicy::OwnedThenInherited {
            let mut direct = indexes.direct_names.candidates(owner, name);
            if visible(direct, &mut filtered) {
                direct = &filtered;
            }
            if !direct.is_empty() {
                select_tier(direct, candidates);
                return Ok(NameTier::Owned);
            }
        }
        if let Some(inherited_index) = indexes.inherited_names {
            record_lookup(work)?;
            let mut inherited = inherited_index.candidates(owner, name);
            // A Redefinition is scoped from the general types' memberships, where the features
            // the owner redefines are still visible. Merging (rather than falling back when the
            // visible set is empty) keeps this lookup independent of which redefinitions have
            // settled, so `l2 :>> A::length; l1 :>> length;` cannot oscillate between passes.
            if is_first_scope && first_scope == FirstScopePolicy::InheritedOnly {
                let redefined = inherited_index.redefined_result_candidates(owner, name);
                if !redefined.is_empty() {
                    merged.clear();
                    merged.extend_from_slice(inherited);
                    merged.extend_from_slice(redefined);
                    merged.sort_unstable();
                    merged.dedup();
                    inherited = &merged;
                }
            }
            if excludes_usages_named_by_reference && visible(inherited, &mut filtered) {
                inherited = &filtered;
            }
            if !inherited.is_empty() {
                select_tier(inherited, candidates);
                return Ok(NameTier::Inherited);
            }
        }
        if let Some(imports) = indexes.effective_imports {
            record_lookup(work)?;
            let mut imported = imports.candidates(owner, name);
            if excludes_usages_named_by_reference && visible(imported, &mut filtered) {
                imported = &filtered;
            }
            if !imported.is_empty() {
                select_tier(imported, candidates);
                return Ok(NameTier::Imported);
            }
        }
        let Some(current) = owner else {
            return Ok(NameTier::None);
        };
        owner = declarations
            .get(current.index())
            .ok_or(ResolutionError::InvalidStorage)?
            .owner;
        is_first_scope = false;
    }
}
