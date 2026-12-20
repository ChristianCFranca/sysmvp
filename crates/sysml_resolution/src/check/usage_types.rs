//! The metaclass a usage's types must have, settled at the publication barrier.
//!
//! Every specialized usage metaclass in SysML redefines `Usage::definition` with a narrower type,
//! and some with a narrower multiplicity: `AttributeUsage::attributeDefinition : DataType [0..*]`
//! (8.3.6), `OccurrenceUsage::occurrenceDefinition : Class [0..*]` (8.3.8), `PortUsage::
//! portDefinition : PortDefinition [0..*]` (8.3.12), `RequirementUsage::requirementDefinition :
//! RequirementDefinition [0..1]` (8.3.21), and so on. Because each of those is a redefinition of a
//! derived subset of `Feature::type`, a usage whose types are not all of the narrower metaclass, or
//! that has more types than the redefined multiplicity admits, has no valid value for the property.
//! The OMG Pilot reports these as `validate*UsageType_`; the table below is the same one, keyed by
//! the usage's own metaclass.
//!
//! The rule reads the usage's `Feature::type` ([`TypeIndex::feature_types`]: every effective type,
//! with the types another of them specializes removed), restricted to the types the usage authors
//! or inherits along the subsetting, redefinition, reference and feature-chain relationships it
//! authors. That is what makes `occurrence value :> anAttribute;` a violation although it authors
//! no typing, what lets `requirement fast : Speed, FastSpeed;` have one type when `FastSpeed :>
//! Speed`, and what drops `Anything` from `ref item i :>> that;` because the implied `Item`
//! specializes it. Implied types are not judged themselves: the library default each metaclass
//! subsets is of that metaclass by construction, and an implied relationship this publication
//! derives wrongly would otherwise be reported as the author's error.
//!
//! What this rule deliberately does not judge:
//!
//! - a usage typed by another usage: [`KindViolation::TypedByUsage`] already reports that as an
//!   error at the typing reference, and a second error for the same cause is noise;
//! - a usage that references a feature of the wrong kind (`perform comp;`, `assert other;`): the
//!   reference rule of that form owns the cause;
//! - a usage whose own typing, subsetting or redefinition did not settle to one target: the
//!   unresolved, ambiguous or unsupported outcome is already its own diagnostic, and the missing
//!   type would change both halves of the rule;
//! - an attribute usage that authors no typing: the parser gives the keyword-less `:>> mass = 2;`
//!   and the members of a metadata body the attribute kind, but they are ReferenceUsages, whose
//!   rule only asks for classifiers;
//! - positional connector ends, whose lowering kind is a structural placeholder (see
//!   [`SemanticModel::declaration_family`]).
//!
//! [`TypeIndex::feature_types`]: crate::index::types::TypeIndex::feature_types
//! [`KindViolation::TypedByUsage`]: crate::check::conformance::KindViolation::TypedByUsage

use crate::check::conformance::RELATED_DECLARED;
use crate::check::host::RELATED_TARGET;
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

/// How many types a usage metaclass admits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TypeCount {
    /// `[0..*]`: any number, each of the required metaclass.
    All,
    /// `[0..1]` on a property the library always populates: exactly one, of the required metaclass.
    One,
}

/// The metaclass every type of a usage must conform to, and how many it may have.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct UsageTypeRule {
    /// The usage metaclass the rule is keyed on.
    pub(crate) usage: ElementKind,
    pub(crate) required: ElementKind,
    pub(crate) count: TypeCount,
    /// The usage noun and the definition noun the message names, e.g. `("A port", "port
    /// definitions")`.
    subject: &'static str,
    definitions: &'static str,
}

/// Why a usage's types break its metaclass rule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum UsageTypeViolation {
    /// These types are not of the required metaclass.
    WrongKind(UsageTypeRule, Vec<DeclarationId>),
    /// A `One` rule found more than one type.
    TooMany(UsageTypeRule, Vec<DeclarationId>),
    /// An attribute that is not an enumeration has an enumeration definition among several types.
    EnumerationAmongSeveral(Vec<DeclarationId>),
    /// A rule whose property no library default supplies found no type at all.
    Untyped(UsageTypeRule),
}

/// The rule for a usage of metaclass `kind`, or `None` when `kind` is not a SysML usage.
///
/// Ordered from the most specific metaclass to the most general, because a usage metaclass
/// specializes several of the ones below it (a flow is both an action and a connection, a view is
/// a part) and the most specific rule is the one whose property it redefines. Each rule's required
/// metaclass conforms to every more general rule's, so the first match is also the strictest.
pub(crate) fn usage_type_rule(kind: ElementKind) -> Option<UsageTypeRule> {
    use ElementKind as K;
    use TypeCount::{All, One};
    let rule = |usage, required, count, subject, definitions| {
        Some(UsageTypeRule {
            usage,
            required,
            count,
            subject,
            definitions,
        })
    };
    let is = |general| kind.conforms_to(general);
    if is(K::EnumerationUsage) {
        return rule(
            K::EnumerationUsage,
            K::EnumerationDefinition,
            One,
            "An enumeration",
            "one enumeration definition",
        );
    }
    if is(K::AttributeUsage) {
        return rule(
            K::AttributeUsage,
            K::DataType,
            All,
            "An attribute",
            "attribute definitions",
        );
    }
    if is(K::PortUsage) {
        return rule(
            K::PortUsage,
            K::PortDefinition,
            All,
            "A port",
            "port definitions",
        );
    }
    if is(K::FlowConnectionUsage) {
        return rule(
            K::FlowConnectionUsage,
            K::Interaction,
            All,
            "A flow",
            "flow definitions",
        );
    }
    if is(K::InterfaceUsage) {
        return rule(
            K::InterfaceUsage,
            K::InterfaceDefinition,
            All,
            "An interface",
            "interface definitions",
        );
    }
    if is(K::AllocationUsage) {
        return rule(
            K::AllocationUsage,
            K::AllocationDefinition,
            All,
            "An allocation",
            "allocation definitions",
        );
    }
    if is(K::ConnectionUsage) {
        return rule(
            K::ConnectionUsage,
            K::Association,
            All,
            "A connection",
            "connection definitions",
        );
    }
    if is(K::ViewUsage) {
        return rule(
            K::ViewUsage,
            K::ViewDefinition,
            One,
            "A view",
            "one view definition",
        );
    }
    if is(K::RenderingUsage) {
        return rule(
            K::RenderingUsage,
            K::RenderingDefinition,
            One,
            "A rendering",
            "one rendering definition",
        );
    }
    if is(K::ViewpointUsage) {
        return rule(
            K::ViewpointUsage,
            K::ViewpointDefinition,
            One,
            "A viewpoint",
            "one viewpoint definition",
        );
    }
    // `ConcernUsage::concernDefinition : ConcernDefinition [0..1]` redefines
    // `requirementDefinition` (8.3.21), so a concern typed by a plain requirement definition has no
    // valid value for it.
    if is(K::ConcernUsage) {
        return rule(
            K::ConcernUsage,
            K::ConcernDefinition,
            One,
            "A concern",
            "one concern definition",
        );
    }
    if is(K::RequirementUsage) {
        return rule(
            K::RequirementUsage,
            K::RequirementDefinition,
            One,
            "A requirement",
            "one requirement definition",
        );
    }
    if is(K::ConstraintUsage) {
        return rule(
            K::ConstraintUsage,
            K::Predicate,
            One,
            "A constraint",
            "one constraint definition",
        );
    }
    if is(K::UseCaseUsage) {
        return rule(
            K::UseCaseUsage,
            K::UseCaseDefinition,
            One,
            "A use case",
            "one use case definition",
        );
    }
    if is(K::AnalysisCaseUsage) {
        return rule(
            K::AnalysisCaseUsage,
            K::AnalysisCaseDefinition,
            One,
            "An analysis case",
            "one analysis case definition",
        );
    }
    if is(K::VerificationCaseUsage) {
        return rule(
            K::VerificationCaseUsage,
            K::VerificationCaseDefinition,
            One,
            "A verification case",
            "one verification case definition",
        );
    }
    if is(K::CaseUsage) {
        return rule(
            K::CaseUsage,
            K::CaseDefinition,
            One,
            "A case",
            "one case definition",
        );
    }
    if is(K::CalculationUsage) {
        return rule(
            K::CalculationUsage,
            K::Function,
            One,
            "A calculation",
            "one calculation definition",
        );
    }
    if is(K::StateUsage) {
        return rule(
            K::StateUsage,
            K::Behavior,
            All,
            "A state",
            "state definitions",
        );
    }
    if is(K::ActionUsage) {
        return rule(
            K::ActionUsage,
            K::Behavior,
            All,
            "An action",
            "action definitions",
        );
    }
    if is(K::MetadataUsage) {
        return rule(
            K::MetadataUsage,
            K::Metaclass,
            One,
            "A metadata usage",
            "one metadata definition",
        );
    }
    // SysML 7.11.2: "a part usage must only be defined by item definitions (including part
    // definitions) or KerML structures", and 7.10.2 says the same of an item usage. The abstract
    // syntax only filters (`itemDefinition = occurrenceDefinition->selectByKind(Structure)`),
    // so the prose is the rule. A part needs no explicit part definition: its implied `Part`
    // supplies one (7.11.2 note), so `part p : Itm;` is valid.
    if is(K::PartUsage) {
        return rule(
            K::PartUsage,
            K::Structure,
            All,
            "A part",
            "item or part definitions",
        );
    }
    if is(K::ItemUsage) {
        return rule(
            K::ItemUsage,
            K::Structure,
            All,
            "An item",
            "item definitions",
        );
    }
    if is(K::OccurrenceUsage) {
        return rule(
            K::OccurrenceUsage,
            K::Class,
            All,
            "An occurrence",
            "occurrence definitions",
        );
    }
    if is(K::Usage) {
        return rule(K::Usage, K::Classifier, All, "A usage", "definitions");
    }
    None
}

impl<D> SemanticModel<D> {
    /// The usage-type violation of one declaration, or `None` when its types satisfy its
    /// metaclass rule or the rule's operands are not settled.
    pub(crate) fn usage_type_violation(
        &self,
        declaration: DeclarationId,
    ) -> Result<Option<UsageTypeViolation>, ResolutionError> {
        let record = self
            .storage
            .declaration(declaration)
            .ok_or(ResolutionError::InvalidStorage)?;
        // An enumeration literal's type is its owning enumeration definition by construction
        // (SysML 8.3.6: an enumerated value is an EnumerationUsage typed by that definition).
        // A type it authors besides that one breaks `validateEnumerationUsageType_`, which the
        // Pilot reports as "An enumeration must be typed by one enumeration definition".
        if record.kind == DeclarationKind::EnumerationLiteral {
            let Some(rule) = usage_type_rule(ElementKind::EnumerationUsage) else {
                return Ok(None);
            };
            let authored = self.authored_types(declaration)?;
            let mut wrong = Vec::new();
            for target in authored.iter().copied() {
                if !self.metaclass(target)?.conforms_to(rule.required) {
                    wrong.push(target);
                }
            }
            if !wrong.is_empty() {
                return Ok(Some(UsageTypeViolation::WrongKind(rule, wrong)));
            }
            if let Some(owner) = record.owner {
                if authored.iter().any(|target| *target != owner) {
                    let mut types = vec![owner];
                    types.extend(authored.into_iter().filter(|target| *target != owner));
                    return Ok(Some(UsageTypeViolation::TooMany(rule, types)));
                }
            }
            return Ok(None);
        }
        if self
            .storage
            .declaration_facts(declaration)
            .is_some_and(|facts| {
                facts.positional_end.is_some() && !facts.positional_end_kind_authored
            })
        {
            return Ok(None);
        }
        let kind = element_kind(record.kind);
        let Some(rule) = usage_type_rule(kind) else {
            return Ok(None);
        };
        // SysML 8.3.6: a variant of a variation definition is a kind of that definition, so the
        // Pilot types it by the owning variation definition. An `attribute` variant of a `part`
        // variation is therefore typed by a part definition, which breaks its usage-type rule.
        if self.effective_membership_role(declaration) == Some(crate::MembershipRole::Variant) {
            if let Some(owner) = record.owner.filter(|owner| self.is_variation(*owner)) {
                let owner_kind = self.metaclass(owner)?;
                if owner_kind.conforms_to(ElementKind::Definition)
                    && !owner_kind.conforms_to(rule.required)
                {
                    return Ok(Some(UsageTypeViolation::WrongKind(rule, vec![owner])));
                }
            }
        }
        let mut authored_typing = false;
        for id in self.outgoing_reference_ids(declaration).iter().copied() {
            let reference = self
                .storage
                .references
                .get(id.index())
                .ok_or(ResolutionError::InvalidStorage)?;
            if !matches!(
                reference.kind,
                ReferenceKind::FeatureTyping
                    | ReferenceKind::Subsetting
                    | ReferenceKind::Redefinition
                    | ReferenceKind::References
                    | ReferenceKind::Crosses
            ) {
                continue;
            }
            authored_typing |= reference.kind == ReferenceKind::FeatureTyping;
            match self.resolution.outcome(id) {
                Some(ResolutionStatus::Resolved(target)) => {
                    // Typed by a usage: the typing reference already reports it as an error.
                    if reference.kind == ReferenceKind::FeatureTyping
                        && self.metaclass(target)?.conforms_to(ElementKind::Feature)
                    {
                        return Ok(None);
                    }
                    // `perform comp;`, `assert other;`, `event reading;` reference a feature of
                    // the wrong kind. The reference rule of each form (`perform_target_invalid_
                    // kind`, `assert_target_invalid_kind`, ...) already reports that, and the types
                    // this usage inherits from it are wrong for the same reason.
                    if reference.kind == ReferenceKind::References
                        && !self.metaclass(target)?.conforms_to(rule.usage)
                    {
                        return Ok(None);
                    }
                }
                _ => return Ok(None),
            }
        }
        // `EnumerationUsage::enumerationDefinition` is `[1..1]` and, unlike every other `One`
        // rule, no library default supplies it: an `enum e;` that authors and inherits no type
        // has no value for it (SysML 8.3.6 `validateEnumerationUsageType_`). Only the `enum`
        // keyword form is an EnumerationUsage here; the members of an enumeration definition are
        // literals, judged above. A usage with a value (`enum color1 = ColorKind::blue;`, OMG
        // `EnumerationTest`) takes its type from that value, which this rule does not derive.
        if record.kind == DeclarationKind::EnumerationUsage
            && self.authored_types(declaration)?.is_empty()
            && !self
                .storage
                .feature_values
                .iter()
                .any(|value| value.declaration == declaration)
        {
            return Ok(Some(UsageTypeViolation::Untyped(rule)));
        }
        // The parser represents `attribute :>> mass = 2;` and the keyword-less `:>> mass = 2;` --
        // and every member of a metadata body -- as the same attribute usage, but the keyword-less
        // forms are ReferenceUsages, whose rule only asks for classifiers. Until that distinction
        // is published, an attribute usage is judged only when it authors a typing of its own.
        if kind.conforms_to(ElementKind::AttributeUsage) && !authored_typing {
            return Ok(None);
        }
        let authored = self.authored_types(declaration)?;
        let types = self
            .types
            .feature_types(declaration)
            .into_iter()
            .filter(|target| authored.contains(target))
            .collect::<Vec<_>>();
        let mut wrong = Vec::new();
        for target in types.iter().copied() {
            if !self.metaclass(target)?.conforms_to(rule.required) {
                wrong.push(target);
            }
        }
        if !wrong.is_empty() {
            return Ok(Some(UsageTypeViolation::WrongKind(rule, wrong)));
        }
        if rule.count == TypeCount::One && types.len() > 1 {
            return Ok(Some(UsageTypeViolation::TooMany(rule, types)));
        }

        // SysML 8.3.6: an attribute usage with an enumeration definition among its types is an
        // enumeration of that definition, which `EnumerationUsage::enumerationDefinition [1..1]`
        // limits to that one type. The Pilot reports it as
        // `validateAttributeUsageEnumerationType_`.
        if kind == ElementKind::AttributeUsage && types.len() > 1 {
            let mut enumeration = false;
            for target in types.iter().copied() {
                enumeration |= self
                    .metaclass(target)?
                    .conforms_to(ElementKind::EnumerationDefinition);
            }
            if enumeration {
                return Ok(Some(UsageTypeViolation::EnumerationAmongSeveral(types)));
            }
        }
        Ok(None)
    }

    /// KerML 7.4.4: "If any of the types of a feature are structures, then all of them must
    /// be." The structures and the other types the feature authors, when it authors both. Only
    /// authored types are judged, as in [`Self::usage_type_violation`]; a feature typed by
    /// another feature is the typing reference's error.
    fn mixed_structure_types(
        &self,
        declaration: DeclarationId,
    ) -> Result<Option<MixedStructureTypes>, ResolutionError> {
        if !self
            .metaclass(declaration)?
            .conforms_to(ElementKind::Feature)
        {
            return Ok(None);
        }
        // `Feature::type` drops a type another of its types specializes: a part that subsets a
        // library `Occurrence` feature is typed by `Part`, not by `Part` and `Occurrence`.
        let authored = self.authored_types(declaration)?;
        let types = self
            .types
            .feature_types(declaration)
            .into_iter()
            .filter(|target| authored.contains(target))
            .collect::<Vec<_>>();
        if types.len() < 2 {
            return Ok(None);
        }
        let mut structures = Vec::new();
        let mut others = Vec::new();
        for target in types {
            let kind = self.metaclass(target)?;
            if !kind.conforms_to(ElementKind::Classifier) {
                return Ok(None);
            }
            let bucket = if kind.conforms_to(ElementKind::Structure) {
                &mut structures
            } else {
                &mut others
            };
            if !bucket.contains(&target) {
                bucket.push(target);
            }
        }
        if structures.is_empty() || others.is_empty() {
            return Ok(None);
        }
        Ok(Some((structures, others)))
    }

    /// SysML 7.26.3: "The subject of a viewpoint definition or usage must be a view." The subject
    /// redefines `ViewpointCheck::subj : View`, so it is a view by construction; a type of its own
    /// that is not a view definition makes it a view of that type as well, which is valid but
    /// almost always a modeling mistake. Reported as a warning on the subject.
    fn collect_viewpoint_subject_types(
        &self,
        declaration: DeclarationId,
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), ResolutionError> {
        let kind = self.metaclass(declaration)?;
        if !(kind.conforms_to(ElementKind::ViewpointDefinition)
            || kind.conforms_to(ElementKind::ViewpointUsage))
        {
            return Ok(());
        }
        let Some(subject) = self
            .child_declarations(declaration)
            .iter()
            .copied()
            .find(|member| {
                self.effective_membership_role(*member) == Some(crate::MembershipRole::Subject)
            })
        else {
            return Ok(());
        };
        // Only the subject's own typings: a type reached through the redefined
        // `RequirementCheck::subj` (`Anything`) is the library's, not the modeler's choice.
        let mut own_types = Vec::new();
        for id in self.outgoing_reference_ids(subject).iter().copied() {
            let reference = self
                .storage
                .references
                .get(id.index())
                .ok_or(ResolutionError::InvalidStorage)?;
            if reference.flags.implied || reference.kind != ReferenceKind::FeatureTyping {
                continue;
            }
            if let Some(ResolutionStatus::Resolved(target)) = self.resolution.outcome(id) {
                own_types.push(target);
            }
        }
        let mut wrong = Vec::new();
        for target in own_types {
            let target_kind = self.metaclass(target)?;
            if target_kind.conforms_to(ElementKind::Classifier)
                && !target_kind.conforms_to(ElementKind::ViewDefinition)
                && !wrong.contains(&target)
            {
                wrong.push(target);
            }
        }
        if wrong.is_empty() {
            return Ok(());
        }
        let mut diagnostic = self.declaration_message_diagnostic(
            subject,
            DiagnosticCode::ViewpointSubjectNotView,
            DiagnosticSeverity::Warning,
            Some(format!(
                "The subject of a viewpoint must be a view, but {} {} not a view definition; the \
                 subject is still a view through the viewpoint's base `ViewpointCheck`.",
                self.quoted_names(&wrong),
                if wrong.len() == 1 { "is" } else { "are" },
            )),
        )?;
        diagnostic.related = wrong
            .iter()
            .map(|target| self.related_declaration(*target, RELATED_DECLARED))
            .collect::<Result<Vec<_>, _>>()?
            .into_boxed_slice();
        diagnostics.push(diagnostic);
        Ok(())
    }

    /// Reports every usage in `declared` whose types break its metaclass rule.
    pub(crate) fn collect_usage_types(
        &self,
        declared: &[DeclarationId],
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), ResolutionError> {
        for declaration in declared.iter().copied() {
            self.collect_viewpoint_subject_types(declaration, diagnostics)?;
            let Some(violation) = self.usage_type_violation(declaration)? else {
                if let Some((structures, others)) = self.mixed_structure_types(declaration)? {
                    let mut diagnostic =
                        self.declaration_message_diagnostic(
                            declaration,
                            DiagnosticCode::FeatureTypesMixStructure,
                            DiagnosticSeverity::Error,
                            Some(format!(
                            "If any type of a feature is a structure, all must be: {} {} but {} \
                             {} not.",
                            self.quoted_names(&structures),
                            if structures.len() == 1 { "is a structure" } else { "are structures" },
                            self.quoted_names(&others),
                            if others.len() == 1 { "is" } else { "are" },
                        )),
                        )?;
                    diagnostic.related = structures
                        .iter()
                        .chain(others.iter())
                        .map(|target| self.related_declaration(*target, RELATED_DECLARED))
                        .collect::<Result<Vec<_>, _>>()?
                        .into_boxed_slice();
                    diagnostics.push(diagnostic);
                }
                continue;
            };
            let (message, related) = match violation {
                UsageTypeViolation::WrongKind(rule, wrong) => (
                    format!(
                        "{} must be typed by {}, but {} {}.",
                        rule.subject,
                        rule.definitions,
                        self.quoted_names(&wrong),
                        if wrong.len() == 1 {
                            "is not one"
                        } else {
                            "are not"
                        },
                    ),
                    wrong,
                ),
                UsageTypeViolation::TooMany(rule, types) => (
                    format!(
                        "{} must be typed by {}, but it has {} types: {}.",
                        rule.subject,
                        rule.definitions,
                        types.len(),
                        self.quoted_names(&types),
                    ),
                    types,
                ),
                UsageTypeViolation::Untyped(rule) => (
                    format!(
                        "{} must be typed by {}, but it has no type.",
                        rule.subject, rule.definitions,
                    ),
                    Vec::new(),
                ),
                UsageTypeViolation::EnumerationAmongSeveral(types) => (
                    format!(
                        "An enumeration attribute cannot have more than one type, but it has {}: \
                         {}.",
                        types.len(),
                        self.quoted_names(&types),
                    ),
                    types,
                ),
            };
            let mut diagnostic = self.declaration_message_diagnostic(
                declaration,
                DiagnosticCode::InvalidUsageType,
                DiagnosticSeverity::Error,
                Some(message),
            )?;
            diagnostic.related = related
                .iter()
                .map(|target| self.related_declaration(*target, RELATED_DECLARED))
                .collect::<Result<Vec<_>, _>>()?
                .into_boxed_slice();
            diagnostics.push(diagnostic);
        }
        Ok(())
    }

    /// SysML 8.3.25.4 `validateUseCaseUsageType_` for the keyword-less `include b.uc1;`. That
    /// form is an `IncludeUseCaseUsage` whose `ReferenceSubsetting` names the included use case
    /// (8.3.25.2), so its `useCaseDefinition` is the included use case's: when the included use
    /// case breaks its own type rule, the include usage breaks the same rule. The publication
    /// lowers the form as an `includeUseCase` reference of the enclosing use case, not as a
    /// declaration of its own, so the rule is reported here, at the reference. A target of the
    /// wrong kind is `use_case_include_invalid_target`'s cause, and an unsettled one is reported
    /// by its own outcome.
    pub(crate) fn collect_include_use_case_types(
        &self,
        id: DeclarationId,
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), ResolutionError> {
        for (reference_id, reference) in
            self.authored_references(id, &[ReferenceKind::IncludeUseCase])
        {
            let Some(target) = self.settled_target(reference_id) else {
                continue;
            };
            if !self
                .metaclass(target)?
                .conforms_to(ElementKind::UseCaseUsage)
            {
                continue;
            }
            let wrong = match self.usage_type_violation(target)? {
                Some(UsageTypeViolation::WrongKind(_, wrong)) => wrong,
                Some(UsageTypeViolation::TooMany(_, types)) => types,
                _ => continue,
            };
            diagnostics.push(self.reference_message_diagnostic(
                reference,
                DiagnosticCode::InvalidUsageType,
                DiagnosticSeverity::Error,
                format!(
                    "A use case must be typed by one use case definition, but the included use \
                     case '{}' is typed by {}.",
                    self.display_name(target),
                    self.quoted_names(&wrong),
                ),
                Some((target, RELATED_TARGET)),
            )?);
        }
        Ok(())
    }

    /// The types `declaration` authors or inherits along the subsetting, redefinition, reference
    /// and cross-subsetting chain it authors, leaving out every implied relationship (an implied
    /// anchor can resolve to a workspace element of the same qualified name, and a library end is
    /// lowered with a placeholder kind).
    fn authored_types(
        &self,
        declaration: DeclarationId,
    ) -> Result<Vec<DeclarationId>, ResolutionError> {
        let mut types = Vec::new();
        let mut visited = std::collections::BTreeSet::from([declaration]);
        let mut pending = vec![declaration];
        while let Some(feature) = pending.pop() {
            for id in self.outgoing_reference_ids(feature).iter().copied() {
                let reference = self
                    .storage
                    .references
                    .get(id.index())
                    .ok_or(ResolutionError::InvalidStorage)?;
                if reference.flags.implied {
                    continue;
                }
                let Some(ResolutionStatus::Resolved(target)) = self.resolution.outcome(id) else {
                    continue;
                };
                match reference.kind {
                    ReferenceKind::FeatureTyping => types.push(target),
                    ReferenceKind::Subsetting
                    | ReferenceKind::Redefinition
                    | ReferenceKind::References
                    | ReferenceKind::Crosses
                        if visited.insert(target) =>
                    {
                        pending.push(target);
                    }
                    _ => {}
                }
            }
        }
        Ok(types)
    }

    pub(crate) fn metaclass(
        &self,
        declaration: DeclarationId,
    ) -> Result<ElementKind, ResolutionError> {
        self.storage
            .declaration(declaration)
            .map(|record| element_kind(record.kind))
            .ok_or(ResolutionError::InvalidStorage)
    }

    pub(crate) fn quoted_names(&self, declarations: &[DeclarationId]) -> String {
        declarations
            .iter()
            .map(|declaration| format!("'{}'", self.display_name(*declaration)))
            .collect::<Vec<_>>()
            .join(", ")
    }
}

/// The structures and the other types of a feature that authors both (KerML 7.4.4).
type MixedStructureTypes = (Vec<DeclarationId>, Vec<DeclarationId>);
