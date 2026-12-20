//! Feature subsetting and redefinition rules that read only authored relationships.
//!
//! - KerML 7.3.4.6: "If a subsetted feature is ordered, then the subsetting feature must also be
//!   ordered." Judged for an authored `subsets` (`:>`); a redefinition is not judged, because it
//!   restates a feature rather than naming a subset of it.
//! - KerML 7.3.4.6: a feature is redefined at most once in one featuring type. Two owned features
//!   that redefine the same feature leave no single redefining feature to inherit.
//! - KerML 7.4.7.2: the owned parameters of a behavior that specializes behaviors redefine, in
//!   order, the parameters of each general behavior. A parameter without an explicit redefinition
//!   gets the positional one implicitly, so only an explicit redefinition of a parameter at a
//!   different position violates it. With more than one general behavior, a general parameter
//!   left without a redefining parameter violates it as well; with one general, the parameters
//!   it does not redefine are inherited and the rule holds.
//!
//! Only declarations in the workspace are judged, and a relationship that did not settle to one
//! target leaves its rule unanswered.

use crate::check::conformance::RELATED_DECLARED;
use crate::model::element_kind::element_kind;
use crate::model::resolver::SemanticModel;
use crate::model::DeclarationId;
use crate::model::ReferenceKind;
use crate::resolve::parameter_positions::owned_parameters;
use crate::resolve::results::ResolutionError;
use crate::Diagnostic;
use crate::DiagnosticCode;
use crate::DiagnosticSeverity;
use sysml_contract::ElementKind;

impl<D> SemanticModel<D> {
    /// Reports the subsetting, redefinition and parameter-order rules of `declared`.
    pub(crate) fn collect_redefinition_rules(
        &self,
        declared: &[DeclarationId],
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), ResolutionError> {
        let parameters = owned_parameters(&self.storage)?;
        for id in declared.iter().copied() {
            self.collect_ordered_subsetting(id, diagnostics)?;
            self.collect_repeated_redefinition(id, diagnostics)?;
            self.collect_parameter_redefinition_order(id, &parameters, diagnostics)?;
        }
        Ok(())
    }

    fn is_ordered(&self, id: DeclarationId) -> bool {
        self.storage
            .declaration_facts(id)
            .is_some_and(|facts| facts.modifiers.ordered)
    }

    fn collect_ordered_subsetting(
        &self,
        id: DeclarationId,
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), ResolutionError> {
        if self.is_ordered(id) {
            return Ok(());
        }
        for (reference_id, reference) in self.authored_references(id, &[ReferenceKind::Subsetting])
        {
            let Some(target) = self.settled_target(reference_id) else {
                continue;
            };
            if !self.is_ordered(target) {
                continue;
            }
            diagnostics.push(self.reference_message_diagnostic(
                reference,
                DiagnosticCode::SubsettingNotOrdered,
                DiagnosticSeverity::Warning,
                format!(
                    "'{}' subsets the ordered feature '{}', so it must be declared `ordered` too.",
                    self.display_name(id),
                    self.display_name(target),
                ),
                Some((target, RELATED_DECLARED)),
            )?);
        }
        Ok(())
    }

    /// The owned features of `owner` that explicitly redefine each feature, in declaration order.
    ///
    /// Connector ends are left out: they are matched to the ends they redefine by position, and
    /// several ends of one connection may each narrow the same multi-valued end
    /// (`end :>> derivedRequirements ::> b; end :>> derivedRequirements ::> c;`).
    fn explicit_redefinitions(&self, owner: DeclarationId) -> Vec<(DeclarationId, DeclarationId)> {
        let mut pairs = Vec::new();
        for child in self.child_declarations(owner).iter().copied() {
            if self
                .storage
                .declaration_facts(child)
                .is_some_and(|facts| facts.modifiers.end || facts.positional_end.is_some())
            {
                continue;
            }
            for (reference_id, _) in self.authored_references(child, &[ReferenceKind::Redefinition])
            {
                if let Some(target) = self.settled_target(reference_id) {
                    pairs.push((child, target));
                }
            }
        }
        pairs
    }

    fn collect_repeated_redefinition(
        &self,
        owner: DeclarationId,
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), ResolutionError> {
        // An invocation or instantiation binds its arguments by redefining the callee's
        // parameters; a repeated argument is reported by its own rule.
        if !self.metaclass_of_kind(owner, ElementKind::Type) || self.is_within_invocation(owner) {
            return Ok(());
        }
        let pairs = self.explicit_redefinitions(owner);
        let mut reported = std::collections::BTreeSet::new();
        for (index, (redefining, target)) in pairs.iter().copied().enumerate() {
            let Some((first, _)) = pairs[..index]
                .iter()
                .copied()
                .find(|(other, other_target)| *other_target == target && *other != redefining)
            else {
                continue;
            };
            if !reported.insert(redefining) {
                continue;
            }
            let mut diagnostic = self.declaration_message_diagnostic(
                redefining,
                DiagnosticCode::FeatureRedefinedTwice,
                DiagnosticSeverity::Error,
                Some(format!(
                    "'{}' is already redefined by '{}' in '{}'; a feature can be redefined only once \
                     in one type.",
                    self.display_name(target),
                    self.display_name(first),
                    self.display_name(owner),
                )),
            )?;
            diagnostic.related = Box::from([self.related_declaration(first, RELATED_DECLARED)?]);
            diagnostics.push(diagnostic);
        }
        Ok(())
    }

    /// Whether `owner` is an Expression, or an anonymous feature an Expression owns (the
    /// instantiated feature of `new T(...)`), whose members are arguments.
    fn is_within_invocation(&self, owner: DeclarationId) -> bool {
        let is_expression = |id: DeclarationId| self.metaclass_of_kind(id, ElementKind::Expression);
        if is_expression(owner) {
            return true;
        }
        let anonymous = self
            .storage
            .declaration(owner)
            .is_some_and(|declaration| declaration.name.resolved().is_none());
        anonymous
            && self
                .enclosing(owner, |kind| {
                    crate::model::element_kind::element_kind(kind)
                        .conforms_to(ElementKind::Expression)
                })
                .is_some()
    }

    fn metaclass_of_kind(&self, id: DeclarationId, general: ElementKind) -> bool {
        self.kind_of(id)
            .is_some_and(|kind| element_kind(kind).conforms_to(general))
    }

    fn collect_parameter_redefinition_order(
        &self,
        behavior: DeclarationId,
        parameters: &[Vec<DeclarationId>],
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), ResolutionError> {
        let owned_by = |id: DeclarationId| parameters.get(id.index()).cloned().unwrap_or_default();
        if !self.metaclass_of_kind(behavior, ElementKind::Behavior) {
            return Ok(());
        }
        let generals = self
            .authored_references(behavior, &[ReferenceKind::Subclassification])
            .into_iter()
            .filter_map(|(reference_id, _)| self.settled_target(reference_id))
            .filter(|general| self.metaclass_of_kind(*general, ElementKind::Behavior))
            .collect::<Vec<_>>();
        if generals.is_empty() {
            return Ok(());
        }
        let owned = owned_by(behavior);
        for general in generals.iter().copied() {
            let inherited = owned_by(general);
            for (position, parameter) in owned.iter().copied().enumerate() {
                for (reference_id, _) in
                    self.authored_references(parameter, &[ReferenceKind::Redefinition])
                {
                    let Some(target) = self.settled_target(reference_id) else {
                        continue;
                    };
                    let Some(target_position) =
                        inherited.iter().position(|candidate| *candidate == target)
                    else {
                        continue;
                    };
                    if target_position == position {
                        continue;
                    }
                    let mut diagnostic = self.declaration_message_diagnostic(
                        parameter,
                        DiagnosticCode::ParameterRedefinitionOutOfOrder,
                        DiagnosticSeverity::Error,
                        Some(format!(
                            "Parameter {} of '{}' redefines parameter {} of '{}' ('{}'); owned \
                             parameters must redefine the general parameters in order.",
                            position + 1,
                            self.display_name(behavior),
                            target_position + 1,
                            self.display_name(general),
                            self.display_name(target),
                        )),
                    )?;
                    diagnostic.related =
                        Box::from([self.related_declaration(target, RELATED_DECLARED)?]);
                    diagnostics.push(diagnostic);
                }
            }
            if generals.len() > 1 && inherited.len() > owned.len() {
                let missing = &inherited[owned.len()..];
                let mut diagnostic = self.declaration_message_diagnostic(
                    behavior,
                    DiagnosticCode::GeneralParameterNotRedefined,
                    DiagnosticSeverity::Warning,
                    Some(format!(
                        "'{}' specializes several behaviors, so it must redefine every parameter of \
                         each; {} of '{}' {} no redefining parameter.",
                        self.display_name(behavior),
                        self.quoted_names(missing),
                        self.display_name(general),
                        if missing.len() == 1 { "has" } else { "have" },
                    )),
                )?;
                diagnostic.related = missing
                    .iter()
                    .map(|target| self.related_declaration(*target, RELATED_DECLARED))
                    .collect::<Result<Vec<_>, _>>()?
                    .into_boxed_slice();
                diagnostics.push(diagnostic);
            }
        }
        Ok(())
    }
}
