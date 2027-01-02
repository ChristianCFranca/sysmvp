//! The expression-conformance rules, decided from settled facts at the publication barrier.
//!
//! Every rule here reads what [`super::expression`] settled -- an evaluation state, a unit's
//! resolution, the measurement reference a type requires -- and asks a specialization question
//! about it. The pinned standard-library exceptions affect reporting only.
//!
//! # What the legacy check did instead
//!
//! The deleted graph-backed expression check decided a feature's expected type by
//! testing whether its authored type reference ended in `::Boolean`, decided a value's type by
//! testing whether the value text spelled `true`, matched enumeration values by comparing a string
//! literal against member names, and found units by searching the whole graph for a node whose
//! name ended in `Unit`. Those inferences agree with the model often enough to look right and are
//! wrong exactly where a model is unusual -- an inherited type, a renamed library, a value that is
//! a computed constant rather than a literal.
//!
//! Computed scalar expressions use settled static result typing from canonical function
//! signatures. Literal reporting retains the existing comparability policy: an Integer
//! literal may denote a value in a narrower datatype such as Natural. A computed Integer
//! result does not acquire that narrower static type from its evaluated magnitude.

use crate::check::conformance;
use crate::index::expressions::conforms;
use crate::index::expressions::find_anchor;
use crate::index::expressions::owner_path_matches;
use crate::index::expressions::RequiredMeasurement;
use crate::index::expressions::UnitOutcome;
use crate::index::expressions::MISDECLARED_UNITS;
use crate::index::physical_dimensions::BareNumber;
use crate::index::physical_dimensions::Dimension;
use crate::index::types::TypeIndex;
use crate::lower::facts::ExpressionOperandRole;
use crate::lower::facts::FeatureValueKind;
use crate::lower::facts::FilterForm;
use crate::lower::facts::ParameterDirection;
use crate::model::element_kind::element_kind;
use crate::model::render as writer;
use crate::model::resolver::SemanticModel;
use crate::model::span::document_range;
use crate::model::AuthoredReferenceId;
use crate::model::DeclarationId;
use crate::model::DeclarationKind;
use crate::model::DocumentIdx;
use crate::model::ReferenceKind;
use crate::resolve::results::ResolutionError;
use crate::resolve::results::ResolutionStatus;
use crate::Diagnostic;
use crate::DiagnosticCode;
use crate::DiagnosticLocation;
use crate::DiagnosticOrigin;
use crate::DiagnosticSeverity;
use sysml_contract::ElementKind;

use crate::evaluation::EvaluatedScalar;

/// The note attached to each admitted unit an ambiguous token could have named.
pub(crate) const RELATED_UNIT_CANDIDATE: &str = "Admitted unit with this symbol.";
/// The note attached to each measurement reference the feature's type admits.
pub(crate) const RELATED_EXPECTED_DIMENSION: &str =
    "Measurement reference the feature's type admits.";
/// The note attached to the calculation an incomplete invocation calls.
pub(crate) const RELATED_CALLEE: &str = "Calculation invoked here.";

/// Whether two types are comparable: one is the other, or one specialises the other.
///
/// Literal compatibility uses this rather than rejecting every integer literal bound to Natural.
/// KerML types a literal `3` as `ScalarValues::Integer`, and a feature declared `Natural` is
/// narrower than that, so a conformance test in either single direction would report every
/// authored natural number. What is genuinely wrong is a value from an unrelated branch of the
/// type hierarchy -- a string where a number belongs, a boolean where a mass does -- and those are
/// exactly the pairs with no path between them.
pub(crate) fn comparable(types: &TypeIndex, left: DeclarationId, right: DeclarationId) -> bool {
    conforms(types, left, right) || conforms(types, right, left)
}

struct ValueTypeConflict {
    severity: DiagnosticSeverity,
    actual: ValueType,
    expected: DeclarationId,
}

enum ValueType {
    Types(Box<[DeclarationId]>),
    MeasuredQuantity,
}

impl<D> SemanticModel<D> {
    /// Appends every expression-conformance diagnostic authored in `document`.
    ///
    /// Ordering is the caller's: [`Self::derive_diagnostics`] sorts each document's diagnostics by
    /// range and code once every producer has contributed.
    pub(crate) fn collect_expression_conformance(
        &self,
        document: DocumentIdx,
        declared: &[DeclarationId],
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), ResolutionError> {
        self.collect_value_conformance(document, diagnostics)?;
        self.collect_assignment_time_variation(document, diagnostics)?;
        self.collect_unit_conformance(document, diagnostics)?;
        self.collect_misdeclared_units(document, diagnostics)?;
        if let Some(mismatches) = self.physical_dimensions.mismatches.get(&document) {
            for mismatch in mismatches {
                diagnostics.push(Diagnostic {
                    payload: None,
                    message: match mismatch.number {
                        None => format!(
                            "Operator '{}' combines incompatible quantity dimensions {} and {}.",
                            mismatch.operator.as_str(),
                            self.dimension_text(&mismatch.left),
                            self.dimension_text(&mismatch.right),
                        ),
                        Some(number) => format!(
                            "Operator '{}' combines a quantity of dimension {} with a number \
                             that has no unit. Give the number a unit, as in {} for a mass.",
                            mismatch.operator.as_str(),
                            self.dimension_text(if mismatch.left.is_one() {
                                &mismatch.right
                            } else {
                                &mismatch.left
                            }),
                            match number {
                                BareNumber::ComparedZero => "`0 [kg]`",
                                BareNumber::Other => "`2000 [kg]`",
                            },
                        ),
                    }
                    .into(),
                    code: DiagnosticCode::IncompatibleQuantityDimensions,
                    // The normative ShapeItems library compares a length with a bare `0`, so the
                    // specification contradicts itself there: docs/spec-interpretations.md.
                    severity: if mismatch.number == Some(BareNumber::ComparedZero) {
                        DiagnosticSeverity::Warning
                    } else {
                        DiagnosticSeverity::Error
                    },
                    origin: DiagnosticOrigin::Semantic,
                    subject: self.symbol_id(mismatch.declaration),
                    location: DiagnosticLocation {
                        document: writer::document_identity(self, document).into(),
                        range: document_range(&self.storage, document, &mismatch.span)?,
                    },
                    related: Box::default(),
                });
            }
        }
        self.collect_boolean_expressions(document, declared, diagnostics)?;
        self.collect_invocation_arity(document, diagnostics)?;
        self.collect_invocation_instantiated_types(document, diagnostics)?;
        self.collect_metadata_body_invocations(document, diagnostics)?;
        self.collect_metadata_body_bit_not_values(document, diagnostics)?;
        self.collect_feature_reference_referents(document, diagnostics)?;
        self.collect_instantiation_argument_redefinitions(document, diagnostics)?;
        self.collect_trigger_invocation_arguments(document, diagnostics)?;
        Ok(())
    }

    /// A dimension by the short names of its base quantities, as the library writes them.
    fn dimension_text(&self, dimension: &Dimension) -> String {
        dimension.display(|id| {
            self.storage
                .declaration_facts(id)
                .and_then(|facts| facts.short_name.resolved())
                .and_then(|name| self.storage.symbol(name))
                .unwrap_or_else(|| self.display_name(id))
                .to_owned()
        })
    }

    /// The evaluated value one declaration settled to, if it settled to one at all.
    pub(crate) fn evaluated_value(&self, declaration: DeclarationId) -> Option<EvaluatedScalar> {
        self.evaluation_for(declaration).value().cloned()
    }

    /// Reports an authored value whose type is unrelated to the feature it is assigned to.
    ///
    /// Two authored forms, one rule: `attribute mass : Mass = "heavy";` binds a value to the
    /// feature it is declared on, and `assign target := "heavy";` binds one to the feature its
    /// left-hand side resolves to. Both compare the same two facts -- what the value evaluated to,
    /// and what the receiving feature is typed by -- so they differ only in where the receiving
    /// feature comes from and where the diagnostic is reported.
    ///
    /// A measured quantity cannot bind a scalar datatype. Quantity-typed receivers also check
    /// unit compatibility. Bare scalar values have to satisfy the receiving feature's types.
    /// A value written as an expression body (`default {true}`) is an Expression, not a scalar, and
    /// is not compared.
    pub(crate) fn collect_value_conformance(
        &self,
        document: DocumentIdx,
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), ResolutionError> {
        for value in self.storage.feature_values.iter() {
            let declaration = self
                .storage
                .declaration(value.declaration)
                .ok_or(ResolutionError::InvalidStorage)?;
            // An expression body binds the feature to the Expression, whose type is not the
            // scalar type of the result it evaluates to.
            if declaration.document != document || value.is_expression_body {
                continue;
            }
            let Some(conflict) = self.value_type_conflict(value.declaration, value.declaration)
            else {
                continue;
            };
            let reference_value = self.is_reference_value_receiver(value.declaration);
            let code = if reference_value {
                DiagnosticCode::ReferenceValueTypeIncompatible
            } else {
                DiagnosticCode::AttributeValueTypeIncompatible
            };
            diagnostics.push(Diagnostic {
                payload: None,
                message: self.value_type_message(value.declaration, &conflict),
                code,
                severity: conflict.severity,
                origin: DiagnosticOrigin::Semantic,
                subject: self.symbol_id(value.declaration),
                location: DiagnosticLocation {
                    document: writer::document_identity(self, document).into(),
                    range: document_range(&self.storage, document, &value.span)?,
                },
                related: if reference_value {
                    Box::from([self.related_declaration(
                        value.declaration,
                        "Receiving feature declared here.",
                    )?])
                } else {
                    Box::default()
                },
            });
        }

        for (index, reference) in self.storage.references.iter().enumerate() {
            if reference.kind != ReferenceKind::AssignTarget {
                continue;
            }
            let source = self
                .storage
                .declaration(reference.source)
                .ok_or(ResolutionError::InvalidStorage)?;
            if source.document != document {
                continue;
            }
            let id =
                AuthoredReferenceId::from_index(index).map_err(|_| ResolutionError::Capacity)?;
            // Only a settled target carries a type to judge. An unresolved or ambiguous left-hand
            // side is already its own published diagnostic.
            let Some(ResolutionStatus::Resolved(target)) = self.resolution.outcome(id) else {
                continue;
            };
            let Some(conflict) = self.value_type_conflict(reference.source, target) else {
                continue;
            };
            let code = DiagnosticCode::AssignmentValueIncompatible;
            diagnostics.push(Diagnostic {
                payload: None,
                message: self.value_type_message(target, &conflict),
                code,
                severity: DiagnosticSeverity::Warning,
                origin: DiagnosticOrigin::Semantic,
                subject: self.symbol_id(reference.source),
                location: DiagnosticLocation {
                    document: writer::document_identity(self, document).into(),
                    range: document_range(&self.storage, document, &source.span)?,
                },
                related: Box::from([
                    self.related_declaration(target, conformance::RELATED_DECLARED)?
                ]),
            });
        }
        Ok(())
    }

    /// Reports an assignment whose referent cannot have time-varying values.
    ///
    /// SysML `validateAssignmentActionUsage` is `referent <> null implies
    /// referent.featureTarget.isVariable`. The referent is the assignment's canonical
    /// [`AssignmentRecord::referent`](crate::lower::facts::AssignmentRecord) reference: the
    /// `AssignTarget` of a bare or qualified target, the member access of a dotted one
    /// (`assign i.d := null;`), which reading only `AssignTarget` references skipped. `isVariable`
    /// is the canonical [`crate::index::types::TypeIndex::feature_is_variable`] fact. A target
    /// that is unresolved, ambiguous, not a Feature, or whose variability depends on an
    /// unresolved library anchor is left unanswered rather than reported.
    pub(crate) fn collect_assignment_time_variation(
        &self,
        document: DocumentIdx,
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), ResolutionError> {
        for assignment in self.storage.assignments.iter() {
            let Some(id) = assignment.referent else {
                continue;
            };
            let reference = self
                .storage
                .references
                .get(id.index())
                .ok_or(ResolutionError::InvalidStorage)?;
            let source = self
                .storage
                .declaration(reference.source)
                .ok_or(ResolutionError::InvalidStorage)?;
            if source.document != document {
                continue;
            }
            let Some(ResolutionStatus::Resolved(target)) = self.resolution.outcome(id) else {
                continue;
            };
            if !matches!(
                self.types.feature_is_variable(&self.storage, target),
                Some(crate::index::types::UsageTimeVariationOutcome::Resolved(
                    false
                ))
            ) {
                continue;
            }
            diagnostics.push(Diagnostic {
                payload: None,
                message: DiagnosticCode::AssignmentTargetNotTimeVarying
                    .describe()
                    .into(),
                code: DiagnosticCode::AssignmentTargetNotTimeVarying,
                severity: DiagnosticSeverity::Error,
                origin: DiagnosticOrigin::Semantic,
                subject: self.symbol_id(reference.source),
                location: DiagnosticLocation {
                    document: writer::document_identity(self, document).into(),
                    range: document_range(&self.storage, document, &source.span)?,
                },
                related: Box::from([
                    self.related_declaration(target, conformance::RELATED_DECLARED)?
                ]),
            });
        }
        Ok(())
    }

    /// Whether an expression's static result (or literal value) conflicts with the receiver.
    /// Static results do not require a constant value. Unavailable static typing falls back
    /// to the existing literal/value compatibility policy; missing inputs are not faults.
    fn value_type_conflict(
        &self,
        expression: DeclarationId,
        receiver: DeclarationId,
    ) -> Option<ValueTypeConflict> {
        let value_expression = self.value_expression(expression).unwrap_or(expression);
        let row = self
            .resolved_expressions
            .body(expression)
            .or_else(|| self.resolved_expressions.body(value_expression));
        if let Some(row) = row {
            if self.is_reference_value_receiver(receiver) {
                let structural = row
                    .root
                    .and_then(|root| self.reference_expression_conflict(row, root, receiver));
                // `structural` already judges a value that only names a feature, with what the
                // feature is bound to; its declared types alone would say less.
                let names_feature = row
                    .root
                    .and_then(|root| row.nodes.get(root as usize))
                    .is_some_and(|node| {
                        matches!(
                            node.kind,
                            crate::expression::RawExpressionNodeKind::FeatureReference { .. }
                        )
                    });
                let typed = match &row.result_typing {
                    crate::expression::RawResultTyping::Resolved(actual) if !names_feature => {
                        self.static_value_type_conflict(actual, receiver)
                    }
                    _ => None,
                };
                if let Some(conflict) = more_severe(structural, typed) {
                    return Some(conflict);
                }
            }
            let root = row
                .root
                .and_then(|root| row.nodes.get(root as usize))
                .map(|node| &node.kind);
            use crate::expression::RawExpressionNodeKind::Literal;
            let measured_by = if matches!(root, Some(Literal(EvaluatedScalar::Quantity { .. }))) {
                self.expressions
                    .units(value_expression)
                    .iter()
                    .find_map(|unit| match &unit.outcome {
                        UnitOutcome::Resolved { dimensions, .. } => Some(dimensions),
                        _ => None,
                    })
            } else {
                None
            };
            if let Some(measured_by) = measured_by {
                if let Some((expected, _)) = self
                    .types
                    .effective_types(receiver)
                    .iter()
                    .find(|(target, _)| self.is_scalar_datatype(*target))
                {
                    // A number has dimension 1 (SysML 9.8.9.1), so it is never `18 ['in']`. A
                    // quantity that also has dimension 1 (`5 [rad]`), or whose dimension the
                    // library does not decide, is not proven to be no number.
                    let anchors = &self.expressions.anchors;
                    let number = [anchors.real, anchors.integer]
                        .into_iter()
                        .flatten()
                        .any(|number| conforms(&self.types, *expected, number));
                    let another_dimension = self
                        .physical_dimensions
                        .for_measurement_types(measured_by)
                        .is_some_and(|dimension| !dimension.is_one());
                    return Some(ValueTypeConflict {
                        severity: if number && !another_dimension {
                            DiagnosticSeverity::Warning
                        } else {
                            DiagnosticSeverity::Error
                        },
                        actual: ValueType::MeasuredQuantity,
                        expected: *expected,
                    });
                }
            }
            let literal = matches!(root, Some(Literal(_)));
            if !literal {
                if let crate::index::expression_typing::RawResultTyping::Resolved(actual) =
                    &row.result_typing
                {
                    // This diagnostic's static policy covers scalar datatype bindings.
                    // Structural/unit bindings need intersection and measurement semantics,
                    // not a directional test of their declared nominal result types.
                    // Defaults are FeatureValues too: their result must satisfy the receiving
                    // feature's type even though invocation decides whether they are applied.
                    let mut declared = self
                        .types
                        .effective_types(receiver)
                        .iter()
                        .filter(|(target, _)| self.is_scalar_datatype(*target))
                        .peekable();
                    if declared.peek().is_some() {
                        let mut narrowing = None;
                        for (target, _) in declared {
                            if actual
                                .iter()
                                .any(|actual| conforms(&self.types, *actual, *target))
                            {
                                continue;
                            }
                            if !actual
                                .iter()
                                .any(|actual| conforms(&self.types, *target, *actual))
                            {
                                return Some(ValueTypeConflict {
                                    severity: DiagnosticSeverity::Error,
                                    actual: ValueType::Types(actual.clone()),
                                    expected: *target,
                                });
                            }
                            narrowing.get_or_insert(*target);
                        }
                        // A broader numeric result does not prove an invalid value. Library
                        // constraints can establish Natural/Positive refinements that this
                        // nominal checker does not yet prove; report that uncertainty as a warning.
                        return narrowing.map(|expected| ValueTypeConflict {
                            severity: DiagnosticSeverity::Warning,
                            actual: ValueType::Types(actual.clone()),
                            expected,
                        });
                    }
                }
            }
            // A value that only names a constraint or a calculation is that expression, not the
            // result it evaluates to: `constraint x : Limit = other;` binds no Boolean. A receiver
            // with a scalar type has been judged above, by the declared types of the value.
            if let Some(crate::expression::RawExpressionNodeKind::FeatureReference {
                target: Some(target),
                ..
            }) = root
            {
                if self
                    .kind_of(*target)
                    .is_some_and(|kind| element_kind(kind).conforms_to(ElementKind::Expression))
                {
                    return None;
                }
            }
        }
        // The magnitude a quantity of dimension 1 evaluates to is a plain number, but its type is
        // the one its operator gives it: `mtbf / mdt` is `QuantityCalculations::'/'`, whose result
        // is a ScalarQuantityValue (KerML 8.2.5.8.1, Table 5), never `Real`.
        if let RequiredMeasurement::Required(expected) =
            self.expressions.required_measurement(receiver)
        {
            let measured = self
                .physical_dimensions
                .for_measured_value(expression)
                .or_else(|| {
                    self.physical_dimensions
                        .for_measured_value(value_expression)
                });
            if measured.is_some()
                && measured == self.physical_dimensions.for_measurement_types(expected)
            {
                return None;
            }
        }
        let value = self.evaluated_value(expression)?;
        let value_type = self.expressions.scalar_type(&value)?;
        let (expected, _) = self
            .types
            .effective_types(receiver)
            .iter()
            .find(|(target, _)| !comparable(&self.types, *target, value_type))?;
        // Effective typings are simultaneous constraints. A broad inherited type such as
        // Anything must not make an incompatible, more specific typing disappear.
        Some(ValueTypeConflict {
            severity: DiagnosticSeverity::Error,
            actual: ValueType::Types(Box::new([value_type])),
            expected: *expected,
        })
    }

    fn value_type_message(
        &self,
        receiver: DeclarationId,
        conflict: &ValueTypeConflict,
    ) -> Box<str> {
        let is_actor = self.is_actor(receiver);
        let noun = if is_actor { "actor" } else { "feature" };
        let receiver = self
            .effective_name(receiver)
            .or_else(|| self.effective_short_name(receiver))
            .map(|name| format!("{noun} '{name}'"))
            .unwrap_or_else(|| "the receiving feature".into());
        let expected = self
            .symbol_id(conflict.expected)
            .and_then(|ty| self.symbol_element_qualified_name(ty));
        let actual = match &conflict.actual {
            ValueType::Types(types) => {
                // Every type or none: naming only the named ones would present part of the
                // value's type as all of it.
                let names = types
                    .iter()
                    .map(|ty| {
                        self.symbol_id(*ty)
                            .and_then(|ty| self.symbol_element_qualified_name(ty))
                    })
                    .collect::<Option<Vec<_>>>()
                    .filter(|names| !names.is_empty());
                names.map(|names| format!("has type {}", names.join(" & ")))
            }
            ValueType::MeasuredQuantity => Some("is a measured quantity".into()),
        };
        // A warning is a conflict this check could not rule out, not one it proved.
        if conflict.severity == DiagnosticSeverity::Warning {
            return match (actual, expected) {
                (Some(actual), Some(expected)) if is_actor => format!(
                    "The value {actual}, but {receiver} expects {expected}, and neither type \
                     specializes the other."
                )
                .into(),
                (Some(actual), Some(expected)) => format!(
                    "The value {actual}, which is not proven to conform to {expected}, as \
                     {receiver} expects."
                )
                .into(),
                (_, Some(expected)) => format!(
                    "The value is not proven to conform to {expected}, as {receiver} expects."
                )
                .into(),
                (_, None) => {
                    format!("The value is not proven to be compatible with {receiver}.").into()
                }
            };
        }
        match (actual, expected) {
            (Some(actual), Some(expected)) => {
                format!("The value {actual}, but {receiver} expects {expected}.").into()
            }
            (Some(actual), None) => {
                format!("The value {actual}, which is incompatible with {receiver}.").into()
            }
            (None, Some(expected)) => {
                format!("The value is incompatible with {receiver}, which expects {expected}.")
                    .into()
            }
            (None, None) => format!("The value is incompatible with {receiver}.").into(),
        }
    }

    fn is_scalar_datatype(&self, target: DeclarationId) -> bool {
        let anchors = &self.expressions.anchors;
        [
            anchors.boolean,
            anchors.string,
            anchors.real,
            anchors.integer,
        ]
        .into_iter()
        .flatten()
        .any(|anchor| conforms(&self.types, target, anchor))
    }

    fn is_reference_value_receiver(&self, receiver: DeclarationId) -> bool {
        let reference = self
            .storage
            .declaration(receiver)
            .is_some_and(|declaration| declaration.kind == DeclarationKind::ReferenceUsage)
            || self
                .storage
                .declaration_facts(receiver)
                .is_some_and(|facts| facts.modifiers.reference)
            || self.is_actor(receiver);
        // Datatype bindings retain the scalar refinement and measurement policies below.
        reference
            && !self
                .types
                .effective_types(receiver)
                .iter()
                .any(|(target, _)| {
                    self.kind_of(*target)
                        .is_some_and(|kind| element_kind(kind).conforms_to(ElementKind::DataType))
                })
    }

    fn is_actor(&self, feature: DeclarationId) -> bool {
        self.effective_membership_role(feature) == Some(crate::MembershipRole::Actor)
    }

    /// Compare a reference in its canonical featuring context, including inherited self.
    /// Unsettled inputs retain their existing resolution diagnostics.
    pub(crate) fn reference_value_type_conflict(
        &self,
        actual: DeclarationId,
        receiver: DeclarationId,
        context: crate::index::expression_typing::ReferenceContext,
        reference: Option<AuthoredReferenceId>,
    ) -> Option<DiagnosticSeverity> {
        self.reference_value_type_finding(actual, receiver, context, reference)
            .map(|conflict| conflict.severity)
    }

    fn reference_value_type_finding(
        &self,
        actual: DeclarationId,
        receiver: DeclarationId,
        context: crate::index::expression_typing::ReferenceContext,
        reference: Option<AuthoredReferenceId>,
    ) -> Option<ValueTypeConflict> {
        if self.specialization_hierarchy_is_unsettled(actual) {
            return None;
        }
        let types = crate::index::expression_typing::reference_result_types(
            self, context, actual, reference,
        );
        let conflict = self.static_value_type_conflict(&types, receiver)?;
        // `part :>> w = w::u;` keeps the declared type of `w`, but binds it to the variant `u`:
        // both have the same values (KerML 7.4.11), so the types of `u` hold for `w` too.
        let Some(bound) = self.bound_value_types(actual) else {
            return Some(conflict);
        };
        let types = types.iter().chain(bound).copied().collect::<Vec<_>>();
        self.static_value_type_conflict(&types, receiver)
    }

    /// The name a value is, when it is nothing else (`= driver`, `= prepareTrip::driver`).
    pub(crate) fn value_as_reference(&self, feature: DeclarationId) -> Option<AuthoredReferenceId> {
        let expression = self.value_expression(feature)?;
        let row = self
            .resolved_expressions
            .body(feature)
            .or_else(|| self.resolved_expressions.body(expression))?;
        match &row.nodes.get(row.root? as usize)?.kind {
            crate::expression::RawExpressionNodeKind::FeatureReference { reference, .. } => {
                *reference
            }
            _ => None,
        }
    }

    /// The types of the value a feature is bound to for as long as it exists. A default can be
    /// overridden and an initial value (`:=`) can change, so neither says what the feature holds.
    pub(crate) fn bound_value_types(&self, feature: DeclarationId) -> Option<&[DeclarationId]> {
        let value = self.storage.feature_values.iter().find(|value| {
            value.declaration == feature
                && value.kind == FeatureValueKind::Bind
                && !value.is_default
                && !value.is_expression_body
        })?;
        let row = self
            .resolved_expressions
            .body(feature)
            .or_else(|| self.resolved_expressions.body(value.value))?;
        match &row.result_typing {
            crate::expression::RawResultTyping::Resolved(types) => Some(types),
            _ => None,
        }
    }

    fn reference_expression_conflict(
        &self,
        row: &crate::expression::ResolvedExpressionRow,
        node: u32,
        receiver: DeclarationId,
    ) -> Option<ValueTypeConflict> {
        use crate::expression::RawExpressionNodeKind;
        match row.nodes.get(node as usize).map(|node| &node.kind) {
            Some(RawExpressionNodeKind::FeatureReference {
                target: Some(target),
                reference,
                ..
            }) => {
                let expression = self.value_expression(receiver)?;
                self.reference_value_type_finding(
                    *target,
                    receiver,
                    crate::index::expression_typing::ReferenceContext::Authored(expression),
                    *reference,
                )
            }
            Some(RawExpressionNodeKind::Sequence { elements }) => elements
                .iter()
                .map(|element| self.reference_expression_conflict(row, *element, receiver))
                .fold(None, more_severe),
            Some(RawExpressionNodeKind::Literal(value)) => self
                .expressions
                .scalar_type(value)
                .and_then(|actual| self.static_value_type_conflict(&[actual], receiver)),
            _ => None,
        }
    }

    /// Expression result types are simultaneous constraints, as are the receiver's effective
    /// types. Sequence elements are checked individually rather than treating a union of their
    /// types as an intersection.
    ///
    /// A FeatureValue binds its feature to the expression result, so both identify the same
    /// things (KerML 8.4.4.11, 8.3.4.5.2). Such a binding is only meaningful when the declared
    /// co-domains overlap (KerML 7.4.6.1), and no validation constraint requires the value's type
    /// to conform. A value whose types provably share no instance with an expected type is an
    /// error. Anything else that does not conform -- narrowing to a specialization, or a
    /// classifier with no specialization path that could still classify the same instance --
    /// is reported as a warning, as for unproven scalar refinements.
    ///
    /// An actor is bound to the "corresponding", "appropriate" actor of the use case around it
    /// (SysML 7.25.1 and 7.25.3), which often has a more general type, so narrowing is not reported
    /// there: only a value none of whose types is related to a type of the actor.
    fn static_value_type_conflict(
        &self,
        actual: &[DeclarationId],
        receiver: DeclarationId,
    ) -> Option<ValueTypeConflict> {
        if actual.is_empty()
            || self.specialization_hierarchy_is_unsettled(receiver)
            || actual
                .iter()
                .any(|actual| self.specialization_hierarchy_is_unsettled(*actual))
        {
            return None;
        }
        let mut warning = None;
        for (expected, _) in self.types.effective_types(receiver).iter() {
            if !actual.iter().all(|actual| {
                self.conformance(
                    *actual,
                    *expected,
                    crate::SpecializationScope::AnySpecialization,
                ) == crate::Conformance::DoesNotConform
            }) {
                continue;
            }
            // The value's types are simultaneous constraints: one of them disjoint from the
            // expected type is enough to rule out every shared instance.
            if actual
                .iter()
                .any(|actual| self.types_are_disjoint(*actual, *expected))
            {
                // Every part also has library types, which are disjoint from a data value too. Name a
                // type the actor was given when one of those is disjoint itself.
                let given = self
                    .is_actor(receiver)
                    .then(|| self.most_specific_authored_types(receiver))
                    .flatten()
                    .and_then(|given| {
                        given.into_iter().find(|given| {
                            actual
                                .iter()
                                .any(|actual| self.types_are_disjoint(*actual, *given))
                        })
                    });
                return Some(ValueTypeConflict {
                    severity: DiagnosticSeverity::Error,
                    actual: ValueType::Types(actual.into()),
                    expected: given.unwrap_or(*expected),
                });
            }
            warning.get_or_insert(*expected);
        }
        if self.is_actor(receiver) {
            warning = warning.and_then(|_| self.unrelated_expected_type(actual, receiver));
        }
        warning.map(|expected| ValueTypeConflict {
            severity: DiagnosticSeverity::Warning,
            actual: ValueType::Types(actual.into()),
            expected,
        })
    }

    /// Whether two types provably share no instance: a class and a data type (KerML 7.4.6.1),
    /// or types under an authored disjoining (KerML 7.3.2.5), which their specializations inherit.
    fn types_are_disjoint(&self, left: DeclarationId, right: DeclarationId) -> bool {
        let class_or_data = |id: DeclarationId| {
            self.kind_of(id).and_then(|kind| {
                let kind = element_kind(kind);
                if kind.conforms_to(ElementKind::DataType) {
                    Some(true)
                } else if kind.conforms_to(ElementKind::Class) {
                    Some(false)
                } else {
                    None
                }
            })
        };
        if let (Some(left), Some(right)) = (class_or_data(left), class_or_data(right)) {
            if left != right {
                return true;
            }
        }
        let conforms = |specific: DeclarationId, general: DeclarationId| {
            self.conformance(
                specific,
                general,
                crate::SpecializationScope::AnySpecialization,
            ) == crate::Conformance::Conforms
        };
        let disjoint_from = |specific: DeclarationId, other: DeclarationId| {
            std::iter::once(specific)
                .chain(
                    self.types
                        .specialization()
                        .entries(specific)
                        .iter()
                        .map(|(general, _)| *general),
                )
                .any(|general| {
                    self.types
                        .operands_of(general, crate::index::types::SetOperator::Disjoint)
                        .any(|target| conforms(other, target))
                })
        };
        disjoint_from(left, right) || disjoint_from(right, left)
    }

    /// Reports unit tokens that name no unit, name several, or measure another quantity than the
    /// receiving feature's.
    ///
    /// SysML 9.8.9.1: the measurement reference "must have a quantity dimension that is the same
    /// as the quantity dimension of the scalar quantity attribute being bound, assigned, defaulted
    /// or compared". The rule is about the dimension, so only two known, different dimensions are
    /// an error. A unit of another type with the same dimension (joules for a torque), or of a
    /// type whose dimension the library does not decide, is a warning.
    pub(crate) fn collect_unit_conformance(
        &self,
        document: DocumentIdx,
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), ResolutionError> {
        let assigned = self
            .storage
            .assignments
            .iter()
            .filter_map(|assignment| {
                let ResolutionStatus::Resolved(target) =
                    self.resolution.outcome(assignment.referent?)?
                else {
                    return None;
                };
                Some((assignment.assignment, target))
            })
            .collect::<std::collections::BTreeMap<_, _>>();
        let mut judged = std::collections::BTreeSet::new();
        for unit in self.expressions.all_units().iter() {
            if unit.document != document {
                continue;
            }
            let location = DiagnosticLocation {
                document: writer::document_identity(self, document).into(),
                range: document_range(&self.storage, document, &unit.span)?,
            };
            match &unit.outcome {
                UnitOutcome::UnknownSymbol => diagnostics.push(Diagnostic {
                    payload: None,
                    message: DiagnosticCode::UnknownUnitSymbol.describe().into(),
                    code: DiagnosticCode::UnknownUnitSymbol,
                    severity: DiagnosticSeverity::Warning,
                    origin: DiagnosticOrigin::Semantic,
                    subject: self.symbol_id(unit.declaration),
                    location,
                    related: Box::default(),
                }),
                UnitOutcome::Ambiguous(candidates) => {
                    let mut related = Vec::with_capacity(candidates.len());
                    for candidate in candidates.iter() {
                        related.push(self.related_declaration(*candidate, RELATED_UNIT_CANDIDATE)?);
                    }
                    diagnostics.push(Diagnostic {
                        payload: None,
                        message: DiagnosticCode::AmbiguousUnitSymbol.describe().into(),
                        code: DiagnosticCode::AmbiguousUnitSymbol,
                        severity: DiagnosticSeverity::Warning,
                        origin: DiagnosticOrigin::Semantic,
                        subject: self.symbol_id(unit.declaration),
                        location,
                        related: related.into_boxed_slice(),
                    });
                }
                // A unit this layer cannot decode, and a publication with no catalog to decode it
                // against, are published states rather than faults in the model: the first is a
                // parser contract this engine does not extend, the second an input the workspace
                // did not supply.
                UnitOutcome::UnsupportedExpression | UnitOutcome::CatalogUnavailable => {}
                UnitOutcome::Unresolved => {}
                UnitOutcome::Resolved {
                    unit: resolved_unit,
                    dimensions,
                } => {
                    let owner = self.value_owner(unit.declaration);
                    let receiver = assigned.get(&owner).copied().unwrap_or(owner);
                    let RequiredMeasurement::Required(expected) =
                        self.expressions.required_measurement(receiver)
                    else {
                        continue;
                    };
                    let Some((root, root_span)) = self
                        .resolved_expressions
                        .body(unit.declaration)
                        .and_then(|row| row.nodes.get(row.root? as usize))
                        .map(|node| (&node.kind, &node.span))
                    else {
                        continue;
                    };
                    let expected_dimension =
                        self.physical_dimensions.for_measurement_types(expected);
                    // Only a value written with one unit is measured by that token. The units of
                    // `5 [kW] * 3 [h]` say what the value measures together, so a compound value
                    // is judged once, by the dimension its operators give it.
                    let literal = matches!(
                        root,
                        crate::expression::RawExpressionNodeKind::Literal(
                            EvaluatedScalar::Quantity { .. }
                        )
                    );
                    let actual_dimension = if literal {
                        self.physical_dimensions.for_measurement_types(dimensions)
                    } else if judged.insert(unit.declaration) {
                        self.physical_dimensions
                            .for_measured_value(unit.declaration)
                    } else {
                        None
                    };
                    let mismatch = actual_dimension
                        .zip(expected_dimension)
                        .filter(|(actual, expected)| actual != expected);
                    if mismatch.is_none()
                        && (!literal
                            || dimensions.iter().any(|dimension| {
                                expected
                                    .iter()
                                    .any(|want| conforms(&self.types, *dimension, *want))
                            })
                            || self.has_documented_standard_unit_compatibility(
                                *resolved_unit,
                                dimensions,
                                expected,
                            ))
                    {
                        continue;
                    }
                    let mut related = Vec::with_capacity(expected.len());
                    for want in expected.iter() {
                        related.push(self.related_declaration(*want, RELATED_EXPECTED_DIMENSION)?);
                    }
                    let (code, severity, message) = match mismatch {
                        Some((actual, expected)) => (
                            DiagnosticCode::IncompatibleUnitDimension,
                            DiagnosticSeverity::Error,
                            self.value_dimension_message(actual, receiver, expected),
                        ),
                        None => (
                            DiagnosticCode::UnitOfAnotherQuantity,
                            DiagnosticSeverity::Warning,
                            DiagnosticCode::UnitOfAnotherQuantity.describe().into(),
                        ),
                    };
                    diagnostics.push(Diagnostic {
                        payload: None,
                        message,
                        code,
                        severity,
                        origin: DiagnosticOrigin::Semantic,
                        subject: self.symbol_id(owner),
                        location: if literal {
                            location
                        } else {
                            DiagnosticLocation {
                                document: writer::document_identity(self, document).into(),
                                range: document_range(&self.storage, document, root_span)?,
                            }
                        },
                        related: related.into_boxed_slice(),
                    });
                }
            }
        }
        // A value written without a unit has the dimension of the quantities it is read from
        // (`mass = length`), or dimension 1 when it is read from numbers (`mass = count`). The
        // same sentence of the specification compares it.
        let number = Dimension::default();
        let values = self.physical_dimensions.measured_values().chain(
            self.physical_dimensions
                .number_values()
                .map(|value| (value, &number)),
        );
        for (value, actual) in values {
            let Some(row) = self
                .resolved_expressions
                .body(value)
                .filter(|row| row.document == document)
            else {
                continue;
            };
            if !self.expressions.units(value).is_empty() {
                continue;
            }
            let owner = self.value_owner(value);
            let receiver = assigned.get(&owner).copied().unwrap_or(owner);
            let RequiredMeasurement::Required(expected_types) =
                self.expressions.required_measurement(receiver)
            else {
                continue;
            };
            let Some(expected) = self
                .physical_dimensions
                .for_measurement_types(expected_types)
                .filter(|expected| *expected != actual)
            else {
                continue;
            };
            let Some(root) = row.root.and_then(|root| row.nodes.get(root as usize)) else {
                continue;
            };
            let mut related = Vec::with_capacity(expected_types.len());
            for want in expected_types.iter() {
                related.push(self.related_declaration(*want, RELATED_EXPECTED_DIMENSION)?);
            }
            diagnostics.push(Diagnostic {
                payload: None,
                message: if std::ptr::eq(actual, &number) {
                    format!(
                        "This value is a number that has no unit, but {} has quantity dimension \
                         {}. Give the number a unit, as in `count [kg]` for a mass.",
                        self.receiver_text(receiver),
                        self.dimension_text(expected),
                    )
                    .into()
                } else {
                    self.value_dimension_message(actual, receiver, expected)
                },
                code: DiagnosticCode::IncompatibleUnitDimension,
                severity: DiagnosticSeverity::Error,
                origin: DiagnosticOrigin::Semantic,
                subject: self.symbol_id(owner),
                location: DiagnosticLocation {
                    document: writer::document_identity(self, document).into(),
                    range: document_range(&self.storage, document, &root.span)?,
                },
                related: related.into_boxed_slice(),
            });
        }
        Ok(())
    }

    /// The feature an expression gives a value to: the owner of the result expression of a body,
    /// or the declaration that holds the expression itself.
    fn value_owner(&self, expression: DeclarationId) -> DeclarationId {
        self.storage
            .declaration_facts(expression)
            .filter(|facts| facts.expression_result.is_some())
            .and_then(|_| self.storage.declaration(expression))
            .and_then(|declaration| declaration.owner)
            .unwrap_or(expression)
    }

    fn value_dimension_message(
        &self,
        actual: &Dimension,
        receiver: DeclarationId,
        expected: &Dimension,
    ) -> Box<str> {
        format!(
            "This value has quantity dimension {}, but {} has quantity dimension {}.",
            self.dimension_text(actual),
            self.receiver_text(receiver),
            self.dimension_text(expected),
        )
        .into()
    }

    fn receiver_text(&self, receiver: DeclarationId) -> String {
        self.effective_name(receiver)
            .or_else(|| self.effective_short_name(receiver))
            .map(|name| format!("feature '{name}'"))
            .unwrap_or_else(|| "the receiving feature".into())
    }

    /// Reports each expression that measures by a unit the library declares with a wrong factor,
    /// alone (`2 [tonne]`), in a compound (`[tonne/m^3]`) or in a unit of the model's own
    /// (`:>> referenceUnit = tonne`).
    fn collect_misdeclared_units(
        &self,
        document: DocumentIdx,
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), ResolutionError> {
        let misdeclared =
            MISDECLARED_UNITS.map(|unit| (find_anchor(&self.storage, unit.path), unit.correction));
        if misdeclared.iter().all(|(unit, _)| unit.is_none()) {
            return Ok(());
        }
        for (index, reference) in self.storage.references.iter().enumerate() {
            if !matches!(
                reference.kind,
                ReferenceKind::QuantityUnit | ReferenceKind::ExpressionOperand
            ) || reference.target.document != document
            {
                continue;
            }
            let id =
                AuthoredReferenceId::from_index(index).map_err(|_| ResolutionError::Capacity)?;
            let Some(ResolutionStatus::Resolved(target)) = self.resolution.outcome(id) else {
                continue;
            };
            let Some((_, correction)) = misdeclared.iter().find(|(unit, _)| *unit == Some(target))
            else {
                continue;
            };
            diagnostics.push(Diagnostic {
                payload: None,
                message: (*correction).into(),
                code: DiagnosticCode::LibraryUnitWrongFactor,
                severity: DiagnosticSeverity::Warning,
                origin: DiagnosticOrigin::Semantic,
                subject: self.symbol_id(reference.source),
                location: DiagnosticLocation {
                    document: writer::document_identity(self, document).into(),
                    range: document_range(&self.storage, document, &reference.span)?,
                },
                related: Box::from([
                    self.related_declaration(target, conformance::RELATED_DECLARED)?
                ]),
            });
        }
        Ok(())
    }

    /// Recognize the pinned library's documented uses that its nominal types do not express.
    /// The resolved unit and its nominal type are preserved in the semantic model.
    fn has_documented_standard_unit_compatibility(
        &self,
        unit: DeclarationId,
        actual: &[DeclarationId],
        expected: &[DeclarationId],
    ) -> bool {
        let ([actual], [expected]) = (actual, expected) else {
            return false;
        };
        let is_standard = |id, package, member| {
            self.storage.declaration(id).is_some_and(|declaration| {
                self.storage
                    .document(declaration.document)
                    .is_some_and(|document| {
                        document.role == source_identity::SourceRole::StandardLibrary
                    })
                    && declaration
                        .name
                        .resolved()
                        .and_then(|name| self.storage.symbol(name))
                        == Some(member)
                    && owner_path_matches(&self.storage, declaration.owner, &[package])
            })
        };
        // Standard volt typing (issue #519).
        (is_standard(unit, "SI", "volt")
            && is_standard(*actual, "ISQElectromagnetism", "ElectricPotentialUnit")
            && is_standard(*expected, "ISQElectromagnetism", "ElectricPotentialDifferenceUnit"))
            // ISQThermodynamics documents °C for the difference from the ice point.
            || (is_standard(unit, "SI", "degree celsius (temperature difference)")
                && is_standard(*actual, "ISQ", "TemperatureDifferenceUnit")
                && is_standard(*expected, "ISQThermodynamics", "CelsiusTemperatureUnit"))
    }

    /// Reports constraint bodies and view filters that evaluate to something other than a Boolean.
    ///
    /// Both rules read settled facts rather than the authored text. A constraint body is judged by
    /// its folded value, or when it does not fold by its resolved tree's [`BooleanResult`]; a view
    /// filter only by its folded value. Anything left undecided is not reported, so a limit of the
    /// evaluator never becomes a fault in the model.
    pub(crate) fn collect_boolean_expressions(
        &self,
        document: DocumentIdx,
        declared: &[DeclarationId],
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), ResolutionError> {
        for id in declared.iter().copied() {
            let declaration = self
                .storage
                .declaration(id)
                .ok_or(ResolutionError::InvalidStorage)?;
            if let Some(operator) = self
                .storage
                .declaration_facts(id)
                .and_then(|facts| facts.collection_body)
            {
                self.collect_collection_body(id, operator, diagnostics)?;
                continue;
            }
            if self.is_action_condition(id, declaration.kind, declaration.owner) {
                if self.condition_is_non_boolean(id) {
                    let mut diagnostic = self.declaration_diagnostic(
                        id,
                        DiagnosticCode::ActionConditionNonBoolean,
                        DiagnosticSeverity::Error,
                    )?;
                    let node_span = self
                        .resolved_expressions
                        .body(id)
                        .and_then(|row| {
                            let node = row.root.and_then(|root| row.nodes.get(root as usize))?;
                            (row.document == declaration.document && node.span.len > 0)
                                .then_some(node.span)
                        })
                        .or_else(|| {
                            self.storage
                                .declaration_facts(id)
                                .and_then(|facts| facts.condition_span)
                                .filter(|span| span.len > 0)
                        });
                    if let Some(span) = node_span {
                        diagnostic.location.range =
                            document_range(&self.storage, declaration.document, &span)?;
                    }
                    diagnostics.push(diagnostic);
                }
                continue;
            }
            if !states_a_constraint(declaration.kind) {
                continue;
            }
            self.collect_predicate_result_type(id, diagnostics)?;
            if !self.condition_is_non_boolean(id) {
                continue;
            }
            let mut diagnostic = self.declaration_diagnostic(
                id,
                DiagnosticCode::NonBooleanConstraintExpression,
                DiagnosticSeverity::Error,
            )?;
            // Report at the expression that is not Boolean, not at the declaration header.
            if let Some(row) = self.resolved_expressions.body(id) {
                if let Some(node) = row.root.and_then(|root| row.nodes.get(root as usize)) {
                    // A synthetic node (a folded literal) carries the dummy span; keep the
                    // declaration range then.
                    if row.document == declaration.document && node.span.len > 0 {
                        diagnostic.location.range =
                            document_range(&self.storage, row.document, &node.span)?;
                    }
                }
            }
            diagnostics.push(diagnostic);
        }

        for filter in self.expressions.filters().iter() {
            if filter.document != document {
                continue;
            }
            // Every form is an ElementFilterMembership, whose condition must be model-level
            // evaluable; only a settled `NotEvaluable` is reported.
            if crate::index::expressions::model_level_evaluability(
                &self.storage,
                &self.types,
                &self.expressions.anchors,
                &filter.evaluability,
            ) == crate::index::expressions::ModelLevelEvaluability::NotEvaluable
            {
                let code = DiagnosticCode::FilterConditionNotModelLevelEvaluable;
                diagnostics.push(Diagnostic {
                    payload: None,
                    message: code.describe().into(),
                    code,
                    // The Pilot's validateElementFilterMembershipIsModelLevelEvaluable is an error.
                    severity: DiagnosticSeverity::Error,
                    origin: DiagnosticOrigin::Semantic,
                    subject: self.symbol_id(filter.owner),
                    location: DiagnosticLocation {
                        document: writer::document_identity(self, document).into(),
                        range: document_range(&self.storage, document, &filter.span)?,
                    },
                    related: Box::default(),
                });
            }
            // A view filter and a package-level import filter are the same Boolean question at two
            // sites, and each keeps its own code because a consumer suppresses them separately.
            let code = match filter.form {
                FilterForm::View => DiagnosticCode::NonBooleanViewFilter,
                FilterForm::PackageImport | FilterForm::Import => {
                    DiagnosticCode::InvalidImportFilter
                }
                FilterForm::Rendering | FilterForm::Expose => continue,
            };
            // validateElementFilterMembershipIsBoolean (KerML 8.3.4.13.2): a condition that folds
            // to a non-Boolean value, or a constructor whose type is not Boolean (its result is
            // typed by that type), cannot have a Boolean result.
            let non_boolean = match filter.state.value() {
                Some(value) => !matches!(value, EvaluatedScalar::Boolean(_)),
                None => filter.constructed_type.is_some_and(|constructed| {
                    self.expressions.anchors.boolean.is_some_and(|boolean| {
                        !self.types.specialization().reaches(
                            constructed,
                            boolean,
                            crate::index::types::ScopeBits::AnySpecialization,
                        )
                    })
                }),
            };
            if !non_boolean {
                continue;
            }
            diagnostics.push(Diagnostic {
                payload: None,
                message: code.describe().into(),
                code,
                // The Pilot's validateElementFilterMembershipIsBoolean is an error.
                severity: DiagnosticSeverity::Error,
                origin: DiagnosticOrigin::Semantic,
                subject: self.symbol_id(filter.owner),
                location: DiagnosticLocation {
                    document: writer::document_identity(self, document).into(),
                    range: document_range(&self.storage, document, &filter.span)?,
                },
                related: Box::default(),
            });
        }
        Ok(())
    }

    /// KerML 8.3.4.8.8 `validateInvocationExpressionParameterRedefinition` /
    /// `validateInvocationExpressionNoDuplicateParameterRedefinition` and KerML 8.3.4.8.3
    /// `validateConstructorExpressionNoDuplicateFeatureRedefinition` over named arguments.
    ///
    /// A named argument's Feature owns the authored Redefinition of the parameter it names, which
    /// resolves among the members of the instantiated type. For an invocation that target must be
    /// an input (`in`/`inout`) parameter; two arguments of one container must not redefine the
    /// same target. A positional argument's redefinition is implied by its position
    /// (`checkFeatureParameterRedefinition`), which this publication does not derive, so it is
    /// left unanswered, as is a named argument whose parameter did not settle.
    pub(crate) fn collect_instantiation_argument_redefinitions(
        &self,
        document: DocumentIdx,
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), ResolutionError> {
        use crate::lower::facts::InstantiationForm;
        let mut parameters = std::collections::BTreeMap::new();
        for (index, reference) in self.storage.references.iter().enumerate() {
            if reference.kind == ReferenceKind::Redefinition
                && crate::resolve::root_narrowing(reference).is_some()
            {
                let id = AuthoredReferenceId::from_index(index)
                    .map_err(|_| ResolutionError::Capacity)?;
                parameters.insert(reference.source, id);
            }
        }
        let mut bound: std::collections::BTreeSet<(DeclarationId, DeclarationId)> =
            std::collections::BTreeSet::new();
        for (index, declaration) in self.storage.declarations.iter().enumerate() {
            if declaration.document != document {
                continue;
            }
            let Some(argument) = self.storage.declaration_facts[index].instantiation_argument
            else {
                continue;
            };
            if !argument.named {
                continue;
            }
            let id = DeclarationId::from_index(index).map_err(|_| ResolutionError::Capacity)?;
            let (Some(container), Some(reference)) = (declaration.owner, parameters.get(&id))
            else {
                return Err(ResolutionError::InvalidStorage);
            };
            let Some(ResolutionStatus::Resolved(parameter)) = self.resolution.outcome(*reference)
            else {
                continue;
            };
            let (code, severity) = if argument.form == InstantiationForm::Invocation
                && !matches!(
                    crate::model::element_kind::effective_direction(
                        self.effective_membership_role(parameter),
                        self.storage
                            .declaration_facts(parameter)
                            .and_then(|facts| facts.direction),
                    ),
                    Some(ParameterDirection::In) | Some(ParameterDirection::InOut)
                ) {
                // Stays a warning: the publication does not yet settle every parameter an
                // argument can name (OMG corpus `invocation_argument_redefines_no_parameter`
                // sites the Pilot accepts).
                (
                    DiagnosticCode::InvocationArgumentRedefinesNoParameter,
                    DiagnosticSeverity::Warning,
                )
            } else if !bound.insert((container, parameter)) {
                match argument.form {
                    InstantiationForm::Invocation => (
                        DiagnosticCode::InvocationDuplicateParameterRedefinition,
                        DiagnosticSeverity::Error,
                    ),
                    InstantiationForm::Constructor => (
                        DiagnosticCode::ConstructorDuplicateFeatureRedefinition,
                        DiagnosticSeverity::Error,
                    ),
                }
            } else {
                continue;
            };
            diagnostics.push(Diagnostic {
                payload: None,
                message: code.describe().into(),
                code,
                severity,
                origin: DiagnosticOrigin::Semantic,
                subject: self.symbol_id(id),
                location: DiagnosticLocation {
                    document: writer::document_identity(self, document).into(),
                    range: document_range(&self.storage, document, &declaration.span)?,
                },
                related: Box::from([
                    self.related_declaration(parameter, conformance::RELATED_DECLARED)?
                ]),
            });
        }
        Ok(())
    }

    /// KerML 8.3.4.8.5 `validateFeatureReferenceExpressionReferentIsFeature`: the referent of a
    /// `FeatureReferenceExpression` is a Feature.
    ///
    /// Only an `ExpressionOperand` lowered in feature-reference position
    /// ([`ExpressionOperandRole::FeatureReference`]) is such an expression; the operand of `meta`,
    /// a `->f g` function reference and an `accept T` payload type legitimately name other
    /// elements. An unresolved or ambiguous referent is its own diagnostic and is left unanswered.
    pub(crate) fn collect_feature_reference_referents(
        &self,
        document: DocumentIdx,
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), ResolutionError> {
        for (index, reference) in self.storage.references.iter().enumerate() {
            if reference.kind != ReferenceKind::ExpressionOperand
                || reference.flags.operand_role != Some(ExpressionOperandRole::FeatureReference)
                || reference.target.document != document
            {
                continue;
            }
            let id =
                AuthoredReferenceId::from_index(index).map_err(|_| ResolutionError::Capacity)?;
            let Some(ResolutionStatus::Resolved(target)) = self.resolution.outcome(id) else {
                continue;
            };
            let Some(kind) = self.kind_of(target).map(element_kind) else {
                return Err(ResolutionError::InvalidStorage);
            };
            if kind.conforms_to(ElementKind::Feature) {
                continue;
            }
            diagnostics.push(Diagnostic {
                payload: None,
                message: DiagnosticCode::FeatureReferenceReferentNotFeature
                    .describe()
                    .into(),
                code: DiagnosticCode::FeatureReferenceReferentNotFeature,
                severity: DiagnosticSeverity::Error,
                origin: DiagnosticOrigin::Semantic,
                subject: self.symbol_id(reference.source),
                location: DiagnosticLocation {
                    document: writer::document_identity(self, document).into(),
                    range: document_range(&self.storage, document, &reference.span)?,
                },
                related: Box::from([
                    self.related_declaration(target, conformance::RELATED_DECLARED)?
                ]),
            });
        }
        Ok(())
    }

    /// KerML 8.3.4.8.8 `validateInvocationExpressionInstantiatedType`: the instantiated type of
    /// an invocation is a Behavior, or a Feature typed by a Behavior.
    ///
    /// A Feature callee's types are its canonical non-redundant type set
    /// ([`TypeIndex::feature_types`], the Pilot's `Feature::type`). The Pilot additionally requires
    /// that set to be a single type; this rule accepts any set containing a Behavior. A Feature
    /// callee with no settled type -- an unresolved typing, or the implied library typing of an
    /// untyped step when the library is not admitted -- is left unanswered rather than reported.
    pub(crate) fn collect_invocation_instantiated_types(
        &self,
        document: DocumentIdx,
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), ResolutionError> {
        for invocation in self.expressions.invocations().iter() {
            if invocation.document != document {
                continue;
            }
            let Some(kind) = self.kind_of(invocation.callee).map(element_kind) else {
                return Err(ResolutionError::InvalidStorage);
            };
            if kind.conforms_to(ElementKind::Behavior) {
                continue;
            }
            if kind.conforms_to(ElementKind::Feature) {
                if self.specialization_hierarchy_is_unsettled(invocation.callee) {
                    continue;
                }
                let types = self.types.feature_types(invocation.callee);
                if types.is_empty()
                    || types.iter().any(|general| {
                        self.kind_of(*general).is_some_and(|kind| {
                            element_kind(kind).conforms_to(ElementKind::Behavior)
                        })
                    })
                {
                    continue;
                }
            }
            diagnostics.push(Diagnostic {
                payload: None,
                message: DiagnosticCode::InvocationInstantiatedTypeNotBehavior
                    .describe()
                    .into(),
                code: DiagnosticCode::InvocationInstantiatedTypeNotBehavior,
                severity: DiagnosticSeverity::Error,
                origin: DiagnosticOrigin::Semantic,
                subject: self.symbol_id(invocation.declaration),
                location: DiagnosticLocation {
                    document: writer::document_identity(self, document).into(),
                    range: document_range(&self.storage, document, &invocation.span)?,
                },
                related: Box::from([self.related_declaration(invocation.callee, RELATED_CALLEE)?]),
            });
        }
        Ok(())
    }

    /// KerML 8.3.4.12.2 `validateMetadataFeatureBody`: every value in the body of a metadata
    /// feature is model-level evaluable. An invocation of a function declared outside the
    /// standard library (a user `calc def`) is not (KerML 8.3.4.8, `modelLevelEvaluable`), so it
    /// is reported at the call wherever it sits under the metadata usage, as the Pilot reports
    /// "Must be model-level evaluable". A metadata definition's own body is not a metadata
    /// feature, so the walk stops at the first definition or namespace.
    pub(crate) fn collect_metadata_body_invocations(
        &self,
        document: DocumentIdx,
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), ResolutionError> {
        for invocation in self.expressions.invocations().iter() {
            if invocation.document != document {
                continue;
            }
            let callee_is_library = self
                .storage
                .declaration(invocation.callee)
                .and_then(|callee| self.storage.document(callee.document))
                .is_some_and(|callee| callee.role == source_identity::SourceRole::StandardLibrary);
            if callee_is_library {
                continue;
            }
            let mut current = Some(invocation.declaration);
            let mut in_metadata_body = false;
            while let Some(id) = current {
                let Some(declaration) = self.storage.declaration(id) else {
                    return Err(ResolutionError::InvalidStorage);
                };
                if declaration.kind == DeclarationKind::MetadataUsage {
                    in_metadata_body = true;
                    break;
                }
                if !crate::resolve::is_usage_declaration(declaration.kind)
                    && !crate::resolve::is_feature_declaration(declaration.kind)
                {
                    break;
                }
                current = declaration.owner;
            }
            if !in_metadata_body {
                continue;
            }
            let code = DiagnosticCode::MetadataBodyValueNotModelLevelEvaluable;
            diagnostics.push(Diagnostic {
                payload: None,
                message: code.describe().into(),
                code,
                severity: DiagnosticSeverity::Error,
                origin: DiagnosticOrigin::Semantic,
                subject: self.symbol_id(invocation.declaration),
                location: DiagnosticLocation {
                    document: writer::document_identity(self, document).into(),
                    range: document_range(&self.storage, document, &invocation.span)?,
                },
                related: Box::from([self.related_declaration(invocation.callee, RELATED_CALLEE)?]),
            });
        }
        Ok(())
    }

    /// KerML 8.3.4.12.2 `validateMetadataFeatureBody`: a metadata body value that applies `~`
    /// is not model-level evaluable, because `DataFunctions::'~'` is not a model-level evaluable
    /// function. The Pilot reports it as "Must be model-level evaluable".
    pub(crate) fn collect_metadata_body_bit_not_values(
        &self,
        document: DocumentIdx,
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), ResolutionError> {
        for (index, declaration) in self.storage.declarations.iter().enumerate() {
            if declaration.document != document
                || !self.storage.declaration_facts[index].metadata_value_applies_bit_not
            {
                continue;
            }
            let id = DeclarationId::from_index(index).map_err(|_| ResolutionError::Capacity)?;
            let code = DiagnosticCode::MetadataBodyValueNotModelLevelEvaluable;
            diagnostics.push(
                self.declaration_message_diagnostic(
                    id,
                    code,
                    DiagnosticSeverity::Error,
                    Some(
                        "A value in a metadata body must be model-level evaluable; `~` is not a \
                     model-level evaluable function."
                            .to_owned(),
                    ),
                )?,
            );
        }
        Ok(())
    }

    /// SysML 8.3.17.17 `validateTriggerInvocationExpressionWhenArgument`, `...AtArgument` and
    /// `...AfterArgument`: the argument of a `when` trigger is Boolean, of an `at` trigger a
    /// `Time::TimeInstantValue`, of an `after` trigger an `ISQBase::DurationValue`.
    ///
    /// The argument's result type is known for a literal (its `LiteralExpression` type) and for a
    /// feature reference (the settled feature's canonical types). Any other argument -- a quantity
    /// with a unit, an operator, an invocation -- has a result type this publication does not
    /// derive, and is left unanswered, as is a reference that did not settle, a feature whose
    /// types or specializations did not, and a library type this publication does not admit.
    pub(crate) fn collect_trigger_invocation_arguments(
        &self,
        document: DocumentIdx,
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), ResolutionError> {
        use crate::lower::facts::LiteralKind;
        use crate::lower::facts::TriggerArgument;
        use crate::lower::facts::TriggerInvocationKind;
        use crate::resolve::implied::resolve_library_specialization_anchor;
        use crate::resolve::implied::LibrarySpecializationAnchor;
        let triggers = self
            .storage
            .trigger_invocations
            .iter()
            .filter(|trigger| {
                self.storage
                    .declaration(trigger.expression)
                    .is_some_and(|declaration| declaration.document == document)
            })
            .collect::<Vec<_>>();
        if triggers.is_empty() {
            return Ok(());
        }
        let anchor = |path| match resolve_library_specialization_anchor(&self.storage, path) {
            LibrarySpecializationAnchor::Resolved(anchor) => Some(anchor),
            LibrarySpecializationAnchor::Missing | LibrarySpecializationAnchor::Ambiguous(_) => {
                None
            }
        };
        let boolean = anchor("ScalarValues::Boolean");
        let time_instant = anchor("Time::TimeInstantValue");
        let duration = anchor("ISQBase::DurationValue");
        for trigger in triggers {
            let trigger_kind = self
                .storage
                .declaration_facts(trigger.expression)
                .and_then(|facts| facts.trigger_kind)
                .ok_or(ResolutionError::InvalidStorage)?;
            let (expected, code) = match trigger_kind {
                TriggerInvocationKind::When => {
                    (boolean, DiagnosticCode::TriggerWhenArgumentNotBoolean)
                }
                TriggerInvocationKind::At => (
                    time_instant,
                    DiagnosticCode::TriggerAtArgumentNotTimeInstant,
                ),
                TriggerInvocationKind::After => {
                    (duration, DiagnosticCode::TriggerAfterArgumentNotDuration)
                }
            };
            let conforms = match trigger.argument {
                // A Boolean literal is a `LiteralBoolean`; no other literal's type is Boolean, a
                // time instant or a duration, whatever the library admits.
                TriggerArgument::Literal(kind) => Some(
                    kind == LiteralKind::Boolean && trigger_kind == TriggerInvocationKind::When,
                ),
                TriggerArgument::FeatureReference(reference) => {
                    match (self.resolution.outcome(reference), expected) {
                        (Some(ResolutionStatus::Resolved(feature)), Some(expected))
                            if self.kind_of(feature).is_some_and(|kind| {
                                element_kind(kind).conforms_to(ElementKind::Feature)
                            }) && !self.specialization_hierarchy_is_unsettled(feature) =>
                        {
                            let types = self.types.feature_types(feature);
                            let mut verdict = if types.is_empty() { None } else { Some(false) };
                            for general in types {
                                match self.conformance(
                                    general,
                                    expected,
                                    crate::SpecializationScope::AnySpecialization,
                                ) {
                                    crate::Conformance::Conforms => {
                                        verdict = Some(true);
                                        break;
                                    }
                                    crate::Conformance::DoesNotConform => {}
                                    crate::Conformance::Indeterminate(_) => verdict = None,
                                }
                            }
                            verdict
                        }
                        _ => None,
                    }
                }
                // A `when` argument that is an operator or another compound expression is judged
                // by the same result-type derivation as a transition guard: a comparison is a
                // Boolean, arithmetic over non-Boolean operands is not.
                TriggerArgument::Other if trigger_kind == TriggerInvocationKind::When => {
                    match self.boolean_result(trigger.expression) {
                        BooleanResult::Boolean => Some(true),
                        BooleanResult::NonBoolean => Some(false),
                        BooleanResult::Undecided => None,
                    }
                }
                TriggerArgument::Other => None,
            };
            if conforms == Some(false) {
                diagnostics.push(self.declaration_diagnostic(
                    trigger.expression,
                    code,
                    DiagnosticSeverity::Error,
                )?);
            }
        }
        Ok(())
    }

    /// Reports a calculation invocation that binds fewer arguments than the callee has parameters.
    pub(crate) fn collect_invocation_arity(
        &self,
        document: DocumentIdx,
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), ResolutionError> {
        let mut input_parameters: Option<std::collections::BTreeMap<DeclarationId, u32>> = None;
        for invocation in self.expressions.invocations().iter() {
            if invocation.document != document {
                continue;
            }
            if invocation.supplied > invocation.required {
                let parameters = match &input_parameters {
                    Some(parameters) => parameters,
                    None => input_parameters.insert(self.owned_input_parameter_counts()),
                };
                if let Some(diagnostic) =
                    self.invocation_excess_arguments(document, invocation, parameters)?
                {
                    diagnostics.push(diagnostic);
                }
                continue;
            }
            if invocation.supplied == invocation.required {
                continue;
            }
            let callee = self
                .storage
                .declaration(invocation.callee)
                .ok_or(ResolutionError::InvalidStorage)?;
            // Only a calculation binds its parameters positionally at the call site. A part or an
            // attribute invoked as a constructor binds its features by name in a body instead, and
            // counting its features as unbound arguments would report every constructor.
            if !matches!(
                callee.kind,
                DeclarationKind::CalcDefinition | DeclarationKind::CalcUsage
            ) {
                continue;
            }
            diagnostics.push(Diagnostic {
                payload: None,
                message: DiagnosticCode::CalculationArgumentsIncomplete
                    .describe()
                    .into(),
                code: DiagnosticCode::CalculationArgumentsIncomplete,
                severity: DiagnosticSeverity::Warning,
                origin: DiagnosticOrigin::Semantic,
                subject: self.symbol_id(invocation.declaration),
                location: DiagnosticLocation {
                    document: writer::document_identity(self, document).into(),
                    range: document_range(&self.storage, document, &invocation.span)?,
                },
                related: Box::from([self.related_declaration(invocation.callee, RELATED_CALLEE)?]),
            });
        }
        Ok(())
    }
}

impl<D> SemanticModel<D> {
    /// How many `in`/`inout` parameters each declaration owns, defaulted ones included. An
    /// invocation with a named argument is recorded with `u32::MAX`, so it is never counted: a
    /// name that is not a parameter is `invocation_argument_redefines_no_parameter`'s cause.
    fn owned_input_parameter_counts(&self) -> std::collections::BTreeMap<DeclarationId, u32> {
        let mut counts = std::collections::BTreeMap::new();
        for (index, declaration) in self.storage.declarations.iter().enumerate() {
            if self.storage.declaration_facts[index]
                .instantiation_argument
                .is_some_and(|argument| argument.named)
            {
                if let Some(container) = declaration.owner {
                    counts.insert(container, u32::MAX);
                }
            }
        }
        for (index, declaration) in self.storage.declarations.iter().enumerate() {
            if !crate::model::element_kind::element_kind(declaration.kind)
                .conforms_to(crate::ElementKind::Feature)
            {
                continue;
            }
            let (Some(owner), Ok(id)) = (declaration.owner, DeclarationId::from_index(index))
            else {
                continue;
            };
            if matches!(
                self.storage
                    .declaration_facts(id)
                    .and_then(|facts| facts.direction),
                Some(ParameterDirection::In) | Some(ParameterDirection::InOut)
            ) {
                let count = counts.entry(owner).or_insert(0u32);
                *count = count.saturating_add(1);
            }
        }
        counts
    }

    /// KerML 8.3.4.8.8 `validateInvocationExpressionParameterRedefinition`: every argument of an
    /// invocation redefines one input parameter of the invoked type, so a calculation invoked
    /// with more arguments than it has input parameters has an argument that redefines none.
    ///
    /// Only a calculation whose input parameters are all its own is judged: one that specializes
    /// another calculation, or a calculation usage that is typed, subsets or redefines, can
    /// inherit parameters this count does not see.
    fn invocation_excess_arguments(
        &self,
        document: DocumentIdx,
        invocation: &crate::index::expressions::SettledInvocation,
        parameters: &std::collections::BTreeMap<DeclarationId, u32>,
    ) -> Result<Option<Diagnostic>, ResolutionError> {
        let callee = self
            .storage
            .declaration(invocation.callee)
            .ok_or(ResolutionError::InvalidStorage)?;
        if !matches!(
            callee.kind,
            DeclarationKind::CalcDefinition | DeclarationKind::CalcUsage
        ) {
            return Ok(None);
        }
        if !self
            .authored_references(
                invocation.callee,
                &[
                    ReferenceKind::Subclassification,
                    ReferenceKind::FeatureTyping,
                    ReferenceKind::Subsetting,
                    ReferenceKind::Redefinition,
                    ReferenceKind::References,
                ],
            )
            .is_empty()
        {
            return Ok(None);
        }
        if parameters.get(&invocation.declaration) == Some(&u32::MAX) {
            return Ok(None);
        }
        let available = parameters.get(&invocation.callee).copied().unwrap_or(0);
        if invocation.supplied <= available {
            return Ok(None);
        }
        let code = DiagnosticCode::InvocationTooManyArguments;
        Ok(Some(Diagnostic {
            payload: None,
            message: format!(
                "'{}' has {} input parameter{}, but this invocation supplies {} arguments.",
                self.display_name(invocation.callee),
                available,
                if available == 1 { "" } else { "s" },
                invocation.supplied,
            )
            .into(),
            code,
            severity: DiagnosticSeverity::Error,
            origin: DiagnosticOrigin::Semantic,
            subject: self.symbol_id(invocation.declaration),
            location: DiagnosticLocation {
                document: writer::document_identity(self, document).into(),
                range: document_range(&self.storage, document, &invocation.span)?,
            },
            related: Box::from([self.related_declaration(invocation.callee, RELATED_CALLEE)?]),
        }))
    }
}

/// Whether a declaration states a constraint whose expression must be Boolean.
///
/// The definition and usage of a constraint, and the three ways a usage is asserted. A requirement
/// is deliberately absent even though it specialises a constraint: its body states subject,
/// stakeholders and nested requirements rather than one Boolean expression.
pub(crate) fn states_a_constraint(kind: DeclarationKind) -> bool {
    matches!(
        kind,
        DeclarationKind::ConstraintDefinition
            | DeclarationKind::ConstraintUsage
            | DeclarationKind::AssertConstraintUsage
            | DeclarationKind::AssumeConstraintUsage
            | DeclarationKind::RequireConstraintUsage
    )
}

/// The result type a multiplicity `bound` Expression has, relative to `ScalarValues::Integer`
/// (KerML 8.3.4.11.2 `validateMultiplicityRangeBoundResultTypes`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MultiplicityBoundResult {
    /// The result specializes `ScalarValues::Integer`.
    Integer,
    /// The result is typed, and none of its types specializes `ScalarValues::Integer`.
    NonInteger,
    /// No result type is derived: an unsupported shape, an unresolved operand, an untyped
    /// referent, or no admitted `ScalarValues::Integer`. Never a verdict.
    Undecided,
}

impl<D> SemanticModel<D> {
    /// The canonical result type of a multiplicity `bound` Expression with a non-literal form: a
    /// lone feature reference is typed by its referent's types; `+`, `-`, `*` and signs over
    /// integer literals and feature references are an Integer when every referent is one.
    pub(crate) fn multiplicity_bound_result(
        &self,
        bound: DeclarationId,
    ) -> Result<MultiplicityBoundResult, ResolutionError> {
        use crate::lower::facts::MultiplicityBoundForm;
        let form = self
            .storage
            .declaration_facts(bound)
            .ok_or(ResolutionError::InvalidStorage)?
            .multiplicity_bound_form;
        let (
            Some(
                form @ (MultiplicityBoundForm::FeatureReference
                | MultiplicityBoundForm::IntegerArithmetic),
            ),
            Some(integer),
        ) = (form, self.expressions.anchors.integer)
        else {
            return Ok(MultiplicityBoundResult::Undecided);
        };
        let mut result = MultiplicityBoundResult::Integer;
        for (id, _) in self.authored_references(bound, &[ReferenceKind::ExpressionOperand]) {
            let Some(ResolutionStatus::Resolved(referent)) = self.resolution.outcome(id) else {
                return Ok(MultiplicityBoundResult::Undecided);
            };
            // A referent that authors no typing, subsetting or redefinition is typed only by
            // implied library defaults (e.g. `attribute n = mRef.flattenedSize;`): its real result
            // type is that of its value, which is not derived here.
            let types = self.types.feature_types(referent);
            if types.is_empty()
                || self
                    .authored_references(
                        referent,
                        &[
                            ReferenceKind::FeatureTyping,
                            ReferenceKind::Subsetting,
                            ReferenceKind::Redefinition,
                            ReferenceKind::References,
                        ],
                    )
                    .is_empty()
            {
                return Ok(MultiplicityBoundResult::Undecided);
            }
            if !types
                .iter()
                .any(|declared| conforms(&self.types, *declared, integer))
            {
                result = MultiplicityBoundResult::NonInteger;
            }
        }
        // Integer arithmetic over a non-Integer operand dispatches to another library function
        // whose result type is not derived here.
        Ok(match (form, result) {
            (MultiplicityBoundForm::IntegerArithmetic, MultiplicityBoundResult::NonInteger) => {
                MultiplicityBoundResult::Undecided
            }
            _ => result,
        })
    }
}

/// The result type of a condition expression relative to `ScalarValues::Boolean`, for the rules
/// that require one: a transition guard (SysML 8.3.18.8
/// `validateTransitionFeatureMembershipGuardExpression`) and a constraint body (KerML 8.3.4.7.2
/// `checkBooleanExpressionSpecialization`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BooleanResult {
    /// The result specializes `ScalarValues::Boolean`.
    Boolean,
    /// The result is typed, and none of its types is comparable with `ScalarValues::Boolean`.
    NonBoolean,
    /// No result type is derived: an unsupported shape, an unresolved operand, an untyped or
    /// behavioral referent, or no admitted `ScalarValues::Boolean`. Never a verdict.
    Undecided,
}

impl<D> SemanticModel<D> {
    /// Whether `declaration`'s condition is non-Boolean: its settled value when it folds to one,
    /// otherwise the result type of its resolved expression tree.
    /// KerML 7.4.9.4: the body of a `collect` "must have exactly one input parameter", and the
    /// body of a `select` must have one input parameter and a Boolean result. The result is
    /// judged only when it settles, as every other Boolean rule is.
    fn collect_collection_body(
        &self,
        body: DeclarationId,
        operator: crate::lower::facts::CollectionBodyOperator,
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), ResolutionError> {
        use crate::lower::facts::CollectionBodyOperator;
        let name = match operator {
            CollectionBodyOperator::Collect => "collect",
            CollectionBodyOperator::Select => "select",
        };
        let parameters = self
            .child_declarations(body)
            .iter()
            .filter(|child| {
                self.kind_of(**child) == Some(DeclarationKind::ParameterUsage)
                    && self.effective_membership_role(**child)
                        != Some(crate::MembershipRole::ReturnParameter)
            })
            .count();
        if parameters != 1 {
            diagnostics.push(self.declaration_message_diagnostic(
                body,
                DiagnosticCode::CollectionBodyParameterCount,
                DiagnosticSeverity::Error,
                Some(format!(
                    "The body of a {name} must have exactly one input parameter, but it has \
                     {parameters}."
                )),
            )?);
        }
        if operator == CollectionBodyOperator::Select && self.condition_is_non_boolean(body) {
            diagnostics.push(self.declaration_diagnostic(
                body,
                DiagnosticCode::SelectBodyNotBoolean,
                DiagnosticSeverity::Error,
            )?);
        }
        Ok(())
    }

    /// KerML 7.4.8.4 and SysML 8.3.20: the result parameter of a predicate (a constraint
    /// definition or usage) "must have type Boolean". Reported on a result parameter the
    /// constraint owns and types itself with something that is not a Boolean; an untyped or
    /// inherited result is the library's `Boolean` by construction.
    fn collect_predicate_result_type(
        &self,
        constraint: DeclarationId,
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), ResolutionError> {
        let Some(boolean) = self.expressions.anchors.boolean else {
            return Ok(());
        };
        for result in self
            .child_declarations(constraint)
            .iter()
            .copied()
            .filter(|child| {
                self.effective_membership_role(*child)
                    == Some(crate::MembershipRole::ReturnParameter)
            })
        {
            let typed = self
                .authored_references(result, &[ReferenceKind::FeatureTyping])
                .into_iter()
                .filter_map(|(id, _)| self.settled_target(id))
                .collect::<Vec<_>>();
            let wrong = typed
                .iter()
                .copied()
                .filter(|target| !conforms(&self.types, *target, boolean))
                .collect::<Vec<_>>();
            if wrong.is_empty() {
                continue;
            }
            diagnostics.push(self.declaration_message_diagnostic(
                result,
                DiagnosticCode::PredicateResultNotBoolean,
                DiagnosticSeverity::Error,
                Some(format!(
                    "The result of a constraint must be a Boolean, but it is typed by {}.",
                    self.quoted_names(&wrong)
                )),
            )?);
        }
        Ok(())
    }

    /// Whether `declaration` owns an `if`, `while`, or `until` condition expression that must
    /// evaluate to a Boolean (SysML 7.17.11 / 7.17.12 / 8.4.13.9 / 8.4.13.10).
    fn is_action_condition(
        &self,
        id: DeclarationId,
        kind: DeclarationKind,
        owner: Option<DeclarationId>,
    ) -> bool {
        if matches!(kind, DeclarationKind::If | DeclarationKind::While) {
            return true;
        }
        self.storage
            .declaration_facts(id)
            .is_some_and(|facts| facts.action_input_parameter_position == Some(3))
            && owner
                .and_then(|owner| self.kind_of(owner))
                .is_some_and(|kind| matches!(kind, DeclarationKind::While | DeclarationKind::Loop))
    }

    pub(crate) fn condition_is_non_boolean(&self, declaration: DeclarationId) -> bool {
        match self.evaluated_value(declaration) {
            Some(value) => !matches!(value, EvaluatedScalar::Boolean(_)),
            None => self.boolean_result(declaration) == BooleanResult::NonBoolean,
        }
    }

    /// The canonical result type of `declaration`'s expression body: a literal is typed by its
    /// value; a lone feature reference by its referent's types; a comparison or logical operator
    /// is a Boolean; arithmetic is a non-Boolean when every operand is one, since no
    /// `ScalarFunctions` arithmetic operator returns a Boolean.
    pub(crate) fn boolean_result(&self, declaration: DeclarationId) -> BooleanResult {
        let Some(boolean) = self.expressions.anchors.boolean else {
            return BooleanResult::Undecided;
        };
        let Some(row) = self.resolved_expressions.body(declaration) else {
            return BooleanResult::Undecided;
        };
        match (row.outcome, row.root) {
            (crate::expression::ExpressionOutcome::Resolved, Some(root)) => {
                self.node_boolean_result(&row.nodes, root, boolean)
            }
            _ => BooleanResult::Undecided,
        }
    }

    fn node_boolean_result(
        &self,
        nodes: &[crate::index::resolved_expressions::RawExpressionNode],
        node: u32,
        boolean: DeclarationId,
    ) -> BooleanResult {
        use crate::expression::ExpressionOperator as Op;
        use crate::index::resolved_expressions::RawExpressionNodeKind;
        let Some(node) = nodes.get(node as usize) else {
            return BooleanResult::Undecided;
        };
        match &node.kind {
            RawExpressionNodeKind::Literal(EvaluatedScalar::Boolean(_)) => BooleanResult::Boolean,
            RawExpressionNodeKind::Literal(_) => BooleanResult::NonBoolean,
            RawExpressionNodeKind::FeatureReference {
                target: Some(referent),
                ..
            } => self.referent_boolean_result(*referent, boolean),
            RawExpressionNodeKind::Operator { operator, operands } => match operator {
                Op::Equal
                | Op::NotEqual
                | Op::IdenticalTo
                | Op::NotIdenticalTo
                | Op::Less
                | Op::LessOrEqual
                | Op::Greater
                | Op::GreaterOrEqual
                | Op::And
                | Op::Or
                | Op::Xor
                | Op::Implies
                | Op::Not => BooleanResult::Boolean,
                Op::Add
                | Op::Subtract
                | Op::Multiply
                | Op::Divide
                | Op::Modulo
                | Op::Power
                | Op::Negate => {
                    if operands.iter().all(|operand| {
                        self.node_boolean_result(nodes, *operand, boolean)
                            == BooleanResult::NonBoolean
                    }) {
                        BooleanResult::NonBoolean
                    } else {
                        BooleanResult::Undecided
                    }
                }
            },
            RawExpressionNodeKind::FeatureReference { target: None, .. }
            | RawExpressionNodeKind::Invocation { .. }
            | RawExpressionNodeKind::Sequence { .. }
            | RawExpressionNodeKind::MetaCast { .. }
            | RawExpressionNodeKind::Unsupported { .. } => BooleanResult::Undecided,
        }
    }

    /// The result type of a feature reference, from the types its referent authors. A behavioral
    /// referent (a constraint, calculation or action usage) evaluates to its performance rather
    /// than to a value of its types, and a referent typed only by implied library defaults has the
    /// type of its value, which is not derived here.
    fn referent_boolean_result(
        &self,
        referent: DeclarationId,
        boolean: DeclarationId,
    ) -> BooleanResult {
        let Some(kind) = self.kind_of(referent) else {
            return BooleanResult::Undecided;
        };
        if element_kind(kind).conforms_to(ElementKind::Step) {
            return BooleanResult::Undecided;
        }
        let types = self.types.feature_types(referent);
        if types.is_empty()
            || self
                .authored_references(
                    referent,
                    &[
                        ReferenceKind::FeatureTyping,
                        ReferenceKind::Subsetting,
                        ReferenceKind::Redefinition,
                        ReferenceKind::References,
                    ],
                )
                .is_empty()
        {
            return BooleanResult::Undecided;
        }
        if types
            .iter()
            .any(|declared| conforms(&self.types, *declared, boolean))
        {
            return BooleanResult::Boolean;
        }
        // Effective typings are simultaneous constraints: one type unrelated to Boolean decides
        // the result, while a broad type such as `Anything` alone leaves it open.
        if types
            .iter()
            .any(|declared| !comparable(&self.types, *declared, boolean))
        {
            BooleanResult::NonBoolean
        } else {
            BooleanResult::Undecided
        }
    }
}

/// The more severe of two optional findings: an error outranks a warning.
fn more_severe(
    left: Option<ValueTypeConflict>,
    right: Option<ValueTypeConflict>,
) -> Option<ValueTypeConflict> {
    if left
        .as_ref()
        .is_some_and(|finding| finding.severity == DiagnosticSeverity::Error)
    {
        left
    } else if right
        .as_ref()
        .is_some_and(|finding| finding.severity == DiagnosticSeverity::Error)
    {
        right
    } else {
        left.or(right)
    }
}
