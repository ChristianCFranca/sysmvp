//! Rules on the values a model binds.
//!
//! - SysML 7.8.1: when enumerated values are bound to expressions, "the results of all the
//!   expressions must be distinct". Two values are judged only when both evaluated to a scalar
//!   without running the model; one that did not evaluate leaves the rule unanswered.
//! - SysML 7.27.1 (and KerML 7.4.13): "If the definition does have features, then the metadata
//!   usage must provide value bindings for all of them." Read, as `docs/spec-interpretations.md`
//!   records, for the features a binding is required for: an attribute the metadata definition
//!   owns with a lower multiplicity of at least one and no value of its own. The OMG examples
//!   leave `[0..1]` features unbound, and a feature with a default already has a value.
//! - Guidance: a value that is the feature itself (`:>> driver = driver`). The name of a value is
//!   looked up from the feature outwards (KerML 8.2.3.5), so it finds the feature before one of the
//!   same name farther out, and a binding of a feature to itself always holds.

use std::collections::BTreeSet;

use crate::lower::facts::MultiplicityBound;
use crate::model::resolver::SemanticModel;
use crate::model::DeclarationId;
use crate::model::DeclarationKind;
use crate::model::ReferenceKind;
use crate::resolve::results::ResolutionError;
use crate::Diagnostic;
use crate::DiagnosticCode;
use crate::DiagnosticSeverity;

const RELATED_FIRST_VALUE: &str = "Same value here";
const RELATED_REQUIRED_FEATURE: &str = "Required feature";
const RELATED_OUTER_FEATURE: &str = "The feature of the same name farther out";

impl<D> SemanticModel<D> {
    /// Appends the value rules of `declared`.
    pub(crate) fn collect_value_rules(
        &self,
        declared: &[DeclarationId],
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), ResolutionError> {
        let valued = self
            .storage
            .feature_values
            .iter()
            .map(|value| value.declaration)
            .collect::<BTreeSet<_>>();
        for id in declared.iter().copied() {
            if valued.contains(&id) {
                self.collect_value_of_itself(id, diagnostics)?;
            }
            match self.kind_of(id) {
                Some(DeclarationKind::EnumerationDefinition) => {
                    self.collect_distinct_enumerated_values(id, diagnostics)?;
                }
                Some(DeclarationKind::MetadataUsage | DeclarationKind::KermlMetadataFeature) => {
                    self.collect_unbound_metadata_features(id, &valued, diagnostics)?;
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn collect_value_of_itself(
        &self,
        feature: DeclarationId,
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), ResolutionError> {
        let Some(reference) = self.value_as_reference(feature) else {
            return Ok(());
        };
        if self.settled_target(reference) != Some(feature) {
            return Ok(());
        }
        let name = self.known_name(feature);
        let owner_of = |id: DeclarationId| self.storage.declaration(id)?.owner;
        // The feature of the same name that the value probably means.
        let outer = std::iter::successors(owner_of(feature).and_then(owner_of), |id| owner_of(*id))
            .find_map(|namespace| {
                self.owned_feature_members(namespace)
                    .into_iter()
                    .chain(self.inherited_feature_members(namespace))
                    .find(|member| *member != feature && self.known_name(*member) == name)
                    .map(|member| (namespace, member))
            });
        let authored = &self.storage.references[reference.index()];
        diagnostics.push(self.reference_message_diagnostic(
            authored,
            DiagnosticCode::FeatureValueIsItself,
            DiagnosticSeverity::Warning,
            match outer {
                Some((namespace, member)) => format!(
                    "The value of '{name}' is '{name}' itself, because the nearest '{name}' is the \
                     one declared here.{}",
                    self.qualified_from(namespace, member)
                        .map(|spelling| {
                            format!(
                                " To use the one of '{}', write `{spelling}`.",
                                self.known_name(namespace)
                            )
                        })
                        .unwrap_or_default(),
                ),
                None => format!("The value of '{name}' is '{name}' itself, so it says nothing."),
            },
            outer.map(|(_, member)| (member, RELATED_OUTER_FEATURE)),
        )?);
        Ok(())
    }

    fn collect_distinct_enumerated_values(
        &self,
        definition: DeclarationId,
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), ResolutionError> {
        let mut seen: Vec<(DeclarationId, crate::evaluation::EvaluatedScalar)> = Vec::new();
        for member in self.child_declarations(definition).iter().copied() {
            if self.kind_of(member) != Some(DeclarationKind::EnumerationLiteral)
                && self.effective_membership_role(member) != Some(crate::MembershipRole::Variant)
            {
                continue;
            }
            // The value an enumerated value is bound to is its FeatureValue expression.
            let Some(value) = self
                .storage
                .feature_values
                .iter()
                .find(|record| record.declaration == member && !record.is_expression_body)
                .and_then(|record| self.evaluated_value(record.value))
            else {
                continue;
            };
            if let Some((first, _)) = seen.iter().find(|(_, other)| *other == value) {
                let mut diagnostic = self.declaration_message_diagnostic(
                    member,
                    DiagnosticCode::EnumeratedValueNotDistinct,
                    DiagnosticSeverity::Error,
                    Some(format!(
                        "'{}' evaluates to the same value as '{}'; the values of an enumeration \
                         must be distinct.",
                        self.display_name(member),
                        self.display_name(*first),
                    )),
                )?;
                diagnostic.related =
                    Box::from([self.related_declaration(*first, RELATED_FIRST_VALUE)?]);
                diagnostics.push(diagnostic);
                continue;
            }
            seen.push((member, value));
        }
        Ok(())
    }

    /// The owned attributes of a metadata definition that a usage must bind.
    fn required_metadata_features(
        &self,
        definition: DeclarationId,
        valued: &BTreeSet<DeclarationId>,
    ) -> Vec<DeclarationId> {
        self.owned_feature_members(definition)
            .into_iter()
            .filter(|feature| {
                self.kind_of(*feature) == Some(DeclarationKind::AttributeUsage)
                    && !valued.contains(feature)
                    && self
                        .storage
                        .declaration_facts(*feature)
                        .is_some_and(|facts| match &facts.multiplicity {
                            None => true,
                            Some(record) => {
                                matches!(record.lower, MultiplicityBound::Literal(lower) if lower >= 1)
                            }
                        })
            })
            .collect()
    }

    fn collect_unbound_metadata_features(
        &self,
        usage: DeclarationId,
        valued: &BTreeSet<DeclarationId>,
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), ResolutionError> {
        let definitions = self.settled_targets(usage, &[ReferenceKind::FeatureTyping]);
        let [definition] = definitions.as_slice() else {
            return Ok(());
        };
        if self.kind_of(*definition) != Some(DeclarationKind::MetadataDefinition) {
            return Ok(());
        }
        let required = self.required_metadata_features(*definition, valued);
        if required.is_empty() {
            return Ok(());
        }
        let mut bound = BTreeSet::new();
        for child in self.child_declarations(usage).iter().copied() {
            // A nested body (`score { weight = purpose; }`) provides the feature's values
            // through its own members.
            if !valued.contains(&child) && self.child_declarations(child).is_empty() {
                continue;
            }
            for reference in self.outgoing_reference_ids(child).iter().copied() {
                if self.storage.references[reference.index()].kind != ReferenceKind::Redefinition {
                    continue;
                }
                match self.settled_target(reference) {
                    Some(target) => {
                        bound.insert(target);
                    }
                    // A binding whose redefined feature did not settle may bind any of them.
                    None => return Ok(()),
                }
            }
        }
        let missing = required
            .into_iter()
            .filter(|feature| !bound.contains(feature))
            .collect::<Vec<_>>();
        if missing.is_empty() {
            return Ok(());
        }
        let mut diagnostic = self.declaration_message_diagnostic(
            usage,
            DiagnosticCode::MetadataRequiredFeatureUnbound,
            DiagnosticSeverity::Error,
            Some(format!(
                "This metadata usage binds no value to {} of '{}'; a metadata usage must bind \
                 every required feature of its definition.",
                self.quoted_names(&missing),
                self.display_name(*definition),
            )),
        )?;
        diagnostic.related = missing
            .iter()
            .map(|feature| self.related_declaration(*feature, RELATED_REQUIRED_FEATURE))
            .collect::<Result<Vec<_>, _>>()?
            .into_boxed_slice();
        diagnostics.push(diagnostic);
        Ok(())
    }
}
