//! KerML `Connector::relatedFeature`, derived once from the canonical owned end collection.

use std::collections::BTreeSet;

use super::connector_kind;
use crate::connection_query::{ConnectorEndpoint, PublishedConnector};
use crate::index::types::ScopeBits;
use crate::lower::facts::OwnedEndFeature;
use crate::model::resolver::SemanticModel;
use crate::model::{AuthoredReferenceId, DeclarationId, ReferenceKind};
use crate::resolve::end_features::end_reference;
pub(crate) use crate::resolve::end_features::EndRelatedFeature;
use crate::SymbolId;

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

    /// The connector whose ends `symbol` has when it connects nothing itself (`interface :>> joint;`):
    /// the nearest one it specializes that does (KerML 7.4.6.2). `None` when several do.
    pub(crate) fn connector_with_inherited_ends(
        &self,
        symbol: SymbolId,
    ) -> Option<PublishedConnector> {
        let connected = |declaration: DeclarationId| {
            let record = self.storage.declaration(declaration)?;
            let connector =
                self.project_connector(declaration, record, connector_kind(record.kind)?)?;
            connector
                .ends
                .iter()
                .any(|end| end.endpoint != ConnectorEndpoint::Unconnected)
                .then_some(connector)
        };
        let declaration = self.declaration_of(symbol)?;
        if connected(declaration).is_some() {
            return None;
        }
        let specialization = self.types.specialization();
        let generals = specialization
            .ancestors_in_scope(declaration, ScopeBits::AnySpecialization)
            .filter_map(|general| Some((general, connected(general)?)))
            .collect::<Vec<_>>();
        let mut nearest = generals.iter().filter(|(general, _)| {
            !generals.iter().any(|(other, _)| {
                specialization
                    .ancestors_in_scope(*other, ScopeBits::AnySpecialization)
                    .any(|above| above == *general)
            })
        });
        match (nearest.next(), nearest.next()) {
            (Some((_, connector)), None) => Some(connector.clone()),
            _ => None,
        }
    }

    /// The position of an end feature among the ends of the type that owns it.
    pub(crate) fn end_position(&self, end: DeclarationId) -> Option<usize> {
        let owner = self.storage.declaration(end)?.owner?;
        self.types
            .end_features(owner)
            .position(|other| other == OwnedEndFeature::Declared(end))
    }

    /// [`Self::end_position`] of a published symbol, or `None` for one that is no end.
    pub(crate) fn connector_end_position(&self, end: SymbolId) -> Option<usize> {
        self.end_position(self.declaration_of(end)?)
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
