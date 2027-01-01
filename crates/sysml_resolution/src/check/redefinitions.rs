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
//! - Guidance: in a usage that says what it is a usage of, `:>> x` is expected to name a feature of
//!   that. When there is none, the name goes on to the namespaces around the usage (KerML 8.2.3.5),
//!   and the redefinition is valid but adds a feature instead of changing the inherited one.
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
            self.collect_enclosing_redefinition(id, diagnostics)?;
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

    /// `include checkTyres { actor :>> driver; }` where `checkTyres` has no `driver` and the use
    /// case around it does. Only a simple name is judged: a qualified one (`prepareTrip::driver`)
    /// says which feature it means. Three uses of a feature from outside are deliberate:
    ///
    /// - a snapshot or timeslice is a portion of what is around it;
    /// - a variant implicitly specializes the variation around it, so it has its features (SysML
    ///   7.6.7, `checkUsageVariationUsageSpecialization`);
    /// - a feature of a package belongs to no type, and the OMG training models redefine such
    ///   features to realize an interaction (`event occurrence :>> driver_a`).
    fn collect_enclosing_redefinition(
        &self,
        id: DeclarationId,
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), ResolutionError> {
        const GENERALS: &[ReferenceKind] = &[
            ReferenceKind::FeatureTyping,
            ReferenceKind::Subsetting,
            ReferenceKind::Redefinition,
            ReferenceKind::References,
        ];
        let owner_of = |id: DeclarationId| self.storage.declaration(id)?.owner;
        let Some(usage) = owner_of(id).filter(|owner| {
            self.metaclass_of_kind(*owner, ElementKind::Usage)
                && self
                    .storage
                    .declaration_facts(*owner)
                    .is_some_and(|facts| facts.portion_kind.is_none())
        }) else {
            return Ok(());
        };
        let generals = self.authored_references(usage, GENERALS);
        // Without a settled general, what the usage inherits is not known.
        let Some(general) = generals
            .first()
            .and_then(|(reference, _)| self.settled_target(*reference))
            .filter(|_| {
                generals
                    .iter()
                    .all(|(reference, _)| self.settled_target(*reference).is_some())
            })
        else {
            return Ok(());
        };
        for (reference_id, reference) in
            self.authored_references(id, &[ReferenceKind::Redefinition])
        {
            if !matches!(self.storage.paths.get(reference.path), Some(([_], false))) {
                continue;
            }
            let Some(target) = self.settled_target(reference_id) else {
                continue;
            };
            let Some(declarer) = owner_of(target) else {
                continue;
            };
            let has_member = |namespace: DeclarationId| {
                namespace == declarer || self.specializes(namespace, declarer)
            };
            let is_variant =
                self.effective_membership_role(usage) == Some(crate::MembershipRole::Variant);
            if has_member(usage)
                || (is_variant && owner_of(usage).is_some_and(has_member))
                || !self.metaclass_of_kind(declarer, ElementKind::Type)
            {
                continue;
            }
            let Some(around) = std::iter::successors(owner_of(usage), |id| owner_of(*id))
                .find(|namespace| has_member(*namespace))
            else {
                continue;
            };
            let name = self.known_name(target);
            diagnostics.push(self.reference_message_diagnostic(
                reference,
                DiagnosticCode::RedefinesEnclosingFeature,
                DiagnosticSeverity::Warning,
                format!(
                    "'{}' has no '{name}', so this redefines the '{name}' of {}.{}",
                    self.known_name(general),
                    self.effective_name(around).map_or_else(
                        || "an element around it".to_owned(),
                        |around| format!("'{around}'"),
                    ),
                    self.qualified_from(around, target)
                        .map(|name| format!(" If that is what you mean, write `{name}`."))
                        .unwrap_or_default(),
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
