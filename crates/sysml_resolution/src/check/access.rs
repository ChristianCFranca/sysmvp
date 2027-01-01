//! KerML feature accessibility at connector ends, settled at the publication barrier.
//!
//! A connector end reference-subsets the feature it connects, so the end is held to KerML
//! 8.3.3.3.10 `validateSubsettingFeaturingTypes`: the connected feature must be accessible from
//! the end (KerML `Feature::canAccess`), that is featured within one of the end's direct or
//! indirect featuring types. The connector as a whole is held to KerML 8.3.4.5.3
//! `validateConnectorTypeFeaturing`: every related feature is featured within every featuring type
//! of the connector. Both fail for the same authoring mistake, `connect a::b to c` where `a.b` was
//! meant, so a connected feature that is not accessible is reported once, by the first rule, as
//! the Pilot does.
//!
//! The related feature of a dotted end (`a.b.c`) is the implicit feature chain, whose featuring
//! types are those of its first chaining feature (KerML `Feature::featuringType`), so the first
//! hop is the operand both rules read. Every operand is an owned fact: the authored end reference
//! and its per-hop member-access outcomes, the settled featuring rows, and the specialization
//! closure. A hop that did not settle, a featuring row that did not settle, or an undecidable
//! compatibility (see [`crate::index::connector_context::is_compatible`]) leaves the rule
//! unanswered rather than guessed.

use std::collections::BTreeSet;

use crate::index::connector_context::is_connector;
use crate::lower::facts::AuthoredReference;
use crate::model::resolver::SemanticModel;
use crate::model::AuthoredReferenceId;
use crate::model::DeclarationId;
use crate::model::DeclarationKind;
use crate::model::DocumentIdx;
use crate::model::ReferenceKind;
use crate::resolve::implied::is_owning_type_kind;
use crate::resolve::results::ResolutionError;
use crate::resolve::results::ResolutionStatus;
use crate::Diagnostic;
use crate::DiagnosticCode;
use crate::DiagnosticSeverity;

/// The reference kinds a connector end states its connected feature with: `connect`/`interface`
/// ends and `end ::> x` members (`ConnectorEnd`, or `MemberAccessOperand` for a dotted
/// `connect`), `bind`, `flow` and `allocate` operands.
/// How a flow states one of its ends.
pub(crate) enum FlowEndForm {
    /// Not a `from`/`to` end of a SysML flow.
    NotFlow,
    /// A `message` end.
    Message,
    /// `from a.b`: the FlowEnd subsets the chain prefix and its flow feature redefines the rest.
    Dotted,
    /// `from b`: there is no prefix for the FlowEnd to subset.
    Bare,
}

const END_REFERENCE_KINDS: &[ReferenceKind] = &[
    ReferenceKind::ConnectorEnd,
    ReferenceKind::MemberAccessOperand,
    ReferenceKind::BindSource,
    ReferenceKind::BindTarget,
    ReferenceKind::FlowSource,
    ReferenceKind::FlowTarget,
    ReferenceKind::AllocateSource,
    ReferenceKind::AllocateTarget,
    // A keyworded end (`end part ::> x`). Only read on an end feature owned by a connector.
    ReferenceKind::References,
];

impl<D> SemanticModel<D> {
    /// Appends the accessibility diagnostics of every connector end authored in `document`.
    pub(crate) fn collect_connector_end_access_rules(
        &self,
        document: DocumentIdx,
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), ResolutionError> {
        let variant_members =
            crate::resolve::usage_composition::variant_member_flags(&self.storage)?;
        for (index, reference) in self.storage.references.iter().enumerate() {
            if !END_REFERENCE_KINDS.contains(&reference.kind) {
                continue;
            }
            let source = self
                .storage
                .declaration(reference.source)
                .ok_or(ResolutionError::InvalidStorage)?;
            if source.document != document {
                continue;
            }
            // The connector, and the featuring types of the end feature that reference-subsets
            // the connected feature: a declared end (`end e ::> x`) is its own feature; a bare
            // end's implicit end feature is owned, and so featured, by the connector.
            let (connector, end_featuring) = if self.is_connector_end_feature(reference.source) {
                if !self.featuring_row_is_known(reference.source) {
                    continue;
                }
                let Some(owner) = source.owner else {
                    continue;
                };
                let featuring = self
                    .types
                    .featuring_types(reference.source)
                    .iter()
                    .map(|(featuring, _)| *featuring)
                    .collect::<Vec<_>>();
                (owner, featuring)
            } else if is_connector(source.kind) && reference.kind != ReferenceKind::References {
                (reference.source, vec![reference.source])
            } else {
                continue;
            };
            let id =
                AuthoredReferenceId::from_index(index).map_err(|_| ResolutionError::Capacity)?;
            match self.flow_end_form(connector, reference) {
                FlowEndForm::NotFlow => {}
                // A message's ends are the event occurrences of a MessageEvent, which reference
                // the occurrence they stand for without subsetting it: neither rule applies.
                FlowEndForm::Message => continue,
                FlowEndForm::Dotted => {}
                // A bare flow end gives the FlowEnd no owning feature to subset, so the flow
                // relates nothing there (reported on the flow, see `connection_ends`); the end
                // itself only gets the advice, as the Pilot gives it when an implicit subsetting
                // still identifies the end. Its accessibility is not what is wrong.
                FlowEndForm::Bare => {
                    diagnostics.push(self.reference_diagnostic(
                        reference,
                        DiagnosticCode::FlowEndNotIdentified,
                        DiagnosticSeverity::Warning,
                        None,
                    )?);
                    continue;
                }
            }
            let Some(related) = self.connector_end_operand(id, reference) else {
                continue;
            };
            if !self.featuring_row_is_known(related)
                || self.types.featuring_types(related).is_empty()
            {
                // A feature with no featuring type is featured within anything.
                continue;
            }
            if self.is_unfeatured_variant(&variant_members, related) {
                continue;
            }
            match self.can_access(&end_featuring, related) {
                Some(false) => diagnostics.push(self.reference_diagnostic(
                    reference,
                    DiagnosticCode::ConnectorEndNotAccessible,
                    DiagnosticSeverity::Error,
                    Some(related),
                )?),
                Some(true)
                    if self.featured_within_connector_context(connector, related)
                        == Some(false) =>
                {
                    diagnostics.push(self.reference_diagnostic(
                        reference,
                        DiagnosticCode::ConnectorEndOutsideContext,
                        DiagnosticSeverity::Error,
                        Some(related),
                    )?);
                }
                Some(true) | None => {}
            }
        }
        Ok(())
    }

    /// Appends the accessibility diagnostics of every feature reference expression authored in
    /// `document`.
    ///
    /// A FeatureReferenceExpression owns a BindingConnector between its referent and its result
    /// (KerML 8.3.4.8.5 `checkFeatureReferenceExpressionBindingConnector`), featured by the
    /// expression, so the referent is held to `validateConnectorTypeFeaturing` (KerML 8.3.4.5.3)
    /// like any other related feature: `part g = f::a;` inside `A` names `F::a`, which is not
    /// featured within the expression or any of its enclosing features. The operand is read
    /// exactly as a connector end's (see [`Self::connector_end_operand`]).
    ///
    /// Only the value expression of a feature value is answered, and only outside an expression
    /// body: its featuring type is then the valued feature's context. The featuring rows of an
    /// expression nested in another one (an operand of `#`, `.` or an operator, or a member of
    /// a `{ ... }` body such as a `forAll` argument) are not settled here, so such a referent is
    /// left unanswered rather than guessed.
    pub(crate) fn collect_feature_reference_access_rules(
        &self,
        document: DocumentIdx,
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), ResolutionError> {
        let variant_members =
            crate::resolve::usage_composition::variant_member_flags(&self.storage)?;
        let value_expressions = self
            .storage
            .feature_values
            .iter()
            .map(|value| value.value)
            .collect::<BTreeSet<_>>();
        for record in self.storage.feature_reference_expressions.iter() {
            if !value_expressions.contains(&record.expression) {
                continue;
            }
            let expression = self
                .storage
                .declaration(record.expression)
                .ok_or(ResolutionError::InvalidStorage)?;
            if expression.document != document
                || !self.featuring_row_is_known(record.expression)
                || self.is_inside_expression(expression.owner)
            {
                continue;
            }
            for (id, reference) in
                self.authored_references(record.expression, &[ReferenceKind::ExpressionOperand])
            {
                let Some(related) = self.connector_end_operand(id, reference) else {
                    continue;
                };
                if !self.featuring_row_is_known(related)
                    || self.types.featuring_types(related).is_empty()
                    || self.is_unfeatured_variant(&variant_members, related)
                {
                    continue;
                }
                if self.can_access(&[record.expression], related) == Some(false) {
                    diagnostics.push(self.reference_diagnostic(
                        reference,
                        DiagnosticCode::FeatureReferenceNotAccessible,
                        DiagnosticSeverity::Error,
                        Some(related),
                    )?);
                }
            }
        }
        Ok(())
    }

    /// Whether `declaration` or one of its owners is an expression.
    fn is_inside_expression(&self, mut declaration: Option<DeclarationId>) -> bool {
        while let Some(current) = declaration {
            let Some(record) = self.storage.declaration(current) else {
                return false;
            };
            if record.kind == DeclarationKind::KermlExpression {
                return true;
            }
            declaration = record.owner;
        }
        false
    }

    /// A variant of a variation definition, such as an enumerated value `E::e1`, is owned through
    /// a VariantMembership rather than a FeatureMembership, so the Pilot gives it no featuring
    /// type and it is accessible from anywhere. The implied TypeFeaturing the model records for it
    /// is not consulted by the accessibility rules.
    fn is_unfeatured_variant(&self, variant_members: &[bool], related: DeclarationId) -> bool {
        variant_members
            .get(related.index())
            .copied()
            .unwrap_or(false)
            && crate::resolve::usage_composition::expected_featuring_type(
                &self.storage,
                variant_members,
                related,
            )
            .is_none()
    }

    /// How one end reference of `connector` names a flow end.
    pub(crate) fn flow_end_form(
        &self,
        connector: DeclarationId,
        reference: &AuthoredReference,
    ) -> FlowEndForm {
        let is_flow = matches!(
            self.kind_of(connector),
            Some(DeclarationKind::Flow | DeclarationKind::SuccessionFlow)
        );
        if !is_flow
            || !matches!(
                reference.kind,
                ReferenceKind::FlowSource | ReferenceKind::FlowTarget
            )
        {
            return FlowEndForm::NotFlow;
        }
        if self
            .storage
            .declaration_facts(connector)
            .is_some_and(|facts| facts.is_message)
        {
            return FlowEndForm::Message;
        }
        if reference.chaining_feature_ends.len() < 2 {
            FlowEndForm::Bare
        } else {
            FlowEndForm::Dotted
        }
    }

    /// The feature whose featuring types decide the accessibility of one connector end: the
    /// settled target of an undotted end, or the first chaining feature of a dotted one. `None`
    /// when it did not settle, or when the chain is rooted at an expression or narrowed by a cast
    /// rather than looked up from the connector's scope.
    fn connector_end_operand(
        &self,
        id: AuthoredReferenceId,
        reference: &AuthoredReference,
    ) -> Option<DeclarationId> {
        if !reference.member_access_narrowings.is_empty() {
            return None;
        }
        if reference.chaining_feature_ends.len() < 2 {
            return self.settled_target(id);
        }
        // A chain that does not resolve as a whole names no feature; its root alone is no
        // evidence about the relatedFeature the author meant.
        self.settled_target(id)?;
        let path = self.resolution.member_access_paths.get(&id)?;
        let first = *reference.chaining_feature_ends.first()?;
        match path.get(first as usize)? {
            ResolutionStatus::Resolved(feature) => Some(*feature),
            _ => None,
        }
    }

    /// KerML `Feature::canAccess` for a feature whose featuring types are `featuring`: `feature`
    /// is featured within one of them, or within a featuring type of one of them that is itself a
    /// Feature, transitively. `None` when an operand is not settled.
    ///
    /// The caller has established that `feature` has featuring types, so a Feature with none of
    /// its own reaches it only when all of them are `Base::Anything` (KerML
    /// `isFeaturedWithin(null)`).
    fn can_access(&self, featuring: &[DeclarationId], feature: DeclarationId) -> Option<bool> {
        let mut visited = BTreeSet::new();
        let mut frontier = featuring.to_vec();
        let mut indeterminate = false;
        while let Some(current) = frontier.pop() {
            if !visited.insert(current) {
                continue;
            }
            match self.is_featured_within(feature, current) {
                Some(true) => return Some(true),
                Some(false) => {}
                None => indeterminate = true,
            }
            if !self.is_feature(current) {
                continue;
            }
            // `satisfy r { ... }`, `verify r { ... }` and `entry a { ... }` reference-subset what
            // they name, so they have its features. The reference is a kind of its own here, so the
            // types of the usage do not say it.
            if self
                .settled_targets(
                    current,
                    &[
                        ReferenceKind::SatisfySource,
                        ReferenceKind::VerifyRequirementTarget,
                        ReferenceKind::EntryActionBinding,
                        ReferenceKind::DoActionBinding,
                        ReferenceKind::ExitActionBinding,
                    ],
                )
                .into_iter()
                .any(|named| self.is_featured_within(feature, named) == Some(true))
            {
                return Some(true);
            }
            if !self.featuring_row_is_known(current) {
                indeterminate = true;
                continue;
            }
            let outer = self.types.featuring_types(current);
            if outer.is_empty() {
                let anything = self.types.anything();
                if anything.is_none() {
                    indeterminate = true;
                } else if self
                    .types
                    .featuring_types(feature)
                    .iter()
                    .all(|(featuring, _)| Some(*featuring) == anything)
                {
                    return Some(true);
                }
                continue;
            }
            frontier.extend(outer.iter().map(|(featuring, _)| *featuring));
        }
        if indeterminate {
            None
        } else {
            Some(false)
        }
    }

    /// KerML `validateConnectorTypeFeaturing` for one related feature: it is featured within every
    /// featuring type of `connector`. Answered only for a connector owned by a Type, whose
    /// featuring type is that owner; a connector owned by anything else is featured by the
    /// context type derived for it ([`crate::index::connector_context`]) precisely so that the
    /// rule holds.
    fn featured_within_connector_context(
        &self,
        connector: DeclarationId,
        feature: DeclarationId,
    ) -> Option<bool> {
        let owner = self.storage.declaration(connector)?.owner?;
        if !is_owning_type_kind(self.storage.declaration(owner)?.kind)
            || !self.featuring_row_is_known(connector)
        {
            return None;
        }
        let featuring = self.types.featuring_types(connector);
        if featuring.is_empty() {
            return None;
        }
        let mut answer = Some(true);
        for (featuring, _) in featuring {
            match self.is_featured_within(feature, *featuring) {
                Some(true) => {}
                Some(false) => return Some(false),
                None => answer = None,
            }
        }
        answer
    }

    /// Whether `feature`'s featuring row is complete: every `featured by` and `chains` target
    /// settled and no `var` membership waiting on the owner's `snapshots` feature.
    ///
    /// Unlike [`Self::featuring_row_is_settled`], a featuring type that is itself a Feature (the
    /// owning feature of a nested feature) is a settled answer here: `canAccess` climbs through
    /// exactly those, and `isFeaturedWithin` compares them by specialization like any other type.
    fn featuring_row_is_known(&self, feature: DeclarationId) -> bool {
        !self.types.featuring_requires_snapshots(feature)
            && self
                .outgoing_reference_ids(feature)
                .iter()
                .all(|reference_id| {
                    !matches!(
                        self.storage.references[reference_id.index()].kind,
                        ReferenceKind::TypeFeaturing | ReferenceKind::FeatureChaining
                    ) || matches!(
                        self.resolution.outcome(*reference_id),
                        Some(ResolutionStatus::Resolved(_))
                    )
                })
    }

    /// Whether `feature` is an end feature owned by a connector (`end e ::> x;` in a connection).
    pub(crate) fn is_connector_end_feature(&self, feature: DeclarationId) -> bool {
        self.storage
            .declaration(feature)
            .and_then(|declaration| declaration.owner)
            .and_then(|owner| self.storage.declaration(owner))
            .is_some_and(|owner| is_connector(owner.kind))
            && self.is_end_feature(feature)
    }
}
