//! SysML connection, flow and interface end rules, settled at the publication barrier.
//!
//! - SysML 8.3.? `validateConnectionDefinitionEndsAreUsages_` / `validateFlowDefinitionEndsAreUsages_`:
//!   every end feature of a connection (interface, allocation) or flow definition, owned or
//!   inherited, is a Usage. A definition that specializes a KerML association such as
//!   `Links::BinaryLink` without redefining its ends inherits plain KerML end features.
//! - `validateInterfaceDefinitionEnd_` / `validateInterfaceUsageEnd_`: every owned end of an
//!   interface definition or usage is a port.
//! - KerML 8.3.4.5.3 `validateConnectorRelatedFeatures` for SysML connection usages that author
//!   their ends, and for flows with a bare `from`/`to` end: a concrete connector relates at least
//!   two features.
//!
//! The operands are owned facts only: the canonical `Type::endFeature` row, declaration kinds and
//! ownership, and the authored end references. A specialization hierarchy that did not settle, an
//! end that is not a declaration of its own, or an end reference that did not settle leaves the
//! rule unanswered.

use crate::check::access::FlowEndForm;
use crate::lower::facts::OwnedEndFeature;
use crate::model::element_kind::element_kind;
use crate::model::query::ends::ConnectorEndSource;
use crate::model::resolver::SemanticModel;
use crate::model::DeclarationId;
use crate::model::DeclarationKind;
use crate::model::ReferenceKind;
use crate::resolve::is_usage_declaration;
use crate::resolve::results::ResolutionError;
use crate::Diagnostic;
use crate::DiagnosticCode;
use crate::DiagnosticSeverity;
use std::collections::BTreeSet;
use sysml_contract::ElementKind;

/// The references a SysML connection end names its connected feature with: a bare or `end ::>`
/// end (`ConnectorEnd`, `MemberAccessOperand` when dotted), or a keyworded `end part ::> x`
/// (`References`).
const CONNECTION_END_REFERENCE_KINDS: &[ReferenceKind] = &[
    ReferenceKind::ConnectorEnd,
    ReferenceKind::MemberAccessOperand,
    ReferenceKind::References,
];

/// The references a connection usage names its bare or dotted ends with (`connect a to b.c`).
const CONNECTION_USAGE_END_REFERENCE_KINDS: &[ReferenceKind] = &[
    ReferenceKind::ConnectorEnd,
    ReferenceKind::MemberAccessOperand,
];

impl<D> SemanticModel<D> {
    /// Appends the SysML connection-end diagnostics for `declared`.
    pub(crate) fn collect_connection_end_rules(
        &self,
        declared: &[DeclarationId],
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), ResolutionError> {
        for id in declared.iter().copied() {
            let declaration = self
                .storage
                .declaration(id)
                .ok_or(ResolutionError::InvalidStorage)?;
            match declaration.kind {
                DeclarationKind::ConnectionDefinition
                | DeclarationKind::InterfaceDefinition
                | DeclarationKind::AllocationDefinition => self.collect_ends_are_usages(
                    id,
                    DiagnosticCode::ConnectionDefinitionEndNotUsage,
                    diagnostics,
                )?,
                DeclarationKind::FlowDefinition => self.collect_ends_are_usages(
                    id,
                    DiagnosticCode::FlowDefinitionEndNotUsage,
                    diagnostics,
                )?,
                _ => {}
            }
            // A named connection end is lowered as a connection usage of its own; it is an end of
            // the connector, not a connector.
            if matches!(
                declaration.kind,
                DeclarationKind::ConnectionUsage | DeclarationKind::InterfaceUsage
            ) && !self.is_end_feature(id)
            {
                self.collect_connection_usage_related_features(id, diagnostics)?;
            }
            if declaration.kind == DeclarationKind::Allocate && !self.is_end_feature(id) {
                self.collect_allocation_is_binary(id, diagnostics)?;
            }
            // SysML 8.2.2.13.1 `ConnectorEnd`: an end owns a ReferenceSubsetting, whose
            // `referencedFeature` is a Feature (KerML 8.3.3.3.9), so `connect A to b` cannot name
            // a definition. An interface end is judged by the stricter port rule below, a binding
            // by `binding_end_not_feature`, and a declared end (`a ::> A`) as the reference
            // subsetting it spells.
            if !matches!(
                declaration.kind,
                DeclarationKind::InterfaceUsage
                    | DeclarationKind::Bind
                    | DeclarationKind::KermlBinding
            ) && !self.is_end_feature(id)
            {
                self.collect_target_kind(
                    id,
                    &[
                        ReferenceKind::ConnectorEnd,
                        ReferenceKind::AllocateSource,
                        ReferenceKind::AllocateTarget,
                        ReferenceKind::Succession,
                        ReferenceKind::ThenTarget,
                        ReferenceKind::InitialState,
                    ],
                    |kind| element_kind(kind).conforms_to(ElementKind::Feature),
                    DiagnosticCode::ConnectorEndNotFeature,
                    DiagnosticSeverity::Error,
                    diagnostics,
                )?;
            }
            // KerML `validateConnectorRelatedFeatures` for a flow with a bare `from`/`to` end:
            // its FlowEnd subsets nothing, so the flow relates fewer than two features.
            if matches!(
                declaration.kind,
                DeclarationKind::Flow | DeclarationKind::SuccessionFlow
            ) && self
                .authored_references(id, &[ReferenceKind::FlowSource, ReferenceKind::FlowTarget])
                .into_iter()
                .any(|(_, reference)| {
                    matches!(self.flow_end_form(id, reference), FlowEndForm::Bare)
                })
            {
                diagnostics.push(self.declaration_diagnostic(
                    id,
                    DiagnosticCode::ConnectorRelatedFeaturesInsufficient,
                    DiagnosticSeverity::Error,
                )?);
            }
            if declaration.kind == DeclarationKind::Flow {
                self.collect_endless_flow_typed_by_ended_definition(id, diagnostics)?;
            }
            // An owned end of an interface definition or usage must be a port.
            let owner_kind = declaration.owner.and_then(|owner| self.kind_of(owner));
            let code = match owner_kind {
                Some(DeclarationKind::InterfaceDefinition) => {
                    Some(DiagnosticCode::InterfaceDefinitionEndNotPort)
                }
                Some(DeclarationKind::InterfaceUsage) => {
                    Some(DiagnosticCode::InterfaceUsageEndNotPort)
                }
                _ => None,
            };
            if let Some(code) = code {
                if self.is_end_other_than_port(id) {
                    diagnostics.push(self.declaration_diagnostic(
                        id,
                        code,
                        DiagnosticSeverity::Error,
                    )?);
                }
            }
        }
        Ok(())
    }

    /// Whether this is an end declared as a usage of a kind that is not a port: `end part x ::> y;`.
    fn is_end_other_than_port(&self, id: DeclarationId) -> bool {
        self.is_end_feature(id)
            && self.kind_of(id).is_some_and(|kind| {
                is_usage_declaration(kind)
                    && !element_kind(kind).conforms_to(ElementKind::PortUsage)
            })
    }

    /// KerML 8.3.4.5.3 `validateConnectorBinarySpecialization` for an allocation usage: "an
    /// allocation is always binary, having exactly two end features" (SysML 7.15.2), because every
    /// one specializes `Allocations::allocations`, a `BinaryConnection`. `allocate (a, b);` fits
    /// the n-ary notation, `allocate (a, b, c);` does not fit the rule.
    fn collect_allocation_is_binary(
        &self,
        allocation: DeclarationId,
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), ResolutionError> {
        let bare = self
            .authored_references(
                allocation,
                &[ReferenceKind::AllocateSource, ReferenceKind::AllocateTarget],
            )
            .len();
        let named = self
            .storage
            .owned_end_features(allocation)
            .iter()
            .filter(|record| !matches!(record.end, OwnedEndFeature::Bare(_)))
            .count();
        let ends = bare.saturating_add(named);
        if ends > 2 {
            diagnostics.push(self.declaration_message_diagnostic(
                allocation,
                DiagnosticCode::InvalidBinaryConnectionLikeEndCount,
                DiagnosticSeverity::Error,
                Some(format!(
                    "An allocation relates exactly two features, and this one relates {ends}."
                )),
            )?);
        }
        Ok(())
    }

    /// `checkEndsAreUsages`: reported on each owned end that is not a Usage, or on the definition
    /// when every such end is inherited.
    fn collect_ends_are_usages(
        &self,
        definition: DeclarationId,
        code: DiagnosticCode,
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), ResolutionError> {
        if self.specialization_hierarchy_is_unsettled(definition)
            || self.contains_recovery(definition)?
        {
            return Ok(());
        }
        let mut not_usage = Vec::new();
        for end in self.types.end_features(definition) {
            let OwnedEndFeature::Declared(end) = end else {
                return Ok(());
            };
            let kind = self.kind_of(end).ok_or(ResolutionError::InvalidStorage)?;
            if !is_usage_declaration(kind) {
                not_usage.push(end);
            }
        }
        if not_usage.is_empty() {
            return Ok(());
        }
        let owned = not_usage
            .iter()
            .copied()
            .filter(|end| {
                self.storage.declaration(*end).and_then(|value| value.owner) == Some(definition)
            })
            .collect::<Vec<_>>();
        if owned.is_empty() {
            diagnostics.push(self.declaration_diagnostic(
                definition,
                code,
                DiagnosticSeverity::Error,
            )?);
        } else {
            for end in owned {
                diagnostics.push(self.declaration_diagnostic(
                    end,
                    code.clone(),
                    DiagnosticSeverity::Error,
                )?);
            }
        }
        Ok(())
    }

    /// KerML 8.3.4.5.3 `validateConnectorBinarySpecialization` for a flow that owns no flow
    /// ends: a message (`message m : Fd from a.e to b.e;`, whose `from`/`to` name event
    /// occurrences, not flow ends, SysML 8.4.12.2) or a flow with neither `from` nor `to`. Such a
    /// flow inherits every end of its flow definition unredefined, on top of the two ends of the
    /// binary `Flows::Message` it specializes, so a definition with ends of its own gives it more
    /// than two ("a FlowUsage [considered a message] should only be defined by FlowDefinitions
    /// that are abstract and have no flowEnds", SysML 7.16.2).
    ///
    /// Only the ends the definition authors, or inherits along subclassifications it authors, are
    /// counted; the library flow definitions' own ends are the binary pair itself.
    fn collect_endless_flow_typed_by_ended_definition(
        &self,
        flow: DeclarationId,
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), ResolutionError> {
        let facts = self
            .storage
            .declaration_facts(flow)
            .ok_or(ResolutionError::InvalidStorage)?;
        let owns_flow_ends = !facts.is_message
            && !self
                .authored_references(
                    flow,
                    &[ReferenceKind::FlowSource, ReferenceKind::FlowTarget],
                )
                .is_empty();
        // A flow that declares its own ends (`message m : F { end a; end b; }`, the library's
        // `flows`) is checked through those ends, not through its definition's.
        let declares_ends = self.types.end_features(flow).any(|end| {
            matches!(end, OwnedEndFeature::Declared(end)
                if self.storage.declaration(end).and_then(|record| record.owner) == Some(flow))
        });
        if owns_flow_ends
            || declares_ends
            || self.contains_recovery(flow)?
            || self.specialization_hierarchy_is_unsettled(flow)
        {
            return Ok(());
        }
        for (reference, _) in self.authored_references(flow, &[ReferenceKind::FeatureTyping]) {
            let Some(definition) = self.settled_target(reference) else {
                return Ok(());
            };
            if self.kind_of(definition) != Some(DeclarationKind::FlowDefinition)
                || self.specialization_hierarchy_is_unsettled(definition)
            {
                continue;
            }
            // The definition and every general it reaches through authored subclassifications.
            let mut authored_generals = vec![definition];
            let mut pending = vec![definition];
            while let Some(current) = pending.pop() {
                for (general, _) in
                    self.authored_references(current, &[ReferenceKind::Subclassification])
                {
                    let Some(general) = self.settled_target(general) else {
                        return Ok(());
                    };
                    if !authored_generals.contains(&general) {
                        authored_generals.push(general);
                        pending.push(general);
                    }
                }
            }
            // Only an original end a flow definition adds counts: the library's `Message` ends
            // are `Transfer`'s own `source`/`target`, which the usage's ends redefine, and an end
            // that redefines another (`end occurrence source :>> Flow::source`) adds none.
            let authored_end = self.types.end_features(definition).any(|end| {
                let OwnedEndFeature::Declared(end) = end else {
                    return false;
                };
                self.storage
                    .declaration(end)
                    .and_then(|record| record.owner)
                    .is_some_and(|owner| {
                        authored_generals.contains(&owner)
                            && self.kind_of(owner) == Some(DeclarationKind::FlowDefinition)
                    })
                    && self
                        .authored_references(end, &[ReferenceKind::Redefinition])
                        .is_empty()
            });
            if authored_end {
                let mut diagnostic = self.declaration_diagnostic(
                    flow,
                    DiagnosticCode::InvalidBinaryConnectionLikeEndCount,
                    DiagnosticSeverity::Error,
                )?;
                diagnostic.related = Box::from([self.related_declaration(
                    definition,
                    crate::check::conformance::RELATED_DECLARED,
                )?]);
                diagnostics.push(diagnostic);
                return Ok(());
            }
        }
        Ok(())
    }

    /// `validateConnectorRelatedFeatures` for a SysML connection or interface usage: a concrete
    /// one relates at least two features, through `connect` or through ends that name a feature
    /// (`connection { end ::> a; end ::> b; }`), of its own or of a connector it specializes. A
    /// usage that names none -- `connection c;`, `connection c : Link;`, or ends bound with `=` --
    /// relates none, and the Pilot reports it.
    fn collect_connection_usage_related_features(
        &self,
        usage: DeclarationId,
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), ResolutionError> {
        let facts = self
            .storage
            .declaration_facts(usage)
            .ok_or(ResolutionError::InvalidStorage)?;
        let kind = self.kind_of(usage).ok_or(ResolutionError::InvalidStorage)?;
        if facts.modifiers.effectively_abstract(kind) || self.contains_recovery(usage)? {
            return Ok(());
        }
        let ends = self.owned_connection_ends(usage);
        if ends.contains(&Some(false)) {
            return Ok(());
        }
        // SysML 8.3.25 `validateInterfaceUsageEnd`: the ends of an interface usage are ports, so
        // `interface i connect a to b;` connects ports. A connected feature that is not a port
        // makes the end a port usage typed by a non-port (the Pilot's validatePortUsageType).
        if kind == DeclarationKind::InterfaceUsage {
            for source in self.connector_end_sources(usage) {
                let reference = match source {
                    ConnectorEndSource::Bare(reference) => reference,
                    // `end part x ::> y;` is reported by its own kind.
                    ConnectorEndSource::Declared {
                        declaration,
                        reference: Some(reference),
                    } if !self.is_end_other_than_port(declaration) => reference,
                    ConnectorEndSource::Declared { .. } => continue,
                };
                if self
                    .settled_target(reference)
                    .and_then(|target| self.kind_of(target))
                    .is_some_and(|target| target != DeclarationKind::PortUsage)
                {
                    let authored = self
                        .storage
                        .references
                        .get(reference.index())
                        .ok_or(ResolutionError::InvalidStorage)?;
                    diagnostics.push(self.reference_diagnostic(
                        authored,
                        DiagnosticCode::InterfaceUsageEndNotPort,
                        DiagnosticSeverity::Error,
                        None,
                    )?);
                }
            }
        }
        // KerML 8.3.4.5.3 `validateConnectorBinarySpecialization`: a connector typed by a binary
        // association (`Links::BinaryLink` or a definition specializing it) has two ends.
        if ends.len() > 2
            && !self.specialization_hierarchy_is_unsettled(usage)
            && self.types.specializes_binary_link(usage) == Some(true)
        {
            diagnostics.push(self.declaration_diagnostic(
                usage,
                DiagnosticCode::InvalidBinaryConnectionLikeEndCount,
                DiagnosticSeverity::Error,
            )?);
        }
        // `connectorEnd` is every end of the connector, owned or inherited (KerML 7.4.6.2), so
        // `interface :>> joint;` relates what `joint` connects.
        let Some(ends) = self.connection_ends(usage, &mut BTreeSet::new())? else {
            return Ok(());
        };
        if ends.contains(&Some(false)) {
            return Ok(());
        }
        let related = ends.iter().filter(|end| **end == Some(true)).count();
        if related < 2 {
            diagnostics.push(self.declaration_diagnostic(
                usage,
                DiagnosticCode::ConnectorRelatedFeaturesInsufficient,
                DiagnosticSeverity::Error,
            )?);
        }
        Ok(())
    }

    /// The ends `connector` authors, in position order: whether the feature each one names
    /// settled, or `None` for an end that names no feature, which relates none but is still an end.
    fn owned_connection_ends(&self, connector: DeclarationId) -> Vec<Option<bool>> {
        // Bare ends are references of the connector itself. A `References` reference there is the
        // connector's own reference subsetting (`connection c references base;`), not an end.
        let mut ends = self
            .authored_references(connector, CONNECTION_USAGE_END_REFERENCE_KINDS)
            .into_iter()
            .map(|(reference, _)| Some(self.settled_target(reference).is_some()))
            .collect::<Vec<_>>();
        for record in self.storage.owned_end_features(connector) {
            let OwnedEndFeature::Declared(end) = record.end else {
                continue;
            };
            let references = self.authored_references(end, CONNECTION_END_REFERENCE_KINDS);
            if references.is_empty() {
                ends.push(None);
            }
            ends.extend(
                references
                    .into_iter()
                    .map(|(reference, _)| Some(self.settled_target(reference).is_some())),
            );
        }
        ends
    }

    /// [`Self::owned_connection_ends`] of `connector` with the ones it inherits, or `None` when
    /// recovery or an unsettled specialization hides some.
    ///
    /// An owned end redefines the inherited end at its own position (KerML 8.3.3.3.4) and any other
    /// it names (`end :>> b ::> x;`), and a redefined end is not inherited.
    fn connection_ends(
        &self,
        connector: DeclarationId,
        visited: &mut BTreeSet<DeclarationId>,
    ) -> Result<Option<Vec<Option<bool>>>, ResolutionError> {
        if !visited.insert(connector) {
            return Ok(Some(Vec::new()));
        }
        if self.contains_recovery(connector)?
            || self.specialization_hierarchy_is_unsettled(connector)
        {
            return Ok(None);
        }
        let mut ends = self.owned_connection_ends(connector);
        let owned = ends.len();
        let redefined = self
            .storage
            .owned_end_features(connector)
            .iter()
            .filter_map(|record| match record.end {
                OwnedEndFeature::Declared(end) => Some(end),
                OwnedEndFeature::Bare(_) | OwnedEndFeature::Flow { .. } => None,
            })
            .flat_map(|end| self.settled_targets(end, &[ReferenceKind::Redefinition]))
            .filter_map(|target| self.end_position(target))
            .collect::<BTreeSet<_>>();
        for general in self.types.ordered_generals(connector) {
            let Some(inherited) = self.connection_ends(*general, visited)? else {
                return Ok(None);
            };
            ends.extend(
                inherited
                    .into_iter()
                    .enumerate()
                    .filter(|(position, _)| *position >= owned && !redefined.contains(position))
                    .map(|(_, end)| end),
            );
        }
        Ok(Some(ends))
    }
}
