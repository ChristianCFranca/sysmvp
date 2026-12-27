//! Which requirements a verification case verifies through what it inherits (SysML 8.3.24.3 and
//! 8.3.24.4 `verifiedRequirement`).

use std::collections::BTreeSet;

use crate::model::resolver::ResolvedSemanticModel;
use crate::model::DeclarationKind;
use crate::{SourceLocation, SymbolId};

/// A `verify` member that `verification_case` has without declaring it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct InheritedVerification {
    /// The `verify` member, declared by a case that `verification_case` specializes.
    pub(crate) identity: SymbolId,
    pub(crate) verification_case: SymbolId,
    pub(crate) requirement: SymbolId,
    pub(crate) location: SourceLocation,
}

impl ResolvedSemanticModel {
    /// The verifications the cases in `elements` inherit. The ones a case declares itself are
    /// `requirement_verifications`.
    pub(crate) fn inherited_verifications_among(
        &self,
        elements: &BTreeSet<SymbolId>,
    ) -> Vec<InheritedVerification> {
        let mut values = Vec::new();
        for case in elements {
            let Some(declaration) = self.declaration_of(*case) else {
                continue;
            };
            if !matches!(
                self.kind_of(declaration),
                Some(
                    DeclarationKind::VerificationCaseDefinition
                        | DeclarationKind::VerificationCaseUsage
                )
            ) {
                continue;
            }
            for (member, requirement) in self.requirement_verification_members(declaration) {
                let declaring_case = self
                    .storage
                    .declaration(member)
                    .and_then(|member| member.owner)
                    .and_then(|objective| self.storage.declaration(objective))
                    .and_then(|objective| objective.owner);
                if declaring_case == Some(declaration) {
                    continue;
                }
                let (Some(identity), Some(location)) =
                    (self.symbol_id(member), self.source_location(member))
                else {
                    continue;
                };
                values.push(InheritedVerification {
                    identity,
                    verification_case: *case,
                    requirement,
                    location,
                });
            }
        }
        values
    }
}
