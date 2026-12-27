//! Local patch: the filter conditions of a filtered import (`import X::*[@M]`, KerML 7.4.14
//! `FilterPackage`), settled at the publication barrier.
//!
//! Name resolution brings in every membership the unfiltered import would, so a member the filter
//! keeps resolves and nothing cascades. This rule then evaluates each import's bracketed
//! conditions over its candidates with the same evaluator a view's `expose X::**[@M]` uses, and
//! reports a simple name that reached a member only through filtered imports whose conditions
//! exclude it: the OMG pilot leaves such a name unresolved.
//!
//! An exclusion is reported only for conditions built from metadata tests (`@M`), Boolean
//! literals, `not`, `and` and `or`. A condition that compares metadata feature values can be false
//! because the value extraction found no value (it does not read every KerML metadata body yet),
//! so a member such a condition rejects stays imported without a diagnostic.
//!
//! The rule only decides what it can prove from settled facts. A condition that cannot be decided
//! for some candidate leaves that import's members all imported and reports
//! `unsupported_filtered_import` once, at the import. A name is reported only when its target is a
//! member of a package (not of a type, whose members can also arrive by inheritance), when no
//! scope on the reference's lexical chain owns it, and when no other import on that chain brings it
//! in, either unfiltered or through a filter that does not exclude it.

use std::collections::BTreeMap;

use crate::lower::facts::FilterForm;
use crate::lower::facts::FilterPredicate;
use crate::model::query::NamespaceAccess;
use crate::model::query::NamespaceMembers;
use crate::model::resolver::details::PredicateTruth;
use crate::model::resolver::SemanticModel;
use crate::model::DeclarationId;
use crate::model::DeclarationKind;
use crate::model::DocumentIdx;
use crate::model::ReferenceKind;
use crate::resolve::results::ResolutionError;
use crate::resolve::results::ResolutionStatus;
use crate::Diagnostic;
use crate::DiagnosticCode;
use crate::DiagnosticSeverity;

const IMPORT_KINDS: &[ReferenceKind] = &[
    ReferenceKind::NamespaceImport,
    ReferenceKind::MembershipImport,
    ReferenceKind::FilterImport,
];

/// What one resolved import brings in.
struct ImportCandidates {
    filtered: bool,
    /// Every candidate of the unfiltered import, with the filter's verdict (`True` when the
    /// import is not filtered).
    members: BTreeMap<DeclarationId, PredicateTruth>,
}

impl<D> SemanticModel<D> {
    /// Appends the filtered-import diagnostics of every import and simple-name reference authored
    /// in `document`.
    pub(crate) fn collect_filtered_import_rules(
        &self,
        document: DocumentIdx,
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), ResolutionError> {
        if !self
            .storage
            .references
            .iter()
            .any(|reference| reference.kind == ReferenceKind::FilterImport)
        {
            return Ok(());
        }
        let mut cache = BTreeMap::<DeclarationId, Option<ImportCandidates>>::new();
        // One warning per filtered import whose conditions cannot be decided for every candidate.
        for (index, reference) in self.storage.references.iter().enumerate() {
            if reference.kind != ReferenceKind::FilterImport || reference.flags.implied {
                continue;
            }
            let declaration = self
                .storage
                .declaration(reference.source)
                .ok_or(ResolutionError::InvalidStorage)?;
            if declaration.document != document {
                continue;
            }
            if !matches!(
                self.resolution.outcomes.get(index),
                Some(ResolutionStatus::Resolved(_))
            ) {
                continue;
            }
            let undecided = self
                .filtered_import_candidates(reference.source, &mut cache)
                .is_some_and(|candidates| {
                    candidates
                        .members
                        .values()
                        .any(|truth| matches!(truth, PredicateTruth::Indeterminate(_)))
                });
            if undecided {
                diagnostics.push(
                    self.reference_message_diagnostic(
                        reference,
                        DiagnosticCode::UnsupportedFilteredImport,
                        DiagnosticSeverity::Warning,
                        "The filter of this import cannot be decided for every member, so those \
                     members are imported unfiltered."
                            .to_string(),
                        None,
                    )?,
                );
            }
        }
        for (index, reference) in self.storage.references.iter().enumerate() {
            if reference.flags.implied || IMPORT_KINDS.contains(&reference.kind) {
                continue;
            }
            let Some(ResolutionStatus::Resolved(target)) =
                self.resolution.outcomes.get(index).copied()
            else {
                continue;
            };
            let Some(source) = self.storage.declaration(reference.source) else {
                return Err(ResolutionError::InvalidStorage);
            };
            // A filter's own metadata test is looked up from the import it belongs to.
            let own_filter = source.kind == DeclarationKind::Import;
            if source.document != document
                || (own_filter && reference.kind != ReferenceKind::FilterMetadataTest)
            {
                continue;
            }
            let simple = self
                .storage
                .paths
                .get(reference.path)
                .is_some_and(|(segments, rooted)| !rooted && segments.len() == 1);
            if !simple {
                continue;
            }
            let Some(member_owner) = self.storage.declaration(target).and_then(|d| d.owner) else {
                continue;
            };
            if self
                .storage
                .declaration(member_owner)
                .is_none_or(|owner| owner.kind != DeclarationKind::Package)
            {
                continue;
            }
            // The lexical chain the name was looked up through.
            let mut chain = Vec::new();
            let mut current = Some(reference.source);
            while let Some(scope) = current {
                chain.push(scope);
                current = self.storage.declaration(scope).and_then(|d| d.owner);
            }
            if chain.contains(&member_owner) {
                continue;
            }
            let mut excluded_by = None;
            let mut reachable = false;
            let mut only_through_own_import = false;
            'scopes: for scope in chain.iter().copied() {
                for import in self.child_declarations(scope).iter().copied() {
                    if self
                        .storage
                        .declaration(import)
                        .is_none_or(|d| d.kind != DeclarationKind::Import)
                    {
                        continue;
                    }
                    let Some(candidates) = self.filtered_import_candidates(import, &mut cache)
                    else {
                        continue;
                    };
                    // The memberships an import brings in are what its filter selects among, so
                    // they are not visible to the filter's own condition (the pilot leaves such a
                    // name unresolved).
                    if own_filter && import == reference.source {
                        only_through_own_import |= candidates.members.contains_key(&target);
                        continue;
                    }
                    match candidates.members.get(&target) {
                        None => {}
                        Some(PredicateTruth::False) if candidates.filtered => {
                            excluded_by.get_or_insert(import);
                        }
                        Some(_) => {
                            reachable = true;
                            break 'scopes;
                        }
                    }
                }
            }
            if reachable {
                continue;
            }
            if excluded_by.is_none() {
                if only_through_own_import {
                    diagnostics.push(self.reference_message_diagnostic(
                        reference,
                        DiagnosticCode::FilteredImportExcludesMember,
                        DiagnosticSeverity::Error,
                        format!(
                            "'{}' is visible to this filter only through the import it filters; \
                             import it separately.",
                            self.display_name(target)
                        ),
                        None,
                    )?);
                }
                continue;
            }
            diagnostics.push(self.reference_message_diagnostic(
                reference,
                DiagnosticCode::FilteredImportExcludesMember,
                DiagnosticSeverity::Error,
                format!(
                    "'{}' is visible here only through a filtered import whose condition \
                     excludes it.",
                    self.display_name(target)
                ),
                None,
            )?);
        }
        Ok(())
    }

    /// The candidates of the one resolved import reference `import` owns, with the filter's
    /// verdict for each, or `None` when the import did not resolve.
    fn filtered_import_candidates<'c>(
        &self,
        import: DeclarationId,
        cache: &'c mut BTreeMap<DeclarationId, Option<ImportCandidates>>,
    ) -> Option<&'c ImportCandidates> {
        cache
            .entry(import)
            .or_insert_with(|| self.compute_filtered_import_candidates(import))
            .as_ref()
    }

    fn compute_filtered_import_candidates(
        &self,
        import: DeclarationId,
    ) -> Option<ImportCandidates> {
        let references = self.authored_references(import, IMPORT_KINDS);
        let [(reference_id, reference)] = references.as_slice() else {
            return None;
        };
        let target = self.settled_target(*reference_id)?;
        let filtered = reference.kind == ReferenceKind::FilterImport;
        let wildcard = match reference.kind {
            ReferenceKind::NamespaceImport => true,
            ReferenceKind::FilterImport | ReferenceKind::MembershipImport => {
                reference.flags.wildcard
            }
            _ => return None,
        };
        let mut named = NamespaceMembers::default();
        if !wildcard {
            named.members.insert(target);
        }
        if wildcard || reference.flags.recursive {
            self.collect_namespace_members(
                target,
                reference.flags.recursive,
                NamespaceAccess::Import,
                &mut named,
            );
        }
        let members = named.members;
        let exclusion_is_reliable = self
            .expressions
            .filters_for(import)
            .iter()
            .filter(|filter| filter.form == FilterForm::Import)
            .all(|filter| metadata_tests_only(&filter.predicate));
        let members = members
            .into_iter()
            .map(|member| {
                let truth = if filtered {
                    match self.bracket_filter_truth(import, FilterForm::Import, member) {
                        PredicateTruth::False if !exclusion_is_reliable => PredicateTruth::True,
                        truth => truth,
                    }
                } else {
                    PredicateTruth::True
                };
                (member, truth)
            })
            .collect();
        Some(ImportCandidates { filtered, members })
    }
}

/// Whether a filter condition is decided by metadata tests and Boolean structure alone.
fn metadata_tests_only(predicate: &FilterPredicate) -> bool {
    match predicate {
        FilterPredicate::Boolean(_) | FilterPredicate::Metadata(_) => true,
        FilterPredicate::Not(operand) => metadata_tests_only(operand),
        FilterPredicate::And(left, right) | FilterPredicate::Or(left, right) => {
            metadata_tests_only(left) && metadata_tests_only(right)
        }
        FilterPredicate::Compare(..)
        | FilterPredicate::Truthy(_)
        | FilterPredicate::Unsupported => false,
    }
}
