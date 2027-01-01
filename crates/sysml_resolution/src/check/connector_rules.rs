//! Connector, flow and satisfy rules that the specification states in prose.
//!
//! - KerML 7.4.6.1: "a feature typed by data types can only be bound to another feature typed by
//!   data types", because the interpretations of data types and classes are disjoint. A binding
//!   whose one side is typed only by data types and whose other side is typed only by classes can
//!   never hold.
//! - KerML 7.4.6.2: in the `connect` notation the ends are declared in order from source to
//!   target, so "the association end names given must match those from the type in the order
//!   they are declared for that type".
//! - SysML 7.16.1: a flow transfers values "between the values of the interacting usages, which
//!   must be occurrences". In `flow from a.x to b.y` the interacting usages are `a` and `b`, the
//!   chain prefixes; a prefix typed only by data types is not an occurrence.
//! - SysML 7.21.4: "A satisfy requirement usage can be declared without an explicit satisfying
//!   feature if it is nested in definition or usage." A `satisfy` without `by` directly in a
//!   package has no subject to default to.
//!
//! A reference that did not settle, or a feature whose types are not all known, leaves its rule
//! unanswered.

use crate::lower::facts::OwnedEndFeature;
use crate::model::element_kind::element_kind;
use crate::model::resolver::SemanticModel;
use crate::model::DeclarationId;
use crate::model::DeclarationKind;
use crate::model::ReferenceKind;
use crate::resolve::results::ResolutionError;
use crate::resolve::results::ResolutionStatus;
use crate::Diagnostic;
use crate::DiagnosticCode;
use crate::DiagnosticSeverity;
use sysml_contract::ElementKind;

const RELATED_DATA_SIDE: &str = "Typed by data types";
const RELATED_CLASS_SIDE: &str = "Typed by classes";
const RELATED_TYPE_END: &str = "End declared here";

/// Which family of classifiers types a feature, when one family types it entirely.
#[derive(Clone, Copy, PartialEq, Eq)]
enum TypeFamily {
    DataTypes,
    Classes,
}

impl<D> SemanticModel<D> {
    /// Appends the connector, flow and satisfy rules of `declared`.
    pub(crate) fn collect_connector_prose_rules(
        &self,
        declared: &[DeclarationId],
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), ResolutionError> {
        for id in declared.iter().copied() {
            let Some(kind) = self.kind_of(id) else {
                continue;
            };
            match kind {
                DeclarationKind::Bind | DeclarationKind::KermlBinding => {
                    self.collect_binding_type_families(id, diagnostics)?;
                }
                DeclarationKind::Flow | DeclarationKind::SuccessionFlow => {
                    self.collect_flow_ends_are_occurrences(id, diagnostics)?;
                }
                DeclarationKind::Satisfy => {
                    self.collect_package_satisfy_without_subject(id, diagnostics)?;
                }
                DeclarationKind::TerminateActionUsage => {
                    self.collect_terminate_target_is_occurrence(id, diagnostics)?;
                }
                _ => {}
            }
            if element_kind(kind).conforms_to(ElementKind::ConnectionUsage) {
                self.collect_connect_end_names(id, diagnostics)?;
            }
        }
        Ok(())
    }

    /// The family that types `feature` entirely, or `None` when it has no known types or mixes
    /// families.
    fn type_family(&self, feature: DeclarationId) -> Result<Option<TypeFamily>, ResolutionError> {
        let types = self.types.feature_types(feature);
        if types.is_empty() {
            return Ok(None);
        }
        let mut family = None;
        for target in types {
            let kind = self.metaclass(target)?;
            let this = if kind.conforms_to(ElementKind::DataType) {
                TypeFamily::DataTypes
            } else if kind.conforms_to(ElementKind::Class) {
                TypeFamily::Classes
            } else {
                return Ok(None);
            };
            if family.is_some_and(|family| family != this) {
                return Ok(None);
            }
            family = Some(this);
        }
        Ok(family)
    }

    /// The two ends of a binding when one is typed by data types and the other by classes, which
    /// KerML 7.4.6.1 makes disjoint: the data-type end first.
    pub(crate) fn data_type_bound_to_class(
        &self,
        source: DeclarationId,
        target: DeclarationId,
    ) -> Result<Option<(DeclarationId, DeclarationId)>, ResolutionError> {
        Ok(
            match (self.type_family(source)?, self.type_family(target)?) {
                (Some(TypeFamily::DataTypes), Some(TypeFamily::Classes)) => Some((source, target)),
                (Some(TypeFamily::Classes), Some(TypeFamily::DataTypes)) => Some((target, source)),
                _ => None,
            },
        )
    }

    fn collect_binding_type_families(
        &self,
        id: DeclarationId,
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), ResolutionError> {
        let source = self.settled_targets(id, &[ReferenceKind::BindSource]);
        let target = self.settled_targets(id, &[ReferenceKind::BindTarget]);
        let (Some(source), Some(target)) = (source.first().copied(), target.first().copied())
        else {
            return Ok(());
        };
        let Some((data, class)) = self.data_type_bound_to_class(source, target)? else {
            return Ok(());
        };
        let mut diagnostic = self.declaration_message_diagnostic(
            id,
            DiagnosticCode::BindingDataTypeToClass,
            DiagnosticSeverity::Error,
            Some(format!(
                "This binding binds '{}', typed by data types, to '{}', typed by classes; a \
                 feature typed by data types can only be bound to another feature typed by data \
                 types.",
                self.display_name(data),
                self.display_name(class),
            )),
        )?;
        diagnostic.related = Box::from([
            self.related_declaration(data, RELATED_DATA_SIDE)?,
            self.related_declaration(class, RELATED_CLASS_SIDE)?,
        ]);
        diagnostics.push(diagnostic);
        Ok(())
    }

    fn collect_connect_end_names(
        &self,
        usage: DeclarationId,
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), ResolutionError> {
        let definitions = self.settled_targets(usage, &[ReferenceKind::FeatureTyping]);
        let [definition] = definitions.as_slice() else {
            return Ok(());
        };
        let mut type_ends = Vec::new();
        for end in self.types.end_features(*definition) {
            let OwnedEndFeature::Declared(end) = end else {
                return Ok(());
            };
            type_ends.push(end);
        }
        for record in self.storage.owned_end_features(usage) {
            let OwnedEndFeature::Declared(end) = record.end else {
                continue;
            };
            let Some(position) = self
                .storage
                .declaration_facts(end)
                .and_then(|facts| facts.positional_end)
            else {
                continue;
            };
            // An end that names the end it redefines (`end :>> targets;`) says which end it is;
            // only a `connect` end relies on its position.
            if !self
                .authored_references(end, &[ReferenceKind::Redefinition])
                .is_empty()
            {
                continue;
            }
            let Some(name) = self
                .storage
                .declaration(end)
                .and_then(|declaration| declaration.name.resolved())
            else {
                continue;
            };
            let Some(expected) = type_ends.get(position as usize).copied() else {
                continue;
            };
            let Some(expected_name) = self
                .storage
                .declaration(expected)
                .and_then(|declaration| declaration.name.resolved())
            else {
                continue;
            };
            if name == expected_name {
                continue;
            }
            let mut diagnostic = self.declaration_message_diagnostic(
                end,
                DiagnosticCode::ConnectEndNameOutOfOrder,
                DiagnosticSeverity::Error,
                Some(format!(
                    "End {} of '{}' is named '{}', but end {} of '{}' is '{}'; the end names in \
                     `connect` must follow the order the definition declares its ends.",
                    position + 1,
                    self.display_name(usage),
                    self.display_name(end),
                    position + 1,
                    self.display_name(*definition),
                    self.display_name(expected),
                )),
            )?;
            diagnostic.related = Box::from([self.related_declaration(expected, RELATED_TYPE_END)?]);
            diagnostics.push(diagnostic);
        }
        Ok(())
    }

    fn collect_flow_ends_are_occurrences(
        &self,
        flow: DeclarationId,
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), ResolutionError> {
        if self
            .storage
            .declaration_facts(flow)
            .is_some_and(|facts| facts.is_message)
        {
            return self.collect_message_events_are_occurrences(flow, diagnostics);
        }
        for (reference_id, reference) in self.authored_references(
            flow,
            &[ReferenceKind::FlowSource, ReferenceKind::FlowTarget],
        ) {
            if !reference.member_access_narrowings.is_empty()
                || reference.chaining_feature_ends.len() < 2
                || self.settled_target(reference_id).is_none()
            {
                continue;
            }
            let Some(path) = self.resolution.member_access_paths.get(&reference_id) else {
                continue;
            };
            let prefix_end =
                reference.chaining_feature_ends[reference.chaining_feature_ends.len() - 2];
            let Some(ResolutionStatus::Resolved(prefix)) = path.get(prefix_end as usize) else {
                continue;
            };
            if self.type_family(*prefix)? != Some(TypeFamily::DataTypes) {
                continue;
            }
            diagnostics.push(self.reference_message_diagnostic(
                reference,
                DiagnosticCode::FlowEndNotOccurrence,
                DiagnosticSeverity::Error,
                format!(
                    "This flow end is '{}', which is typed by data types; the usages a flow \
                     connects must be occurrences, such as items, parts or ports.",
                    self.display_name(*prefix),
                ),
                Some((*prefix, RELATED_DATA_SIDE)),
            )?);
        }
        Ok(())
    }

    /// SysML 8.3.9 `validateEventOccurrenceUsageReference` (7.16.1, p. 80): each `from`/`to` end
    /// of a message is an event occurrence whose referenced feature must be an occurrence
    /// usage, so an attribute cannot send or receive a message.
    fn collect_message_events_are_occurrences(
        &self,
        message: DeclarationId,
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), ResolutionError> {
        for (reference_id, reference) in self.authored_references(
            message,
            &[ReferenceKind::FlowSource, ReferenceKind::FlowTarget],
        ) {
            let Some(target) = self.settled_target(reference_id) else {
                continue;
            };
            let Some(kind) = self.kind_of(target) else {
                continue;
            };
            if !crate::model::element_kind::element_kind(kind)
                .conforms_to(crate::ElementKind::AttributeUsage)
            {
                continue;
            }
            diagnostics.push(self.reference_message_diagnostic(
                reference,
                DiagnosticCode::FlowEndNotOccurrence,
                DiagnosticSeverity::Error,
                format!(
                    "This message end is '{}', an attribute; a message's events must reference \
                     occurrences, such as items, parts or ports.",
                    self.display_name(target),
                ),
                Some((target, crate::check::host::RELATED_TARGET)),
            )?);
        }
        Ok(())
    }

    /// SysML 8.3.17.16 / 8.4.13.8 (`TerminateAction::terminatedOccurrence : Occurrence`):
    /// a terminate target cannot be an attribute or typed solely by data types. Dotted targets
    /// lowered via `lower_satisfy_operand` as `MemberAccessOperand` resolve to their final
    /// feature and are checked identically.
    fn collect_terminate_target_is_occurrence(
        &self,
        terminate: DeclarationId,
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), ResolutionError> {
        for (reference_id, reference) in self.authored_references(
            terminate,
            &[
                ReferenceKind::TerminateTarget,
                ReferenceKind::MemberAccessOperand,
            ],
        ) {
            let Some(target) = self.settled_target(reference_id) else {
                continue;
            };
            let target_kind = self.metaclass(target)?;
            if !target_kind.conforms_to(ElementKind::Feature) {
                continue;
            }
            if !target_kind.conforms_to(ElementKind::AttributeUsage)
                && self.type_family(target)? != Some(TypeFamily::DataTypes)
            {
                continue;
            }
            diagnostics.push(self.reference_message_diagnostic(
                reference,
                DiagnosticCode::TerminateTargetNotOccurrence,
                DiagnosticSeverity::Error,
                format!(
                    "This terminate target is '{}', which is typed by data types; a terminate \
                     action can only terminate an occurrence.",
                    self.display_name(target),
                ),
                Some((target, RELATED_DATA_SIDE)),
            )?);
        }
        Ok(())
    }

    fn collect_package_satisfy_without_subject(
        &self,
        id: DeclarationId,
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), ResolutionError> {
        if !self
            .authored_references(id, &[ReferenceKind::SatisfyTarget])
            .is_empty()
        {
            return Ok(());
        }
        let Some(owner) = self.storage.declaration(id).and_then(|value| value.owner) else {
            return Ok(());
        };
        let Some(owner_kind) = self.kind_of(owner) else {
            return Ok(());
        };
        if element_kind(owner_kind).conforms_to(ElementKind::Type) {
            return Ok(());
        }
        diagnostics.push(self.declaration_message_diagnostic(
            id,
            DiagnosticCode::SatisfyWithoutSubjectOutsideType,
            DiagnosticSeverity::Error,
            Some(format!(
                "This satisfy has no `by` clause and is declared directly in '{}'; only a satisfy \
                 nested in a definition or usage may leave out its satisfying feature.",
                self.display_name(owner),
            )),
        )?);
        Ok(())
    }
}
