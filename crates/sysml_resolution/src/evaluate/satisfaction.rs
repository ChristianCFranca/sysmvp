//! What an expression is worth for the element it is read on, and what follows from that: the value
//! of a feature, whether an asserted constraint holds, and whether each authored `satisfy` is true
//! for the element it names.
//!
//! A satisfy usage asserts that the requirement is true when its subject is the `by` element
//! (SysML 7.21.4). Authored and contextual evaluation answer what an expression is worth where it
//! is written; this phase answers it for that one subject. It follows feature paths through
//! *places*: a declaration seen from its owning place, so `drone.mass` read with `drone` bound to
//! `heavy` finds the redefinition of `mass` that `heavy` owns. A call is a place too: the
//! calculation, with its parameters bound to the arguments written there.
//!
//! Nothing is guessed. Anything the model leaves open (no value, several values, an expression
//! outside the evaluated slice) ends as an obstacle the reader can act on, never as a verdict.

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use sysml_contract::{MembershipRole, RequirementConstraintKind};

use super::classify::{classify_authored, ExpressionEvalShape};
use super::fold::{
    fold_eval_node_pending, CallArgument, EvalNode, EvalOperand, OperandValue, Surroundings,
};
use super::repetition::{Repetition, Repetitions};
use super::UnitBindings;
use crate::index::types::ScopeBits;
use crate::lower::facts::{ParameterDirection, PendingEvaluationFact};
use crate::lower::storage::ParsedSources;
use crate::model::resolver::SemanticModel;
use crate::model::{
    AuthoredReferenceId, DeclarationId, DeclarationKind, EvaluatedValue, QuantityUnit,
    ReferenceKind,
};
use crate::resolve::results::{ResolutionStatus, SolverStatus};
use crate::traceability::{
    ConstraintCheck, ConstraintOperand, ConstraintOutcome, RequirementSatisfaction,
    SatisfactionObstacle as Obstacle, SatisfactionVerdict as Verdict,
};
use crate::EvaluationState;
use source_identity::SourceRole;

/// The settled verdict of every workspace satisfy usage.
pub(crate) type SatisfactionIndex = BTreeMap<DeclarationId, RequirementSatisfaction>;

/// How far a chain of references (a subject bound to a part bound to a part...) or of nested
/// requirements is followed. Authored models stay far below it; a cycle always reaches it.
const MAX_DEPTH: usize = 64;

/// A constraint usage that takes its expression from the constraint definition it is typed by, and
/// that the values of `context` contradict.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ContradictedAssertion {
    pub(crate) assertion: DeclarationId,
    /// The type that owns the assertion, or the one that inherits it where its values break it.
    pub(crate) context: DeclarationId,
    pub(crate) check: ConstraintCheck,
}

/// A value an expression has where it is written, once every feature path is followed.
pub(crate) type PlacedValues = BTreeMap<DeclarationId, (EvaluationState, Option<QuantityUnit>)>;

/// The value a feature has in one of its contexts, by context and authored element.
pub(crate) type ContextualValues =
    BTreeMap<(DeclarationId, DeclarationId), (EvaluationState, Option<QuantityUnit>)>;

/// Everything this phase settles.
#[derive(Default)]
pub(crate) struct Settlement {
    pub(crate) satisfaction: SatisfactionIndex,
    pub(crate) contradicted_assertions: Vec<ContradictedAssertion>,
    pub(crate) values: PlacedValues,
    pub(crate) contextual_values: ContextualValues,
}

pub(crate) fn settle<D>(
    model: &SemanticModel<D>,
    sources: &ParsedSources,
    units: &UnitBindings,
) -> Settlement {
    let satisfies = model
        .storage
        .declarations
        .iter()
        .enumerate()
        .filter(|(_, declaration)| {
            declaration.kind == DeclarationKind::Satisfy
                && model
                    .storage
                    .document(declaration.document)
                    .is_some_and(|document| document.role == SourceRole::Workspace)
        })
        .filter_map(|(index, _)| DeclarationId::from_index(index).ok())
        .collect::<Vec<_>>();
    let ran = model.metadata.has_evaluation
        && model.resolution.solver_status == SolverStatus::Converged
        && !model
            .evaluation
            .iter()
            .any(|fact| matches!(fact.state, EvaluationState::NotRun));
    if !ran {
        return Settlement {
            satisfaction: satisfies
                .into_iter()
                .map(|satisfy| (satisfy, RequirementSatisfaction::without(Verdict::NotRun)))
                .collect(),
            ..Settlement::default()
        };
    }
    let mut evaluator = Evaluator {
        model,
        sources,
        units,
        pending: model
            .storage
            .evaluation_facts
            .iter()
            .map(|fact| (fact.declaration, fact))
            .collect(),
        callees: super::numerical_callees(&model.storage, &model.resolution),
        repetitions: Repetitions::new(&model.storage, &model.resolution),
        places: Vec::new(),
        interned: BTreeMap::new(),
        effective: BTreeMap::new(),
        programs: BTreeMap::new(),
        settled: BTreeMap::new(),
        calls: Vec::new(),
        interned_calls: BTreeMap::new(),
        depth: 0,
    };
    Settlement {
        satisfaction: satisfies
            .into_iter()
            .map(|satisfy| (satisfy, evaluator.satisfaction(satisfy)))
            .collect(),
        contradicted_assertions: evaluator.contradicted_assertions(),
        values: evaluator.placed_values(),
        contextual_values: evaluator.contextual_values(),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct PlaceId(u32);

/// One declaration as reached from its owning place.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Place {
    declaration: DeclarationId,
    owner: Option<PlaceId>,
    /// Where the element this place references was declared: `satisfy spec.maxMass` still reads
    /// the siblings of `maxMass`, although the satisfy usage is owned elsewhere.
    context: Option<PlaceId>,
    /// The element bound to the subject of this requirement by a satisfy usage.
    subject: Option<PlaceId>,
    /// The call that binds the parameters of this calculation.
    call: Option<CallId>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct CallId(u32);

/// One authored call, seen from the place it is evaluated at.
struct Call {
    calculation: DeclarationId,
    /// The call whose calculation this one is written in.
    within: Option<CallId>,
    arguments: BTreeMap<DeclarationId, Argument>,
}

/// What a parameter is bound to by a call.
enum Argument {
    /// A feature named by the argument, so that the calculation can read its features too.
    Feature(PlaceId),
    /// The value of any other argument, settled under the parameter itself.
    Value,
}

/// The one member a feature stands for within a type, once redefinitions are applied.
#[derive(Debug, Clone, Copy)]
enum EffectiveMember {
    Absent,
    One(DeclarationId),
    Ambiguous,
}

/// What an authored path is read for, which decides how many values its features may have.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Naming {
    /// A requirement or a constraint: the declaration is meant, not a value of it.
    Element,
    /// The `by` element. It is bound to the one value of the subject, so it stands for one thing
    /// unless its own multiplicity says otherwise.
    Subject,
    /// The value an expression or a binding reads: every feature on the way has exactly one.
    Value,
    /// The values an expression reads: a feature on the way may have several, if how many is known.
    Values,
}

/// An expression and the place its names are read from. An enumerated value and an argument have a
/// value without an expression of their own, and stand here for themselves.
type Site = (DeclarationId, PlaceId);

/// Where an authored path leads.
struct Walked {
    place: PlaceId,
    /// How many values the path has there, which is more than one only for [`Naming::Values`].
    repetition: Repetition,
    /// The first feature on the path with several values.
    repeated: Option<Box<str>>,
}

/// The expression that gives an operand its value.
struct OperandSite {
    site: Site,
    repetition: Repetition,
    repeated: Option<Box<str>>,
}

struct Program {
    shape: ExpressionEvalShape,
    /// Operands in reading order, each with its authored spelling.
    operands: Vec<(EvalOperand, Option<AuthoredReferenceId>)>,
}

#[derive(Clone)]
struct Settled {
    value: EvaluatedValue,
    obstacles: BTreeSet<Obstacle>,
}

struct Evaluator<'a, D> {
    model: &'a SemanticModel<D>,
    sources: &'a ParsedSources,
    units: &'a UnitBindings,
    pending: BTreeMap<DeclarationId, &'a PendingEvaluationFact>,
    callees: super::CalleeTargets,
    repetitions: Repetitions,
    places: Vec<Place>,
    interned: BTreeMap<Place, PlaceId>,
    effective: BTreeMap<(DeclarationId, DeclarationId), EffectiveMember>,
    programs: BTreeMap<DeclarationId, Rc<Program>>,
    settled: BTreeMap<Site, Settled>,
    calls: Vec<Call>,
    /// Each call by the expression it is written in and where its callee ends there.
    interned_calls: BTreeMap<(Site, usize), CallId>,
    depth: usize,
}

/// A requirement's own answer, before a satisfy usage's polarity applies.
struct RequirementAnswer {
    verdict: Verdict,
    checks: Vec<ConstraintCheck>,
    obstacles: BTreeSet<Obstacle>,
}

fn is_requirement_kind(kind: DeclarationKind) -> bool {
    matches!(
        kind,
        DeclarationKind::RequirementDefinition
            | DeclarationKind::RequirementUsage
            | DeclarationKind::ConcernDefinition
            | DeclarationKind::ConcernUsage
            | DeclarationKind::Satisfy
    )
}

/// One expression while it is folded at its place: what it reads, and what kept it from settling.
struct Reading<'e, 'a, D> {
    evaluator: &'e mut Evaluator<'a, D>,
    program: &'e Program,
    site: Site,
    /// The expressions waiting for this one.
    stack: &'e [Site],
    /// The expression that has to settle before this one can.
    needed: Option<Site>,
    obstacles: BTreeSet<Obstacle>,
}

impl<D> Reading<'_, '_, D> {
    fn blocked(&mut self, obstacle: Obstacle) -> EvaluatedValue {
        let value = match obstacle {
            Obstacle::Unresolved { .. } => EvaluatedValue::UnresolvedOperand,
            Obstacle::Cyclic => EvaluatedValue::NonConverged,
            _ => EvaluatedValue::NonConstant,
        };
        self.obstacles.insert(obstacle);
        value
    }

    fn unsupported(&mut self) -> EvaluatedValue {
        let expression = self.evaluator.text(self.site.0);
        self.blocked(Obstacle::Unsupported { expression })
    }

    fn read(&mut self, site: Site) -> Option<EvaluatedValue> {
        if let Some(settled) = self.evaluator.settled.get(&site) {
            self.obstacles.extend(settled.obstacles.iter().cloned());
            return Some(settled.value.clone());
        }
        if self.stack.contains(&site) {
            return Some(self.blocked(Obstacle::Cyclic));
        }
        self.needed = Some(site);
        None
    }

    fn reference(&self, operand: EvalOperand) -> Result<AuthoredReferenceId, Obstacle> {
        self.program
            .operands
            .iter()
            .find(|(own, _)| *own == operand)
            .and_then(|(_, reference)| *reference)
            .ok_or_else(|| Obstacle::Unresolved {
                name: self.evaluator.text(self.site.0),
            })
    }

    /// Binds the arguments of one call to the parameters of its calculation. `Err` carries the
    /// outcome of a call that cannot be applied, which is `None` while an argument is pending.
    fn bind(
        &mut self,
        calculation: DeclarationId,
        end: usize,
        arguments: &[CallArgument],
    ) -> Result<CallId, Option<EvaluatedValue>> {
        let key = (self.site, end);
        if let Some(call) = self.evaluator.interned_calls.get(&key) {
            return Ok(*call);
        }
        let within = self.evaluator.enclosing_call(self.site.1);
        if self.evaluator.is_applied_in(within, calculation) {
            return Err(Some(self.blocked(Obstacle::Cyclic)));
        }
        let parameters = self.evaluator.input_parameters(calculation);
        let mut bound = BTreeMap::new();
        let mut values = Vec::new();
        for (position, argument) in arguments.iter().enumerate() {
            let parameter = match &argument.parameter {
                None => parameters.get(position).copied(),
                Some(name) => {
                    let name = name.rsplit("::").next().unwrap_or_default();
                    parameters
                        .iter()
                        .copied()
                        .find(|parameter| *self.evaluator.label(*parameter) == *name)
                }
            };
            let Some(parameter) = parameter.filter(|parameter| !bound.contains_key(parameter))
            else {
                return Err(Some(self.unsupported()));
            };
            if let EvalNode::Operand(operand) = &argument.value {
                let feature = self
                    .reference(*operand)
                    .and_then(|reference| self.evaluator.follow_path(self.site.1, reference));
                match feature {
                    Ok(feature) => bound.insert(parameter, Argument::Feature(feature)),
                    Err(obstacle) => return Err(Some(self.blocked(obstacle))),
                };
                continue;
            }
            let value = fold_eval_node_pending(&argument.value, self).ok_or(None)?;
            if !value.is_constant() {
                return Err(Some(value));
            }
            bound.insert(parameter, Argument::Value);
            values.push((parameter, value));
        }
        let evaluator = &mut *self.evaluator;
        let call = CallId(evaluator.calls.len() as u32);
        evaluator.calls.push(Call {
            calculation,
            within,
            arguments: bound,
        });
        evaluator.interned_calls.insert(key, call);
        let place = match evaluator.call_place(self.site.1, calculation, call) {
            Ok(place) => place,
            Err(obstacle) => return Err(Some(self.blocked(obstacle))),
        };
        for (parameter, value) in values {
            self.evaluator.settled.insert(
                (parameter, place),
                Settled {
                    value,
                    obstacles: BTreeSet::new(),
                },
            );
        }
        Ok(call)
    }
}

impl<D> Surroundings for Reading<'_, '_, D> {
    fn operand(&mut self, operand: EvalOperand) -> Option<OperandValue> {
        let target = self
            .reference(operand)
            .and_then(|reference| self.evaluator.operand_site(self.site.1, reference));
        let target = match target {
            Ok(target) => target,
            Err(obstacle) => return Some(self.blocked(obstacle).into()),
        };
        let value = self.read(target.site)?;
        // Only the reason when the expression needs one value: a `sum` that takes them all
        // settles, which clears the obstacles.
        self.obstacles.extend(
            target
                .repeated
                .map(|feature| Obstacle::NotSingleValued { feature }),
        );
        Some(OperandValue {
            value,
            repetition: target.repetition,
        })
    }

    /// KerML 8.3.4.8.8 `InvocationExpression`: the result of the function, with each argument the
    /// value of the parameter it redefines.
    fn call(
        &mut self,
        calculation: DeclarationId,
        end: usize,
        arguments: &[CallArgument],
    ) -> Option<EvaluatedValue> {
        let call = match self.bind(calculation, end, arguments) {
            Ok(call) => call,
            Err(outcome) => return outcome,
        };
        let result = self
            .evaluator
            .call_place(self.site.1, calculation, call)
            .and_then(|place| self.evaluator.site(place));
        match result {
            Ok(Some(site)) => self.read(site),
            Ok(None) => Some(self.unsupported()),
            Err(obstacle) => Some(self.blocked(obstacle)),
        }
    }
}

/// Constraints that turned out not to decide the verdict they were evaluated for.
fn excuse(checks: &mut [ConstraintCheck]) {
    for check in checks {
        check.fails_requirement = false;
    }
}

impl<'a, D> Evaluator<'a, D> {
    fn satisfaction(&mut self, satisfy: DeclarationId) -> RequirementSatisfaction {
        self.depth = 0;
        let undetermined = |obstacle| RequirementSatisfaction {
            verdict: Verdict::Undetermined,
            constraints: Box::default(),
            obstacles: Box::from([obstacle]),
        };
        let owner = self
            .model
            .storage
            .declaration(satisfy)
            .and_then(|declaration| declaration.owner);
        let owner = owner.and_then(|owner| self.static_place(owner));
        let start = owner.unwrap_or_else(|| self.intern(satisfy, None, None, None));
        let context = match self.reference_of(satisfy, ReferenceKind::SatisfySource) {
            Some(reference) => match self.walk(start, reference, Naming::Element) {
                Ok(requirement) => self.place(requirement.place).owner,
                Err(obstacle) => return undetermined(obstacle),
            },
            None => None,
        };
        // A satisfy whose `by` names its own subject binds that subject to itself, so no element is
        // there to judge; the check phase reports it.
        if self.model.satisfy_by_own_subject(satisfy).is_some() {
            return undetermined(Obstacle::NoSatisfyingElement);
        }
        let subject = match self.reference_of(satisfy, ReferenceKind::SatisfyTarget) {
            Some(reference) => match self.walk(start, reference, Naming::Subject) {
                Ok(subject) => match self.referent(subject.place) {
                    Ok(subject) => subject,
                    Err(obstacle) => return undetermined(obstacle),
                },
                Err(obstacle) => return undetermined(obstacle),
            },
            // Without `by`, the satisfying feature is the one that contains the satisfy usage
            // (SysML 7.21.4).
            None => match owner {
                Some(owner) => owner,
                None => return undetermined(Obstacle::NoSatisfyingElement),
            },
        };
        let place = self.intern(satisfy, owner, context, Some(subject));
        match self.requirement(place) {
            Ok(answer) => RequirementSatisfaction {
                verdict: answer.verdict,
                constraints: answer.checks.into_boxed_slice(),
                obstacles: answer.obstacles.into_iter().collect(),
            },
            Err(obstacle) => undetermined(obstacle),
        }
    }

    // --------------------------------------------------------------------------------------------
    // Values and assertions
    // --------------------------------------------------------------------------------------------

    fn is_workspace(&self, declaration: DeclarationId) -> bool {
        self.model
            .storage
            .declaration(declaration)
            .and_then(|declaration| self.model.storage.document(declaration.document))
            .is_some_and(|document| document.role == SourceRole::Workspace)
    }

    /// The value of every workspace expression that names other features, read where it is written.
    /// Authored evaluation takes the value `Design::total` has in `Design`; here
    /// `designA.total` is what the values of `designA` make of it.
    fn placed_values(&mut self) -> PlacedValues {
        let expressions = self.pending.keys().copied().collect::<Vec<_>>();
        let mut values = PlacedValues::new();
        for expression in expressions {
            if !self.is_workspace(expression)
                || !matches!(
                    self.program(expression).shape,
                    ExpressionEvalShape::HasOperand(_)
                )
            {
                continue;
            }
            // The declaration this is the value or the result of. Only a constraint without a
            // result expression of its own is the source of its expression itself.
            let owner = self
                .model
                .storage
                .declaration(expression)
                .and_then(|declaration| declaration.owner)
                .filter(|owner| self.model.value_expression(*owner) == Some(expression));
            self.depth = 0;
            let Some(place) = owner.and_then(|owner| self.static_place(owner)) else {
                continue;
            };
            let Ok(Some(site)) = self.site(place) else {
                continue;
            };
            if let Some(value) = self.published_value(site) {
                values.insert(expression, value);
            }
        }
        values
    }

    /// The value each workspace feature has in the elements that inherit it: `stationDesign.cost`
    /// follows the parts of `stationDesign`, through the variant chosen for each.
    fn contextual_values(&mut self) -> ContextualValues {
        let model = self.model;
        let mut values = ContextualValues::new();
        for (key, contextual) in &model.resolved_expressions.contextual {
            if !self.is_workspace(contextual.authored) {
                continue;
            }
            self.depth = 0;
            let Some(context) = self.static_place(key.0) else {
                continue;
            };
            let Ok(Some(feature)) = self.member(context, contextual.effective) else {
                continue;
            };
            let Ok(Some(site)) = self.site(feature) else {
                continue;
            };
            if let Some(value) = self.published_value(site) {
                values.insert(*key, value);
            }
        }
        values
    }

    /// The value of an expression as the publication states it, or `None` when nothing decides it.
    fn published_value(&mut self, site: Site) -> Option<(EvaluationState, Option<QuantityUnit>)> {
        let value = self.evaluate(site).value;
        let state = crate::model::evaluation::evaluation_state(&value, &self.program(site.0).shape);
        state.value()?;
        let unit = match value {
            EvaluatedValue::Quantity(_, unit) => Some(unit),
            _ => None,
        };
        Some((state, unit))
    }

    /// Every `assert constraint : AtMost { in value = v; }` its values contradict, where it is
    /// written and in each type that inherits it. Asserting a constraint claims it is true, or
    /// false with `not` (SysML 7.20.3).
    fn contradicted_assertions(&mut self) -> Vec<ContradictedAssertion> {
        let workspace = self
            .model
            .storage
            .declarations
            .iter()
            .enumerate()
            .filter_map(|(index, _)| DeclarationId::from_index(index).ok())
            .filter(|id| self.is_workspace(*id))
            .collect::<Vec<_>>();
        let assertions = workspace
            .iter()
            .copied()
            .filter(|id| self.takes_its_expression_from_a_definition(*id))
            .collect::<Vec<_>>();
        let mut contradicted = Vec::new();
        for assertion in assertions {
            let record = self.model.storage.declaration(assertion);
            let Some(owner) = record.and_then(|record| record.owner) else {
                continue;
            };
            let denied = self
                .model
                .storage
                .declaration_facts(assertion)
                .is_some_and(|facts| facts.negated == Some(true));
            let contradiction = if denied {
                ConstraintOutcome::True
            } else {
                ConstraintOutcome::False
            };
            let inheriting = workspace.iter().copied().filter(|context| {
                *context != owner
                    && self.model.types.specialization().reaches(
                        *context,
                        owner,
                        ScopeBits::AnySpecialization,
                    )
            });
            let contexts = std::iter::once(owner).chain(inheriting).collect::<Vec<_>>();
            let mut found = Vec::<ContradictedAssertion>::new();
            for context in contexts {
                if !matches!(
                    self.effective_member(context, assertion),
                    EffectiveMember::One(member) if member == assertion
                ) {
                    continue;
                }
                self.depth = 0;
                let within = self.static_place(context);
                let place = self.intern(assertion, within, None, None);
                let check = self.constraint(place, RequirementConstraintKind::Requirement);
                if check.outcome == contradiction {
                    found.push(ContradictedAssertion {
                        assertion,
                        context,
                        check,
                    });
                }
            }
            // What is already wrong in a type is reported there, not again wherever it is used.
            let contexts = found.iter().map(|found| found.context).collect::<Vec<_>>();
            found.retain(|found| {
                !contexts.iter().any(|general| {
                    *general != found.context
                        && self.model.types.specialization().reaches(
                            found.context,
                            *general,
                            ScopeBits::AnySpecialization,
                        )
                })
            });
            contradicted.extend(found);
        }
        contradicted
    }

    /// An asserted constraint with an expression of its own, or with one it redefines, is settled
    /// by authored and contextual evaluation; one that names another constraint usage is that
    /// usage's.
    fn takes_its_expression_from_a_definition(&self, id: DeclarationId) -> bool {
        let model = self.model;
        model
            .storage
            .declaration(id)
            .is_some_and(|record| record.kind == DeclarationKind::AssertConstraintUsage)
            && model.value_expression(id).is_none()
            && self.reference_of(id, ReferenceKind::References).is_none()
            && !model
                .types
                .specialization()
                .ancestors_in_scope(id, ScopeBits::Redefinition)
                .any(|general| model.value_expression(general).is_some())
    }

    // --------------------------------------------------------------------------------------------
    // Requirements
    // --------------------------------------------------------------------------------------------

    /// `RequirementCheck`: the assumed constraints imply the required ones, among which a
    /// composite requirement counts its nested requirements and framed concerns (SysML 7.21.2).
    fn requirement(&mut self, requirement: PlaceId) -> Result<RequirementAnswer, Obstacle> {
        self.descend(|this| {
            let mut checks = Vec::new();
            let mut assumed = Some(true);
            let mut required = Some(true);
            let mut formal = false;
            let mut obstacles = BTreeSet::new();
            for (member, kind) in this.requirement_members(requirement) {
                let place = this.requirement_member(requirement, member)?;
                let outcome = if this.is_requirement(member) {
                    let mut nested = this.requirement(place)?;
                    if kind == RequirementConstraintKind::Assumption {
                        excuse(&mut nested.checks);
                    }
                    checks.extend(nested.checks);
                    obstacles.extend(nested.obstacles);
                    match nested.verdict {
                        Verdict::Met | Verdict::AssumptionNotMet => Some(true),
                        Verdict::NotMet => Some(false),
                        Verdict::Undetermined | Verdict::NotRun => None,
                        Verdict::NoConstraint => {
                            obstacles.insert(Obstacle::NoExpression {
                                constraint: this.label(member),
                            });
                            None
                        }
                    }
                } else {
                    let check = this.constraint(place, kind);
                    obstacles.extend(check.obstacles.iter().cloned());
                    let outcome = match check.outcome {
                        ConstraintOutcome::True => Some(true),
                        ConstraintOutcome::False => Some(false),
                        ConstraintOutcome::Undetermined => None,
                    };
                    checks.push(check);
                    outcome
                };
                formal |= checks.iter().any(|check| {
                    check.expression.is_some()
                        && check.kind == RequirementConstraintKind::Requirement
                });
                let side = match kind {
                    RequirementConstraintKind::Assumption => &mut assumed,
                    RequirementConstraintKind::Requirement => &mut required,
                };
                *side = match (*side, outcome) {
                    (Some(false), _) | (_, Some(false)) => Some(false),
                    (Some(true), Some(true)) => Some(true),
                    _ => None,
                };
            }
            let verdict = if !formal {
                Verdict::NoConstraint
            } else {
                match (assumed, required) {
                    (Some(false), _) => Verdict::AssumptionNotMet,
                    (_, Some(true)) => Verdict::Met,
                    (Some(true), Some(false)) => Verdict::NotMet,
                    _ => Verdict::Undetermined,
                }
            };
            if verdict != Verdict::Undetermined {
                obstacles.clear();
            }
            if verdict != Verdict::NotMet {
                excuse(&mut checks);
            }
            Ok(RequirementAnswer {
                verdict,
                checks,
                obstacles,
            })
        })
    }

    /// The constraints and nested requirements a requirement is made of, its own and inherited,
    /// without those another member redefines and without the library's abstract collections.
    fn requirement_members(
        &self,
        requirement: PlaceId,
    ) -> Vec<(DeclarationId, RequirementConstraintKind)> {
        let declaration = self.place(requirement).declaration;
        let members = self
            .lineage(declaration)
            .filter(|general| !self.is_standard_library(*general))
            .flat_map(|general| self.model.child_declarations(general).iter().copied())
            .filter_map(|member| {
                let kind = match self.model.effective_membership_role(member) {
                    Some(MembershipRole::RequirementConstraint(kind)) => kind,
                    Some(MembershipRole::FramedConcern) => RequirementConstraintKind::Requirement,
                    _ => {
                        let nested = matches!(
                            self.model.storage.declaration(member)?.kind,
                            DeclarationKind::RequirementUsage | DeclarationKind::ConcernUsage
                        );
                        let reference = self
                            .model
                            .storage
                            .declaration_facts(member)?
                            .modifiers
                            .reference;
                        if !nested || reference {
                            return None;
                        }
                        RequirementConstraintKind::Requirement
                    }
                };
                Some((member, kind))
            })
            .collect::<BTreeMap<_, _>>();
        members
            .iter()
            .filter(|(member, _)| {
                !members
                    .keys()
                    .any(|other| other != *member && self.redefines(*other, **member))
            })
            .map(|(member, kind)| (*member, *kind))
            .collect()
    }

    /// `require massLimit;` names a constraint declared elsewhere, whose own siblings its
    /// expression may read.
    fn requirement_member(
        &mut self,
        requirement: PlaceId,
        member: DeclarationId,
    ) -> Result<PlaceId, Obstacle> {
        let reference = [ReferenceKind::Subsetting, ReferenceKind::References]
            .into_iter()
            .find_map(|kind| self.reference_of(member, kind));
        let context = match reference {
            Some(reference) => {
                let target = self.walk(requirement, reference, Naming::Element)?.place;
                self.place(target).owner
            }
            None => None,
        };
        Ok(self.intern(member, Some(requirement), context, None))
    }

    fn is_requirement(&self, member: DeclarationId) -> bool {
        self.lineage(member).any(|general| {
            !self.is_standard_library(general)
                && self
                    .model
                    .storage
                    .declaration(general)
                    .is_some_and(|declaration| is_requirement_kind(declaration.kind))
        })
    }

    fn constraint(
        &mut self,
        constraint: PlaceId,
        kind: RequirementConstraintKind,
    ) -> ConstraintCheck {
        let declaration = self.place(constraint).declaration;
        let undetermined = |this: &Self, obstacle| ConstraintCheck {
            constraint: this.model.symbol_id(declaration),
            kind,
            expression: None,
            operands: Box::default(),
            outcome: ConstraintOutcome::Undetermined,
            fails_requirement: false,
            obstacles: Box::from([obstacle]),
        };
        let site = match self.site(constraint) {
            Ok(Some(site)) => site,
            Ok(None) => {
                let constraint = self.label(declaration);
                return undetermined(self, Obstacle::NoExpression { constraint });
            }
            Err(obstacle) => return undetermined(self, obstacle),
        };
        let mut settled = self.evaluate(site);
        let outcome = match settled.value {
            EvaluatedValue::Boolean(true) => ConstraintOutcome::True,
            EvaluatedValue::Boolean(false) => ConstraintOutcome::False,
            _ => {
                if settled.obstacles.is_empty() {
                    settled.obstacles.insert(Obstacle::TypeMismatch {
                        expression: self.text(site.0),
                    });
                }
                ConstraintOutcome::Undetermined
            }
        };
        ConstraintCheck {
            constraint: self.model.symbol_id(declaration),
            kind,
            expression: Some(self.text(site.0)),
            operands: self.operands(site),
            outcome,
            fails_requirement: outcome == ConstraintOutcome::False
                && kind == RequirementConstraintKind::Requirement,
            obstacles: settled.obstacles.into_iter().collect(),
        }
    }

    /// The values the reader needs to follow a verdict, one row per distinct operand spelling.
    fn operands(&mut self, site: Site) -> Box<[ConstraintOperand]> {
        let program = self.program(site.0);
        let mut rows = Vec::<ConstraintOperand>::new();
        for (_, reference) in &program.operands {
            let Some(reference) = *reference else {
                continue;
            };
            let text = self.spelling(reference);
            if rows.iter().any(|row| *row.text == *text) {
                continue;
            }
            let value = self
                .operand_site(site.1, reference)
                .ok()
                .map(|operand| (operand.site, operand.repetition))
                .and_then(|(operand, repetition)| {
                    let settled = self.evaluate(operand);
                    // `p.mode` is worth reporting as `normal`; `Mode::normal` already says so.
                    if let EvaluatedValue::Enumerated(value) = settled.value {
                        return (operand.0 != value).then(|| self.label(value));
                    }
                    let state = crate::model::evaluation::evaluation_state(
                        &settled.value,
                        &ExpressionEvalShape::Literal(settled.value.clone()),
                    );
                    let value = state.value()?.display_text();
                    Some(match repetition {
                        Repetition::Times(count) if count != 1 => {
                            format!("{count} × {value}").into_boxed_str()
                        }
                        _ => value.into_boxed_str(),
                    })
                });
            rows.push(ConstraintOperand {
                text: text.into(),
                value,
            });
        }
        rows.into_boxed_slice()
    }

    // --------------------------------------------------------------------------------------------
    // Expressions
    // --------------------------------------------------------------------------------------------

    /// Settles one expression, and first every expression it reads, on an explicit stack: a chain
    /// of values is as long as the model makes it.
    fn evaluate(&mut self, root: Site) -> Settled {
        let mut stack = vec![root];
        while let Some(site) = stack.last().copied() {
            if self.settled.contains_key(&site) {
                stack.pop();
                continue;
            }
            let program = self.program(site.0);
            let mut reading = Reading {
                evaluator: self,
                program: &program,
                site,
                stack: &stack,
                needed: None,
                obstacles: BTreeSet::new(),
            };
            let value = match &program.shape {
                ExpressionEvalShape::Literal(value)
                | ExpressionEvalShape::ConstantFolded(value) => Some(value.clone()),
                ExpressionEvalShape::Unsupported => Some(EvaluatedValue::NonConstant),
                ExpressionEvalShape::HasOperand(tree) => fold_eval_node_pending(tree, &mut reading),
            };
            let Reading {
                needed,
                mut obstacles,
                ..
            } = reading;
            let Some(value) = value else {
                match needed {
                    Some(needed) => stack.push(needed),
                    None => {
                        stack.pop();
                    }
                }
                continue;
            };
            let reason = match &value {
                EvaluatedValue::Boolean(_)
                | EvaluatedValue::Integer(_)
                | EvaluatedValue::Real(_)
                | EvaluatedValue::String(_)
                | EvaluatedValue::Enumerated(_)
                | EvaluatedValue::Quantity(..) => {
                    obstacles.clear();
                    None
                }
                EvaluatedValue::UnresolvedOperand => Some(Obstacle::Unresolved {
                    name: self.text(site.0),
                }),
                EvaluatedValue::NonConverged => Some(Obstacle::Cyclic),
                EvaluatedValue::DivisionByZero => Some(Obstacle::DivisionByZero {
                    expression: self.text(site.0),
                }),
                EvaluatedValue::TypeMismatch => Some(Obstacle::TypeMismatch {
                    expression: self.text(site.0),
                }),
                EvaluatedValue::UnsupportedUnitOperation => Some(Obstacle::IncompatibleUnits {
                    expression: self.text(site.0),
                }),
                EvaluatedValue::NonConstant | EvaluatedValue::NotEvaluated => {
                    Some(Obstacle::Unsupported {
                        expression: self.text(site.0),
                    })
                }
            };
            if let (Some(reason), true) = (reason, obstacles.is_empty()) {
                obstacles.insert(reason);
            }
            self.settled.insert(site, Settled { value, obstacles });
            stack.pop();
        }
        self.settled.get(&root).cloned().unwrap_or(Settled {
            value: EvaluatedValue::NonConverged,
            obstacles: BTreeSet::from([Obstacle::Cyclic]),
        })
    }

    fn program(&mut self, expression: DeclarationId) -> Rc<Program> {
        if let Some(program) = self.programs.get(&expression) {
            return Rc::clone(program);
        }
        let shape = match self.pending.get(&expression) {
            Some(fact) => {
                let mut shape = classify_authored(self.sources, &fact.expression, self.units);
                super::bind_callees(&mut shape, fact.expression.document, &self.callees);
                shape
            }
            None => ExpressionEvalShape::Unsupported,
        };
        let mut references = BTreeMap::<EvalOperand, Option<AuthoredReferenceId>>::new();
        for id in self.model.outgoing_reference_ids(expression) {
            let Some(operand) = self
                .model
                .storage
                .references
                .get(id.index())
                .and_then(super::operand_key)
            else {
                continue;
            };
            // Two references under one key would make either a guess.
            references
                .entry(operand)
                .and_modify(|existing| *existing = None)
                .or_insert(Some(*id));
        }
        let mut order = Vec::new();
        if let ExpressionEvalShape::HasOperand(tree) = &shape {
            tree.clone().visit_mut(&mut |node| {
                if let EvalNode::Operand(operand) = node {
                    if !order.contains(operand) {
                        order.push(*operand);
                    }
                }
            });
        }
        let program = Rc::new(Program {
            shape,
            operands: order
                .into_iter()
                .map(|operand| (operand, references.get(&operand).copied().flatten()))
                .collect(),
        });
        self.programs.insert(expression, Rc::clone(&program));
        program
    }

    fn operand_site(
        &mut self,
        from: PlaceId,
        reference: AuthoredReferenceId,
    ) -> Result<OperandSite, Obstacle> {
        let walked = match self.walk(from, reference, Naming::Values) {
            // Only the default multiplicity leaves the feature open: what the reader can act on is
            // that nothing gives it a value.
            Err(Obstacle::NotSingleValued { feature })
                if feature == self.spelling(reference)
                    && self.walk(from, reference, Naming::Subject).is_ok() =>
            {
                return Err(Obstacle::MissingValue { feature });
            }
            walked => walked?,
        };
        let place = walked.place;
        match self.site(place)? {
            Some(site) => Ok(OperandSite {
                site,
                repetition: walked.repetition,
                repeated: walked.repeated,
            }),
            None if self.is_enumerated_value(place) => {
                let value = self.place(place).declaration;
                let site = (value, place);
                self.settled.entry(site).or_insert_with(|| Settled {
                    value: EvaluatedValue::Enumerated(value),
                    obstacles: BTreeSet::new(),
                });
                Ok(OperandSite {
                    site,
                    repetition: walked.repetition,
                    repeated: walked.repeated,
                })
            }
            None => Err(Obstacle::MissingValue {
                feature: self.spelling(reference),
            }),
        }
    }

    // --------------------------------------------------------------------------------------------
    // Calls
    // --------------------------------------------------------------------------------------------

    /// The input parameters of a calculation in the order an argument list binds them (KerML
    /// 8.3.4.8.8 through `Type::input`): its own, which redefine the first inherited ones, and
    /// then the inherited ones that are left.
    fn input_parameters(&self, calculation: DeclarationId) -> Vec<DeclarationId> {
        self.model
            .feature_members(calculation)
            .into_iter()
            .filter(|member| {
                matches!(
                    crate::model::element_kind::effective_direction(
                        self.model.effective_membership_role(*member),
                        self.model
                            .storage
                            .declaration_facts(*member)
                            .and_then(|facts| facts.direction),
                    ),
                    Some(ParameterDirection::In | ParameterDirection::InOut)
                )
            })
            .collect()
    }

    fn is_argument_value(&self, place: PlaceId, parameter: DeclarationId) -> bool {
        self.place(place).call.is_some_and(|call| {
            matches!(
                self.calls[call.0 as usize].arguments.get(&parameter),
                Some(Argument::Value)
            )
        })
    }

    /// The call an expression read at `place` is part of.
    fn enclosing_call(&self, place: PlaceId) -> Option<CallId> {
        std::iter::successors(Some(place), |place| self.place(*place).owner)
            .find_map(|place| self.place(place).call)
    }

    /// The calculation as this call applies it, where the calculation is found from `from`.
    fn call_place(
        &mut self,
        from: PlaceId,
        calculation: DeclarationId,
        call: CallId,
    ) -> Result<PlaceId, Obstacle> {
        let found = self.locate(from, calculation)?;
        let place = self.place(found);
        Ok(self.intern_place(Place {
            call: Some(call),
            ..place
        }))
    }

    /// Whether `calculation` is already being applied in `call`. A calculation that calls itself
    /// ends only through a conditional, and an expression with one is not evaluated.
    fn is_applied_in(&self, call: Option<CallId>, calculation: DeclarationId) -> bool {
        std::iter::successors(call, |call| self.calls[call.0 as usize].within)
            .any(|call| self.calls[call.0 as usize].calculation == calculation)
    }

    fn is_enumerated_value(&self, place: PlaceId) -> bool {
        let declaration = self.place(place).declaration;
        self.model
            .storage
            .declaration(declaration)
            .is_some_and(|record| record.kind == DeclarationKind::EnumerationLiteral)
    }

    /// The expression that gives a place its value, and where that expression's names are read.
    ///
    /// A redefinition without a value keeps the value it redefines; subsetting does not. A
    /// constraint or calculation keeps the result expression of whatever it specializes, or the
    /// value of its return parameter (`return : Real = 2 * x;`).
    fn site(&mut self, place: PlaceId) -> Result<Option<Site>, Obstacle> {
        let Place {
            declaration, owner, ..
        } = self.place(place);
        if let Some(call) = owner.filter(|call| self.is_argument_value(*call, declaration)) {
            return Ok(Some((declaration, call)));
        }
        let computes = self
            .model
            .storage
            .declaration(declaration)
            .is_some_and(|declaration| {
                matches!(
                    declaration.kind,
                    DeclarationKind::ConstraintUsage
                        | DeclarationKind::AssertConstraintUsage
                        | DeclarationKind::AssumeConstraintUsage
                        | DeclarationKind::RequireConstraintUsage
                        | DeclarationKind::CalcUsage
                        | DeclarationKind::CalcDefinition
                        | DeclarationKind::KermlFunction
                )
            });
        let valued = |general: DeclarationId| {
            self.model.value_expression(general).is_some() && !self.is_standard_library(general)
        };
        let found = if self.model.value_expression(declaration).is_some() {
            vec![declaration]
        } else {
            let scope = if computes {
                ScopeBits::AnySpecialization
            } else {
                ScopeBits::Redefinition
            };
            let candidates = self
                .model
                .types
                .specialization()
                .ancestors_in_scope(declaration, scope)
                .filter(|general| valued(*general))
                .collect::<Vec<_>>();
            candidates
                .iter()
                .copied()
                .filter(|general| {
                    !candidates.iter().any(|other| {
                        other != general
                            && self
                                .model
                                .types
                                .specialization()
                                .reaches(*other, *general, scope)
                    })
                })
                .collect()
        };
        match found.as_slice() {
            [] if computes => {
                let result = self
                    .model
                    .feature_members(declaration)
                    .into_iter()
                    .find(|member| {
                        self.model.effective_membership_role(*member)
                            == Some(MembershipRole::ReturnParameter)
                    });
                match result {
                    Some(result) if !self.is_standard_library(result) => {
                        let result = self.intern(result, Some(place), None, None);
                        self.site(result)
                    }
                    _ => Ok(None),
                }
            }
            [] => match self.related_feature(place)? {
                Some(related) => self.descend(|this| this.site(related)),
                None => Ok(None),
            },
            [valued] => {
                let expression = self.model.value_expression(*valued);
                let from = if self.model.feature_value_record(*valued).is_some() {
                    owner.unwrap_or(place)
                } else {
                    place
                };
                Ok(expression.map(|expression| (expression, from)))
            }
            _ => Err(Obstacle::Ambiguous {
                feature: self.label(declaration),
            }),
        }
    }

    // --------------------------------------------------------------------------------------------
    // Places
    // --------------------------------------------------------------------------------------------

    /// Walks an authored path (`a`, `P::a`, `a.b.c`) from a place: the first feature is looked up
    /// outwards from there, and every later one inside what the previous one stands for.
    fn follow_path(
        &mut self,
        from: PlaceId,
        reference: AuthoredReferenceId,
    ) -> Result<PlaceId, Obstacle> {
        self.walk(from, reference, Naming::Value)
            .map(|walked| walked.place)
    }

    fn walk(
        &mut self,
        from: PlaceId,
        reference: AuthoredReferenceId,
        naming: Naming,
    ) -> Result<Walked, Obstacle> {
        let unresolved = |this: &Self| Obstacle::Unresolved {
            name: this.spelling(reference),
        };
        let targets = self.targets(reference).ok_or_else(|| unresolved(self))?;
        let mut targets = targets.into_iter();
        let first = targets.next().ok_or_else(|| unresolved(self))?;
        let mut place = self.locate(from, first)?;
        let mut walked = self.label(first).into_string();
        let mut named = first;
        let mut repetition = Repetition::ONCE;
        let mut repeated = None;
        for target in targets {
            if !self.names_one(named, place, naming) {
                let count = self.known_count(place).filter(|_| naming == Naming::Values);
                let Some(count) = count else {
                    return Err(Obstacle::NotSingleValued {
                        feature: walked.into_boxed_str(),
                    });
                };
                repetition = repetition.times(count);
                repeated.get_or_insert_with(|| walked.as_str().into());
            }
            let within = self.holder(place, target)?;
            place = self
                .member(within, target)?
                .ok_or_else(|| unresolved(self))?;
            walked.push('.');
            walked.push_str(&self.label(target));
            named = target;
        }
        if !self.names_one(named, place, naming) {
            return Err(Obstacle::NotSingleValued {
                feature: walked.into_boxed_str(),
            });
        }
        Ok(Walked {
            place,
            repetition,
            repeated,
        })
    }

    /// How many values a feature has where its multiplicity fixes a number other than one.
    fn known_count(&self, place: PlaceId) -> Option<Repetition> {
        let scope =
            std::iter::successors(self.place(place).owner, |owner| self.place(*owner).owner)
                .map(|owner| self.place(owner).declaration)
                .collect::<Vec<_>>();
        let repetition =
            self.repetitions
                .of_feature(&self.model.storage, &scope, self.place(place).declaration);
        matches!(repetition, Repetition::Times(count) if count != 1).then_some(repetition)
    }

    /// The declaration each chained feature of a reference resolves to, or `None` when any hop
    /// did not settle or is read through a cast or a call result.
    fn targets(&self, reference: AuthoredReferenceId) -> Option<Vec<DeclarationId>> {
        let authored = self.model.storage.references.get(reference.index())?;
        if !authored.member_access_narrowings.is_empty() {
            return None;
        }
        let resolved = |status: &ResolutionStatus| match status {
            ResolutionStatus::Resolved(target) => Some(*target),
            _ => None,
        };
        let Some(path) = self.model.resolution.member_access_paths.get(&reference) else {
            return Some(vec![resolved(&self.model.resolution.outcome(reference)?)?]);
        };
        let ends = &authored.chaining_feature_ends;
        if ends.is_empty() || ends.len() == path.len() {
            return path.iter().map(resolved).collect();
        }
        ends.iter()
            .map(|end| path.get(*end as usize).and_then(resolved))
            .collect()
    }

    /// The place a declaration has when named from `from`: a member of it or of anything that
    /// encloses it, otherwise the declaration where it was written.
    fn locate(&mut self, from: PlaceId, target: DeclarationId) -> Result<PlaceId, Obstacle> {
        let mut open = vec![from];
        while let Some(place) = open.pop() {
            if self.place(place).declaration == target {
                return Ok(place);
            }
            if let Some(member) = self.member(place, target)? {
                return Ok(member);
            }
            let Place { owner, context, .. } = self.place(place);
            open.extend(owner);
            open.extend(context);
        }
        self.static_place(target)
            .ok_or_else(|| Obstacle::Unresolved {
                name: self.label(target),
            })
    }

    /// What `target` stands for inside `place`, or `None` when it is not a member there.
    fn member(
        &mut self,
        place: PlaceId,
        target: DeclarationId,
    ) -> Result<Option<PlaceId>, Obstacle> {
        let member = match self.effective_member(self.place(place).declaration, target) {
            EffectiveMember::Absent => return Ok(None),
            EffectiveMember::Ambiguous => {
                return Err(Obstacle::Ambiguous {
                    feature: self.label(target),
                })
            }
            EffectiveMember::One(member) => member,
        };
        if let Some(call) = self.place(place).call {
            match self.calls[call.0 as usize].arguments.get(&member) {
                Some(Argument::Feature(argument)) => return Ok(Some(*argument)),
                Some(Argument::Value) | None => {}
            }
        }
        if self.model.effective_membership_role(member) == Some(MembershipRole::Subject) {
            if let Some(subject) = self.subject(place)? {
                return Ok(Some(subject));
            }
        }
        Ok(Some(self.intern(member, Some(place), None, None)))
    }

    fn effective_member(
        &mut self,
        namespace: DeclarationId,
        target: DeclarationId,
    ) -> EffectiveMember {
        if let Some(member) = self.effective.get(&(namespace, target)) {
            return *member;
        }
        let candidates = self
            .lineage(namespace)
            .flat_map(|general| self.model.child_declarations(general).iter().copied())
            .filter(|member| *member == target || self.redefines(*member, target))
            .collect::<BTreeSet<_>>();
        let mut effective = candidates.iter().copied().filter(|member| {
            !candidates
                .iter()
                .any(|other| other != member && self.redefines(*other, *member))
        });
        let member = match (effective.next(), effective.next()) {
            (None, _) => EffectiveMember::Absent,
            (Some(member), None) => EffectiveMember::One(member),
            (Some(_), Some(_)) => EffectiveMember::Ambiguous,
        };
        self.effective.insert((namespace, target), member);
        member
    }

    /// The element bound to a requirement's subject: by the satisfy usage, by the subject's own
    /// value, or by the requirement it is nested in (SysML 7.21.2).
    fn subject(&mut self, requirement: PlaceId) -> Result<Option<PlaceId>, Obstacle> {
        self.descend(|this| {
            let Place {
                declaration,
                owner,
                subject,
                ..
            } = this.place(requirement);
            if subject.is_some() {
                return Ok(subject);
            }
            let declared = this
                .lineage(declaration)
                .filter(|general| !this.is_standard_library(*general))
                .flat_map(|general| this.model.child_declarations(general).iter().copied())
                .find(|member| {
                    this.model.effective_membership_role(*member) == Some(MembershipRole::Subject)
                });
            if let Some(declared) = declared {
                if let EffectiveMember::One(member) = this.effective_member(declaration, declared) {
                    let place = this.intern(member, Some(requirement), None, None);
                    if this.site(place)?.is_some() {
                        return this.referent(place).map(Some);
                    }
                }
            }
            match owner {
                Some(owner) if this.is_requirement(this.place(owner).declaration) => {
                    this.subject(owner)
                }
                _ => Ok(None),
            }
        })
    }

    /// The place a feature is bound to: `part spare : Drone = heavy;` is `heavy`.
    fn referent(&mut self, place: PlaceId) -> Result<PlaceId, Obstacle> {
        self.descend(|this| {
            let Some((expression, from)) = this.site(place)? else {
                return Ok(place);
            };
            let reference =
                this.sole_reference(expression)
                    .ok_or_else(|| Obstacle::Unsupported {
                        expression: this.text(expression),
                    })?;
            // A binding gives both sides the same values (KerML 7.4.6.1), so what a feature with one
            // value is bound to has one too, unless its own multiplicity says otherwise.
            let naming = if this.declares_one(place) {
                Naming::Subject
            } else {
                Naming::Value
            };
            let bound = this.walk(from, reference, naming)?.place;
            this.referent(bound)
        })
    }

    /// Where the feature `target` of what a path reached is read: in the element `place` is bound
    /// to and, when that is the end of a connector, in the feature the end connects, unless the end
    /// declares `target` itself.
    fn holder(&mut self, place: PlaceId, target: DeclarationId) -> Result<PlaceId, Obstacle> {
        self.descend(|this| {
            let place = this.referent(place)?;
            let end = this.place(place).declaration;
            let declares = |general: DeclarationId| {
                this.model
                    .child_declarations(general)
                    .iter()
                    .any(|member| *member == target || this.redefines(*member, target))
            };
            if declares(end)
                || this
                    .model
                    .types
                    .specialization()
                    .ancestors_in_scope(end, ScopeBits::Redefinition)
                    .any(declares)
            {
                return Ok(place);
            }
            match this.related_feature(place)? {
                Some(related) => this.holder(related, target),
                None => Ok(place),
            }
        })
    }

    /// The feature connected at the end of a connector, seen from where the connector is: the
    /// participant of a connection at that end is a value of it (KerML 8.4.4.6.1). `None` for
    /// anything but an end, and for an end that connects nothing, as in a definition.
    fn related_feature(&mut self, end: PlaceId) -> Result<Option<PlaceId>, Obstacle> {
        let Place {
            declaration, owner, ..
        } = self.place(end);
        let Some(connector) = owner else {
            return Ok(None);
        };
        let Some(reference) = self
            .model
            .connected_feature_reference(self.place(connector).declaration, declaration)
        else {
            return Ok(None);
        };
        // An end has exactly one participant (SysML 7.13.2), as a subject has one value.
        let from = self.place(connector).owner.unwrap_or(connector);
        self.descend(|this| this.walk(from, reference, Naming::Subject))
            .map(|walked| Some(walked.place))
    }

    /// The reference an expression consists of, when it is nothing but one (`heavy`, `d.engine`).
    fn sole_reference(&self, expression: DeclarationId) -> Option<AuthoredReferenceId> {
        let whole = self.model.storage.declaration(expression)?.span;
        self.model
            .outgoing_reference_ids(expression)
            .iter()
            .copied()
            .find(|id| {
                self.model
                    .storage
                    .references
                    .get(id.index())
                    .is_some_and(|reference| {
                        super::operand_key(reference).is_some()
                            && reference.span.offset == whole.offset
                            && reference.span.len == whole.len
                    })
            })
    }

    /// Whether a feature leads to one thing when it is named as `named` and found at `place`. The
    /// two differ for a subject, whose place is the element bound to it.
    fn names_one(&mut self, named: DeclarationId, place: PlaceId, naming: Naming) -> bool {
        let one = |this: &Self, id| !this.declares_another_multiplicity(id);
        match naming {
            Naming::Element => true,
            Naming::Subject => one(self, self.place(place).declaration),
            Naming::Value | Naming::Values => {
                let role = self.model.effective_membership_role(named);
                (role == Some(MembershipRole::Subject) && one(self, named))
                    || self.single_valued(place)
            }
        }
    }

    /// Whether a multiplicity written for a feature, or for a workspace feature it specializes when
    /// it has none, is anything but exactly one.
    fn declares_another_multiplicity(&self, declaration: DeclarationId) -> bool {
        let another = |id: DeclarationId| {
            self.model
                .storage
                .declaration_facts(id)
                .is_some_and(|facts| facts.multiplicity.is_some())
                .then(|| self.model.literal_multiplicity(id) != Some((1, Some(1))))
        };
        another(declaration).unwrap_or_else(|| {
            self.model
                .types
                .specialization()
                .ancestors_in_scope(declaration, ScopeBits::FeatureSpecialization)
                .any(|general| !self.is_standard_library(general) && another(general) == Some(true))
        })
    }

    /// Whether a feature has exactly one value per value of its owner, so that a path through it
    /// names one thing (KerML 7.3.4.2; the SysML default multiplicity is 7.6.3).
    fn single_valued(&mut self, place: PlaceId) -> bool {
        matches!(self.site(place), Ok(Some(_))) || self.declares_one(place)
    }

    /// Whether the multiplicity of a feature, written or by default, is exactly one.
    fn declares_one(&self, place: PlaceId) -> bool {
        let declaration = self.place(place).declaration;
        let Some(record) = self.model.storage.declaration(declaration) else {
            return false;
        };
        // An element written directly in a package, and a definition, stand for themselves.
        // So does an enumerated value (7.8).
        let root = record.owner.is_none_or(|owner| self.is_namespace(owner))
            || record.kind == DeclarationKind::EnumerationLiteral;
        let authored = |id: DeclarationId| {
            self.model
                .storage
                .declaration_facts(id)
                .is_some_and(|facts| facts.multiplicity.is_some())
        };
        let exactly_one = |id: DeclarationId| {
            if authored(id) {
                return self.model.literal_multiplicity(id) == Some((1, Some(1)));
            }
            self.defaults_to_one(id)
        };
        if authored(declaration) {
            return exactly_one(declaration);
        }
        root || exactly_one(declaration)
            || self
                .model
                .types
                .specialization()
                .ancestors_in_scope(declaration, ScopeBits::FeatureSpecialization)
                .any(exactly_one)
    }

    /// SysML 7.6.3: an attribute, item, part or port owned by a definition or usage is `1..1`
    /// unless it declares a multiplicity, a subsetting or a redefinition.
    fn defaults_to_one(&self, id: DeclarationId) -> bool {
        let Some(declaration) = self.model.storage.declaration(id) else {
            return false;
        };
        let role = self.model.effective_membership_role(id);
        if role == Some(MembershipRole::Subject) {
            return true;
        }
        matches!(
            declaration.kind,
            DeclarationKind::AttributeUsage
                | DeclarationKind::EnumerationUsage
                | DeclarationKind::ItemUsage
                | DeclarationKind::PartUsage
                | DeclarationKind::PortUsage
        ) && declaration
            .owner
            .is_some_and(|owner| !self.is_namespace(owner))
            && !self.model.outgoing_reference_ids(id).iter().any(|id| {
                self.model
                    .storage
                    .references
                    .get(id.index())
                    .is_some_and(|reference| {
                        !reference.flags.implied
                            && matches!(
                                reference.kind,
                                ReferenceKind::Subsetting
                                    | ReferenceKind::References
                                    | ReferenceKind::Redefinition
                            )
                    })
            })
    }

    /// The place of a declaration where it was written, or `None` for a package.
    fn static_place(&mut self, declaration: DeclarationId) -> Option<PlaceId> {
        let mut chain = Vec::new();
        let mut next = Some(declaration);
        while let Some(declaration) = next.filter(|next| !self.is_namespace(*next)) {
            chain.push(declaration);
            next = self.model.storage.declaration(declaration)?.owner;
        }
        chain.into_iter().rev().fold(None, |owner, declaration| {
            Some(self.intern(declaration, owner, None, None))
        })
    }

    fn intern(
        &mut self,
        declaration: DeclarationId,
        owner: Option<PlaceId>,
        context: Option<PlaceId>,
        subject: Option<PlaceId>,
    ) -> PlaceId {
        self.intern_place(Place {
            declaration,
            owner,
            context,
            subject,
            call: None,
        })
    }

    fn intern_place(&mut self, place: Place) -> PlaceId {
        *self.interned.entry(place).or_insert_with(|| {
            self.places.push(place);
            PlaceId(self.places.len() as u32 - 1)
        })
    }

    fn place(&self, id: PlaceId) -> Place {
        self.places[id.0 as usize]
    }

    fn descend<T>(
        &mut self,
        step: impl FnOnce(&mut Self) -> Result<T, Obstacle>,
    ) -> Result<T, Obstacle> {
        if self.depth >= MAX_DEPTH {
            return Err(Obstacle::Cyclic);
        }
        self.depth += 1;
        let result = step(self);
        self.depth -= 1;
        result
    }

    // --------------------------------------------------------------------------------------------
    // Settled model facts
    // --------------------------------------------------------------------------------------------

    /// A declaration and everything it specializes, whose members it has. A satisfy usage
    /// specializes the requirement it names by reference subsetting (SysML 8.2.2.21.2).
    fn lineage(&self, declaration: DeclarationId) -> impl Iterator<Item = DeclarationId> + 'a {
        let model = self.model;
        let satisfied = self
            .reference_of(declaration, ReferenceKind::SatisfySource)
            .and_then(|reference| self.targets(reference)?.last().copied());
        std::iter::once(declaration)
            .chain(satisfied)
            .flat_map(move |specific| {
                std::iter::once(specific).chain(
                    model
                        .types
                        .specialization()
                        .ancestors_in_scope(specific, ScopeBits::AnySpecialization)
                        .filter(move |general| *general != specific),
                )
            })
    }

    fn redefines(&self, specific: DeclarationId, general: DeclarationId) -> bool {
        self.model
            .types
            .specialization()
            .reaches(specific, general, ScopeBits::Redefinition)
    }

    fn is_namespace(&self, declaration: DeclarationId) -> bool {
        self.model
            .storage
            .declaration(declaration)
            .is_some_and(|declaration| {
                matches!(
                    declaration.kind,
                    DeclarationKind::Namespace
                        | DeclarationKind::Package
                        | DeclarationKind::LibraryPackage
                )
            })
    }

    fn is_standard_library(&self, declaration: DeclarationId) -> bool {
        self.model.is_standard_library(declaration)
    }

    /// The first authored reference of one kind that a declaration is the source of.
    fn reference_of(
        &self,
        declaration: DeclarationId,
        kind: ReferenceKind,
    ) -> Option<AuthoredReferenceId> {
        self.model
            .outgoing_reference_ids(declaration)
            .iter()
            .copied()
            .find(|id| {
                self.model
                    .storage
                    .references
                    .get(id.index())
                    .is_some_and(|reference| reference.kind == kind && !reference.flags.implied)
            })
    }

    fn spelling(&self, reference: AuthoredReferenceId) -> Box<str> {
        let Some(authored) = self.model.storage.references.get(reference.index()) else {
            return Box::default();
        };
        match authored
            .operand_spelling
            .and_then(|spelling| self.model.storage.symbol(spelling))
        {
            Some(spelling) => spelling.into(),
            None => self.model.authored_path(authored.path).into(),
        }
    }

    fn label(&self, declaration: DeclarationId) -> Box<str> {
        self.model.known_name(declaration).into()
    }

    /// The authored text of an expression, on one line.
    fn text(&self, expression: DeclarationId) -> Box<str> {
        self.model
            .storage
            .declaration(expression)
            .and_then(|declaration| {
                let source = self.sources.parsed(declaration.document)?.source.as_str();
                let span = declaration.span;
                source.get(span.offset..span.offset.checked_add(span.len)?)
            })
            .map(|text| text.split_whitespace().collect::<Vec<_>>().join(" "))
            .unwrap_or_default()
            .into()
    }
}
