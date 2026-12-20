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
use crate::model::resolver::SemanticModel;
use crate::model::DeclarationId;
use crate::model::DeclarationKind;
use crate::model::ReferenceKind;
use crate::resolve::is_usage_declaration;
use crate::resolve::results::ResolutionError;
use crate::Diagnostic;
use crate::DiagnosticCode;
use crate::DiagnosticSeverity;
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
                if self.is_end_feature(id)
                    && is_usage_declaration(declaration.kind)
                    && !element_kind(declaration.kind).conforms_to(ElementKind::PortUsage)
                {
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

    /// `validateConnectorRelatedFeatures` for a SysML connection or interface usage: a concrete
    /// one relates at least two features, through `connect` or through ends that name a feature
    /// (`connection { end ::> a; end ::> b; }`). A usage that names none -- `connection c;`,
    /// `connection c : Link;`, or ends bound with `=` -- relates none, and the Pilot reports it.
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
        // Every authored end reference, bare or on a declared end, and whether each settled. A
        // `References` reference on the usage itself is its own reference subsetting
        // (`connection c references base;`), not an end.
        let mut ends: Vec<Option<bool>> = self
            .authored_references(usage, CONNECTION_USAGE_END_REFERENCE_KINDS)
            .into_iter()
            .map(|(reference, _)| Some(self.settled_target(reference).is_some()))
            .collect();
        for record in self.storage.owned_end_features(usage) {
            let OwnedEndFeature::Declared(end) = record.end else {
                continue;
            };
            let references = self.authored_references(end, CONNECTION_END_REFERENCE_KINDS);
            if references.is_empty() {
                // An end that names no feature relates none, but it is still an authored end.
                ends.push(None);
            }
            ends.extend(
                references
                    .into_iter()
                    .map(|(reference, _)| Some(self.settled_target(reference).is_some())),
            );
        }
        if ends.contains(&Some(false)) {
            return Ok(());
        }
        // SysML 8.3.25 `validateInterfaceUsageEnd`: the ends of an interface usage are ports, so
        // `interface i connect a to b;` connects ports. A connected feature that is not a port
        // makes the end a port usage typed by a non-port (the Pilot's validatePortUsageType).
        if kind == DeclarationKind::InterfaceUsage {
            for (reference, authored) in
                self.authored_references(usage, CONNECTION_USAGE_END_REFERENCE_KINDS)
            {
                if self
                    .settled_target(reference)
                    .and_then(|target| self.kind_of(target))
                    .is_some_and(|target| target != DeclarationKind::PortUsage)
                {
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
}
