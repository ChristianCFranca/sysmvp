//! What an `include` says about the subject of the use case it includes.
//!
//! - SysML 7.25.1: "The subject of the included use case is the same as the subject of the
//!   containing use case, so the subject parameter of the included use case must have a definition
//!   that is compatible with the definition of the containing use case." No validation constraint
//!   states it, so it is reported as a warning.
//! - SysML 7.25.3: the subject is bound "by default" to the containing one. An include that binds it
//!   to something else is judged by what it binds it to.
//!
//! Two types are compatible when either specializes the other: a use case of every vehicle can be
//! part of one of a car, and a use case of a car can be part of one of a vehicle that is a car. Only
//! unrelated types are reported.

use crate::check::conformance::RELATED_DECLARED;
use crate::check::host::is_use_case_kind;
use crate::model::resolver::SemanticModel;
use crate::model::DeclarationId;
use crate::resolve::results::ResolutionError;
use crate::Conformance;
use crate::Diagnostic;
use crate::DiagnosticCode;
use crate::DiagnosticSeverity;
use crate::SpecializationScope;

impl<D> SemanticModel<D> {
    /// Reports an include whose subject cannot be the subject of the use case around it.
    pub(crate) fn collect_include_subject(
        &self,
        include: DeclarationId,
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), ResolutionError> {
        let Some(container) = self
            .storage
            .declaration(include)
            .and_then(|declaration| declaration.owner)
            .filter(|owner| self.kind_of(*owner).is_some_and(is_use_case_kind))
        else {
            return Ok(());
        };
        let reference = self.included_reference(include);
        let included = match reference {
            Some((reference, _)) => match self.settled_target(reference) {
                Some(included) => included,
                None => return Ok(()),
            },
            None => include,
        };
        // A subject written after an actor is already an error, and the actor redefines the subject
        // of the included use case by its position, so the types of the two are mixed.
        let parameter = self
            .child_declarations(include)
            .iter()
            .copied()
            .find(|member| {
                matches!(
                    self.effective_membership_role(*member),
                    Some(crate::MembershipRole::Subject | crate::MembershipRole::Actor)
                )
            });
        let is_subject =
            |member| self.effective_membership_role(member) == Some(crate::MembershipRole::Subject);
        if parameter.is_some_and(|parameter| !is_subject(parameter))
            && self
                .child_declarations(include)
                .iter()
                .any(|member| is_subject(*member))
        {
            return Ok(());
        }
        // An actor written first takes the place of the subject in the include itself; the use
        // case it includes still has one.
        let (Some(subject), Some(around)) = (
            self.subject_parameter(include)
                .or_else(|| self.subject_parameter(included)),
            self.subject_parameter(container),
        ) else {
            return Ok(());
        };
        let conforms = |specific: DeclarationId, general: DeclarationId| {
            self.conformance(specific, general, SpecializationScope::AnySpecialization)
        };
        // Every subject also has the types of the library subject it redefines (`Anything`), which
        // say nothing once it has one of its own.
        let types = |feature: DeclarationId| {
            let types = self.types.effective_types(feature);
            types
                .iter()
                .map(|(target, _)| *target)
                .filter(|general| {
                    !types.iter().any(|(specific, _)| {
                        specific != general
                            && conforms(*specific, *general) == Conformance::Conforms
                    })
                })
                .collect::<Vec<_>>()
        };
        let mut valued = std::collections::BTreeSet::from([subject]);
        self.collect_redefined_members(subject, &mut valued);
        let bound = valued
            .into_iter()
            .filter(|feature| {
                // The library gives every included subject the default this rule is about.
                self.is_workspace_declaration(*feature) && self.value_expression(*feature).is_some()
            })
            .map(|feature| self.bound_value_types(feature).map(<[_]>::to_vec))
            .next();
        let actual = match &bound {
            None => types(around),
            Some(Some(types)) => types.clone(),
            // A default, or a value whose type is not known.
            Some(None) => return Ok(()),
        };
        let unrelated = |left: DeclarationId, right: DeclarationId| {
            conforms(left, right) == Conformance::DoesNotConform
                && conforms(right, left) == Conformance::DoesNotConform
        };
        let Some(expected) = types(subject).into_iter().find(|expected| {
            !actual.is_empty() && actual.iter().all(|actual| unrelated(*actual, *expected))
        }) else {
            return Ok(());
        };
        let message = format!(
            "The subject of '{}' is a '{}', but {} is a {}. An included use case has the subject \
             of the use case that includes it, so the types must be compatible.",
            self.known_name(included),
            self.known_name(expected),
            match &bound {
                None => format!("the subject of '{}'", self.known_name(container)),
                Some(_) => "the value given to it here".to_owned(),
            },
            self.quoted_names(&actual),
        );
        let related = Some((subject, RELATED_DECLARED));
        let code = DiagnosticCode::IncludeSubjectTypeIncompatible;
        let severity = DiagnosticSeverity::Warning;
        diagnostics.push(match reference {
            Some((_, reference)) => {
                self.reference_message_diagnostic(reference, code, severity, message, related)?
            }
            None => {
                let mut diagnostic =
                    self.declaration_message_diagnostic(include, code, severity, Some(message))?;
                diagnostic.related =
                    Box::from([self.related_declaration(subject, RELATED_DECLARED)?]);
                diagnostic
            }
        });
        Ok(())
    }
}
