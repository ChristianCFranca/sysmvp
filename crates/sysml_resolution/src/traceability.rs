use std::sync::Arc;

use crate::{RelationshipProvenance, SourceLocation, SymbolId};
pub use spec42_constraint_manifest::BindingConnectorCheckKind;
pub use sysml_contract::{
    BindingConnectorValidationOutcome, BindingConnectorValidationPrerequisite,
    RequirementConstraintKind, SatisfyPolarity,
};

/// The settled target of one directional end of an authored satisfy relationship.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SatisfyEndpoint {
    Resolved(SymbolId),
    /// A feature chain (`satisfy R by a.b.c`), every hop resolved. In SysML v2 the chain as a
    /// whole is the satisfying feature (8.3.21.10, `satisfyingFeature`; the `by` operand is an
    /// `OwnedFeatureChain`, 8.2.2.21.2), which is not the declaration its last hop names.
    FeatureChain {
        /// The feature each authored segment resolves to, in order: `path[0]` is the root
        /// (`a`), the last entry the feature the chain ends at (`c`).
        path: Box<[SymbolId]>,
        /// The authored segments, `::`-joined like every published authored path (a connector's
        /// `ConnectorEndpoint::FeatureChain::authored` too): `a::b::c` for `a.b.c`.
        authored: Box<str>,
    },
    Ambiguous(Box<[SymbolId]>),
    Unresolved,
    Unsupported,
}

/// One authoritative `satisfy <requirement> by <element>` statement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SatisfyRelationship {
    /// Stable identity of the anonymous relationship usage, preserving duplicates.
    pub identity: SymbolId,
    /// The `satisfy` operand: the requirement being satisfied.
    pub requirement: SatisfyEndpoint,
    /// The `by` operand: the element claimed to satisfy the requirement.
    pub satisfying_element: SatisfyEndpoint,
    pub polarity: SatisfyPolarity,
    /// Whether the requirement is true for the satisfying element, from the model's own values.
    pub satisfaction: RequirementSatisfaction,
    pub provenance: RelationshipProvenance,
    pub location: SourceLocation,
}

/// Whether a requirement is true when its subject is the element a `satisfy` names.
///
/// The answer is about the requirement. Whether the claim holds also depends on its polarity:
/// see [`RequirementSatisfaction::claim_holds`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SatisfactionVerdict {
    /// Every required constraint is true.
    Met,
    /// An assumed constraint is false, so the requirement asks nothing of this element and is
    /// true whatever its required constraints evaluate to (`assumptions implies constraints`).
    AssumptionNotMet,
    /// The assumptions are true and a required constraint is false.
    NotMet,
    /// The model does not say enough to decide. The obstacles name what is missing.
    Undetermined,
    /// The requirement has no required constraint with an expression, only text. Nothing to
    /// evaluate is not the same as passing.
    NoConstraint,
    /// Expression evaluation did not run for this publication.
    NotRun,
}

impl SatisfactionVerdict {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Met => "met",
            Self::AssumptionNotMet => "assumption-not-met",
            Self::NotMet => "not-met",
            Self::Undetermined => "undetermined",
            Self::NoConstraint => "no-constraint",
            Self::NotRun => "not-run",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequirementSatisfaction {
    pub verdict: SatisfactionVerdict,
    /// Every constraint of the requirement and of its nested requirements.
    pub constraints: Box<[ConstraintCheck]>,
    /// What keeps an [`SatisfactionVerdict::Undetermined`] verdict open; empty otherwise.
    pub obstacles: Box<[SatisfactionObstacle]>,
}

impl RequirementSatisfaction {
    pub(crate) fn without(verdict: SatisfactionVerdict) -> Self {
        Self {
            verdict,
            constraints: Box::default(),
            obstacles: Box::default(),
        }
    }
}

impl RequirementSatisfaction {
    /// Whether the authored claim is true, or `None` when the requirement is undecided.
    /// `not satisfy` claims the requirement is false.
    pub fn claim_holds(&self, negated: bool) -> Option<bool> {
        match self.verdict {
            SatisfactionVerdict::Met | SatisfactionVerdict::AssumptionNotMet => Some(!negated),
            SatisfactionVerdict::NotMet => Some(negated),
            SatisfactionVerdict::Undetermined
            | SatisfactionVerdict::NoConstraint
            | SatisfactionVerdict::NotRun => None,
        }
    }
}

impl RequirementSatisfaction {
    /// The verdict in words, one reason per line: the failed constraints with the values they
    /// read, or what is missing. The one text every surface shows.
    pub fn reasons(&self) -> Vec<String> {
        let explained = |accepts: &dyn Fn(&ConstraintCheck) -> bool| {
            self.constraints
                .iter()
                .filter(|check| accepts(check))
                .map(ToString::to_string)
                .collect::<Vec<_>>()
        };
        match self.verdict {
            SatisfactionVerdict::Met => {
                explained(&|check| check.kind == RequirementConstraintKind::Requirement)
            }
            SatisfactionVerdict::AssumptionNotMet => explained(&|check| {
                check.kind == RequirementConstraintKind::Assumption
                    && check.outcome == ConstraintOutcome::False
            }),
            SatisfactionVerdict::NotMet => explained(&|check| check.fails_requirement),
            SatisfactionVerdict::Undetermined => {
                self.obstacles.iter().map(ToString::to_string).collect()
            }
            SatisfactionVerdict::NoConstraint => {
                vec!["the requirement has no constraint expression to evaluate".to_owned()]
            }
            SatisfactionVerdict::NotRun => Vec::new(),
        }
    }
}

impl std::fmt::Display for ConstraintCheck {
    /// `` `actual <= limit` is false (actual = 12 [kg], limit = 10 [kg]) ``.
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Some(expression) = &self.expression else {
            return write!(formatter, "a constraint has no expression");
        };
        write!(formatter, "`{expression}` is {}", self.outcome.as_str())?;
        let mut separator = " (";
        for operand in &self.operands {
            if let Some(value) = &operand.value {
                write!(formatter, "{separator}{} = {value}", operand.text)?;
                separator = ", ";
            }
        }
        if separator == ", " {
            write!(formatter, ")")?;
        }
        Ok(())
    }
}

impl SatisfyRelationship {
    /// [`RequirementSatisfaction::claim_holds`] under this statement's own polarity.
    pub fn claim_holds(&self) -> Option<bool> {
        self.satisfaction
            .claim_holds(self.polarity == SatisfyPolarity::NotSatisfied)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ConstraintOutcome {
    True,
    False,
    Undetermined,
}

impl ConstraintOutcome {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::True => "true",
            Self::False => "false",
            Self::Undetermined => "undetermined",
        }
    }
}

/// One assumed or required constraint, evaluated for the satisfying element.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConstraintCheck {
    pub constraint: Option<SymbolId>,
    pub kind: RequirementConstraintKind,
    /// The authored expression, or `None` when the constraint has none.
    pub expression: Option<Box<str>>,
    /// Each distinct feature the expression reads, with its value for this element.
    pub operands: Box<[ConstraintOperand]>,
    pub outcome: ConstraintOutcome,
    /// This constraint being false is why the verdict is [`SatisfactionVerdict::NotMet`]. A false
    /// constraint of a nested requirement whose assumptions do not hold is not a reason.
    pub fails_requirement: bool,
    pub obstacles: Box<[SatisfactionObstacle]>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConstraintOperand {
    /// The authored spelling, `drone.mass`, settled once and shared by every answer that carries it.
    pub text: Arc<str>,
    /// The value as [`crate::EvaluatedScalar::display_text`] renders it, or `None`.
    pub value: Option<Box<str>>,
}

/// Why a requirement could not be decided for an element.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SatisfactionObstacle {
    /// `satisfy R;` written directly in a package names no satisfying element.
    NoSatisfyingElement,
    Unresolved {
        name: Box<str>,
    },
    MissingValue {
        feature: Box<str>,
    },
    /// A feature on the path may have no value or several, so the path does not name one value.
    NotSingleValued {
        feature: Box<str>,
    },
    /// An enumerated value without a value of its own stands for itself. The evaluator has no such
    /// value yet, so it cannot compare one.
    EnumeratedValue {
        value: Box<str>,
    },
    /// Several inherited features or values apply and none redefines the others.
    Ambiguous {
        feature: Box<str>,
    },
    NoExpression {
        constraint: Box<str>,
    },
    Unsupported {
        expression: Box<str>,
    },
    IncompatibleUnits {
        expression: Box<str>,
    },
    DivisionByZero {
        expression: Box<str>,
    },
    TypeMismatch {
        expression: Box<str>,
    },
    Cyclic,
}

impl std::fmt::Display for SatisfactionObstacle {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoSatisfyingElement => write!(formatter, "no satisfying element is named"),
            Self::Unresolved { name } => write!(formatter, "'{name}' is not resolved"),
            Self::MissingValue { feature } => write!(formatter, "'{feature}' has no value"),
            Self::NotSingleValued { feature } => {
                write!(formatter, "'{feature}' may have no value or more than one")
            }
            Self::EnumeratedValue { value } => {
                write!(
                    formatter,
                    "comparing the enumerated value '{value}' is not supported"
                )
            }
            Self::Ambiguous { feature } => {
                write!(formatter, "'{feature}' inherits more than one value")
            }
            Self::NoExpression { constraint } => {
                write!(formatter, "'{constraint}' has no constraint expression")
            }
            Self::Unsupported { expression } => {
                write!(formatter, "`{expression}` cannot be evaluated here")
            }
            Self::IncompatibleUnits { expression } => {
                write!(formatter, "the units in `{expression}` cannot be combined")
            }
            Self::DivisionByZero { expression } => {
                write!(formatter, "`{expression}` divides by zero")
            }
            Self::TypeMismatch { expression } => {
                write!(formatter, "`{expression}` mixes values of different types")
            }
            Self::Cyclic => write!(formatter, "a value depends on itself"),
        }
    }
}

/// The settled target of one end of a requirement derivation connection.
///
/// The same outcome shape as [`SatisfyEndpoint`], kept a distinct type (as [`BindingEndpoint`]
/// is) so a derivation end cannot be mistaken for a satisfy claim.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DerivationEndpoint {
    Resolved(SymbolId),
    /// A feature chain end (`end #derive ::> spec.engineMass`), every hop resolved, in order.
    FeatureChain {
        path: Box<[SymbolId]>,
        /// The authored segments, `::`-joined like every published authored path.
        authored: Box<str>,
    },
    Ambiguous(Box<[SymbolId]>),
    Unresolved,
    Unsupported,
}

/// One requirement derivation (the `RequirementDerivation` domain library): a connection usage
/// that is a `DerivationConnections::Derivation`, whether by `#derivation` metadata or by
/// typing. Its ends are classified by what they specialize: `original` ends conform to
/// `DerivationConnections::originalRequirements`, `derived` ends to `derivedRequirements`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DerivationRelationship {
    /// The derivation connection usage. Distinct connections stay distinct.
    pub identity: SymbolId,
    /// The original requirement ends. `Derivation` requires exactly one; more or none is a
    /// modelling error the consumer can see here.
    pub original: Box<[DerivationEndpoint]>,
    /// The derived requirement ends, in authored order (`Derivation` requires at least one).
    pub derived: Box<[DerivationEndpoint]>,
    /// Ends that specialize neither, e.g. a bare positional end: reported, not dropped.
    pub unclassified: Box<[DerivationEndpoint]>,
    pub provenance: RelationshipProvenance,
    pub location: SourceLocation,
}

/// The settled target of one directional end of an authored binding connector.
///
/// This is deliberately separate from [`SatisfyEndpoint`]. A binding connector is an equality
/// relationship, not a requirement claim, and publishing a distinct endpoint type prevents a
/// consumer from accidentally treating its left/right pair as a satisfy statement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BindingEndpoint {
    Resolved(SymbolId),
    Ambiguous(Box<[SymbolId]>),
    Unresolved,
    Unsupported,
}

/// One authoritative binding connector with its two paired ends.
///
/// The semantic builder creates this fact at the resolution publication barrier. Consumers read
/// the paired fact rather than independently scanning `BindSource` and `BindTarget` references,
/// which preserves duplicates and makes a partially settled end explicit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BindingConnector {
    /// Canonical directional feature paths, including every unresolved/ambiguous hop.
    pub source_path: Box<[crate::inspection::RelationshipTarget]>,
    pub target_path: Box<[crate::inspection::RelationshipTarget]>,
    /// Stable identity of the authored binding-connector declaration or anonymous `bind`
    /// statement. Separate authored statements remain separate facts even when their endpoints
    /// are identical.
    pub identity: SymbolId,
    pub source: BindingEndpoint,
    pub target: BindingEndpoint,
    pub provenance: RelationshipProvenance,
    pub location: SourceLocation,
}
