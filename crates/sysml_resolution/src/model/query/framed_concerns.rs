//! Which concerns a requirement frames (SysML 8.3.21.5 `FramedConcernMembership`).

use std::collections::BTreeSet;

use sysml_contract::ElementKind;

use crate::model::element_kind::element_kind;
use crate::model::resolver::ResolvedSemanticModel;
use crate::model::{DeclarationId, DeclarationKind, ReferenceKind};
use crate::{MembershipRole, RelationshipProvenance, SourceLocation, SymbolId};

/// A framed concern of `requirement`, directed to a concern it is a case of.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct FramedConcern {
    /// The framed concern usage, which may be inherited from a general requirement.
    pub(crate) identity: SymbolId,
    pub(crate) requirement: SymbolId,
    pub(crate) concern: SymbolId,
    /// Whether the requirement itself declares `frame c;` and `concern` is that `c`: the
    /// `referencedConcern` of the membership, which a `frame-edge` points at (SysML 8.2.3.21).
    pub(crate) referenced: bool,
    pub(crate) provenance: RelationshipProvenance,
    pub(crate) location: SourceLocation,
}

impl ResolvedSemanticModel {
    /// How the requirements in `elements` frame the concerns in `elements`.
    ///
    /// `framedConcern` selects from `featureMembership`, so an inherited frame counts unless the
    /// requirement redefines it (SysML 8.3.21.8, 8.3.21.9). A framed concern usage is a concern of its own; what it
    /// specializes says which concern the author means: its definition in `frame concern c : C;`,
    /// the referenced usage in `frame c;`. Of those generalizations the nearest one in `elements`
    /// is related, so that `frame c;` still leads to `C` where `c : C` is not among them.
    pub(crate) fn framed_concerns_among(
        &self,
        elements: &BTreeSet<SymbolId>,
    ) -> Vec<FramedConcern> {
        let mut inherited = self.inherited_feature_queries();
        let mut values = Vec::new();
        for requirement in elements {
            let Some(declaration) = self.declaration_of(*requirement) else {
                continue;
            };
            if !self.kind_of(declaration).is_some_and(|kind| {
                let kind = element_kind(kind);
                kind.conforms_to(ElementKind::RequirementDefinition)
                    || kind.conforms_to(ElementKind::RequirementUsage)
            }) {
                continue;
            }
            let owned = self
                .owned_feature_members(declaration)
                .into_iter()
                .map(|member| (member, RelationshipProvenance::Authored));
            let general = inherited
                .members(declaration)
                .into_iter()
                .map(|member| (member, RelationshipProvenance::Implied));
            for (frame, provenance) in owned.chain(general) {
                if self.effective_membership_role(frame) != Some(MembershipRole::FramedConcern) {
                    continue;
                }
                let (Some(identity), Some(location)) =
                    (self.symbol_id(frame), self.source_location(frame))
                else {
                    continue;
                };
                let reference = self
                    .authored_references(frame, &[ReferenceKind::References])
                    .first()
                    .and_then(|(reference, _)| self.settled_target(*reference))
                    .and_then(|target| self.symbol_id(target));
                values.extend(
                    self.nearest_concerns(frame, elements)
                        .into_iter()
                        .map(|concern| FramedConcern {
                            identity,
                            requirement: *requirement,
                            concern,
                            referenced: provenance == RelationshipProvenance::Authored
                                && reference == Some(concern),
                            provenance,
                            location,
                        }),
                );
            }
        }
        values
    }

    /// The concerns in `elements` that `frame` specializes with no other one in between.
    fn nearest_concerns(
        &self,
        frame: DeclarationId,
        elements: &BTreeSet<SymbolId>,
    ) -> Vec<SymbolId> {
        let mut visited = BTreeSet::from([frame]);
        let mut pending = vec![frame];
        let mut concerns = Vec::new();
        while let Some(current) = pending.pop() {
            for general in self.types.ordered_generals(current) {
                if !visited.insert(*general) {
                    continue;
                }
                let shown = matches!(
                    self.kind_of(*general),
                    Some(DeclarationKind::ConcernDefinition | DeclarationKind::ConcernUsage)
                )
                .then(|| self.symbol_id(*general))
                .flatten()
                .filter(|symbol| elements.contains(symbol));
                match shown {
                    Some(symbol) => concerns.push(symbol),
                    None => pending.push(*general),
                }
            }
        }
        concerns
    }
}
