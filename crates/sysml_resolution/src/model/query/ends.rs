//! KerML `Connector::relatedFeature`, derived once from the canonical owned end collection.

use std::collections::BTreeSet;

use crate::index::types::ScopeBits;
use crate::lower::facts::OwnedEndFeature;
use crate::model::resolver::SemanticModel;
use crate::model::{AuthoredReferenceId, DeclarationId, ReferenceKind};
use crate::resolve::end_features::end_reference;
pub(crate) use crate::resolve::end_features::EndRelatedFeature;

pub(crate) enum ConnectorEndSource {
    Bare(AuthoredReferenceId),
    Declared {
        declaration: DeclarationId,
        reference: Option<AuthoredReferenceId>,
    },
}

impl<D> SemanticModel<D> {
    /// The `relatedFeature` member one owned connector end contributes.
    ///
    /// Delegates to the single derivation in [`crate::resolve::end_features::end_related_feature`],
    /// supplying the published outgoing-reference index.
    pub(crate) fn end_related_feature(&self, end: OwnedEndFeature) -> EndRelatedFeature {
        crate::resolve::end_features::end_related_feature(
            &self.storage,
            &self.resolution,
            end,
            |declaration| self.outgoing_reference_ids(declaration).iter().copied(),
        )
    }

    /// Wired ends retain their authored reference order, followed by unwired declarations.
    pub(crate) fn connector_end_sources(
        &self,
        connector: DeclarationId,
    ) -> Vec<ConnectorEndSource> {
        let mut wired = Vec::new();
        // Bare SysML ends are published as references on the connector itself.
        for &id in self.outgoing_reference_ids(connector) {
            if self
                .storage
                .references
                .get(id.index())
                .is_some_and(|reference| {
                    matches!(
                        reference.kind,
                        ReferenceKind::ConnectorEnd | ReferenceKind::MemberAccessOperand
                    )
                })
            {
                wired.push((id, ConnectorEndSource::Bare(id)));
            }
        }
        let mut unwired = Vec::new();
        for record in self.storage.owned_end_features(connector) {
            let OwnedEndFeature::Declared(declaration) = record.end else {
                continue;
            };
            let reference = end_reference(&self.storage, record.end, |source| {
                self.outgoing_reference_ids(source).iter().copied()
            });
            let source = ConnectorEndSource::Declared {
                declaration,
                reference,
            };
            if let Some(id) = reference {
                wired.push((id, source));
            } else {
                unwired.push(source);
            }
        }
        wired.sort_by_key(|(id, _)| id.index());
        wired
            .into_iter()
            .map(|(_, source)| source)
            .chain(unwired)
            .collect()
    }

    /// The reference that names what `connector` connects at `end`, an end of its own or one it
    /// inherits or redefines. Ends redefine each other by position (KerML 8.3.3.3.4), and one
    /// written without a name (`connect a to b`) is only its reference.
    pub(crate) fn connected_feature_reference(
        &self,
        connector: DeclarationId,
        end: DeclarationId,
    ) -> Option<AuthoredReferenceId> {
        let owner = self.storage.declaration(end)?.owner?;
        let position = self
            .types
            .end_features(owner)
            .position(|other| matches!(other, OwnedEndFeature::Declared(id) if id == end))?;
        let connected = |connector: DeclarationId| {
            self.connector_end_sources(connector)
                .into_iter()
                .enumerate()
                .find_map(|(index, source)| match source {
                    ConnectorEndSource::Bare(reference) => (index == position).then_some(reference),
                    ConnectorEndSource::Declared {
                        declaration,
                        reference,
                    } => {
                        let authored = self
                            .storage
                            .declaration_facts(declaration)
                            .and_then(|facts| facts.positional_end)
                            .and_then(|position| usize::try_from(position).ok());
                        (declaration == end || authored.unwrap_or(index) == position)
                            .then(|| reference.or_else(|| self.allocated_ends(declaration).next()))
                            .flatten()
                    }
                })
                .or_else(|| self.allocated_ends(connector).nth(position))
        };
        connected(connector).or_else(|| {
            // A connector that writes no ends has those of the one connector it specializes.
            let inherited = self
                .types
                .specialization()
                .ancestors_in_scope(connector, ScopeBits::AnySpecialization)
                .filter_map(connected)
                .collect::<BTreeSet<_>>();
            match inherited.into_iter().collect::<Vec<_>>()[..] {
                [reference] => Some(reference),
                _ => None,
            }
        })
    }

    /// What `owner`, an allocation or one of its named ends, allocates: `allocate a to b` has
    /// reference kinds of its own.
    fn allocated_ends(
        &self,
        owner: DeclarationId,
    ) -> impl Iterator<Item = AuthoredReferenceId> + '_ {
        self.outgoing_reference_ids(owner)
            .iter()
            .copied()
            .filter(|id| {
                self.storage
                    .references
                    .get(id.index())
                    .is_some_and(|reference| {
                        matches!(
                            reference.kind,
                            ReferenceKind::AllocateSource | ReferenceKind::AllocateTarget
                        )
                    })
            })
    }
}
