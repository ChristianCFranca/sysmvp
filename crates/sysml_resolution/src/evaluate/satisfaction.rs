//! Whether each authored `satisfy` is true for the element it names.
//!
//! A satisfy usage asserts that the requirement is true when its subject is the `by` element
//! (SysML 7.21.4). Authored and contextual evaluation answer what an expression is worth where it
//! is written; this phase answers it for that one subject. It follows feature paths through
//! *places*: a declaration seen from its owning place, so `drone.mass` read with `drone` bound to
//! `heavy` finds the redefinition of `mass` that `heavy` owns.
//!
//! Nothing is guessed. Anything the model leaves open (no value, several values, an expression
//! outside the evaluated slice) ends as an obstacle the reader can act on, never as a verdict.

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use sysml_contract::{MembershipRole, RequirementConstraintKind};

use super::classify::{classify_authored, ExpressionEvalShape};
use super::fold::{fold_eval_node_pending, EvalNode, EvalOperand, OperandValue};
use super::repetition::{Repetition, Repetitions};
use super::UnitBindings;
use crate::index::types::ScopeBits;
use crate::lower::facts::PendingEvaluationFact;
use crate::lower::storage::ParsedSources;
use crate::model::resolver::SemanticModel;
use crate::model::{
    AuthoredReferenceId, DeclarationId, DeclarationKind, EvaluatedValue, ReferenceKind,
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

pub(crate) fn settle<D>(
    model: &SemanticModel<D>,
    sources: &ParsedSources,
    units: &UnitBindings,
) -> SatisfactionIndex {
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
    if satisfies.is_empty() {
        return SatisfactionIndex::new();
    }
    let ran = model.metadata.has_evaluation
        && model.resolution.solver_status == SolverStatus::Converged
        && !model
            .evaluation
            .iter()
            .any(|fact| matches!(fact.state, EvaluationState::NotRun));
    if !ran {
        return satisfies
            .into_iter()
            .map(|satisfy| (satisfy, RequirementSatisfaction::without(Verdict::NotRun)))
            .collect();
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
        depth: 0,
    };
    satisfies
        .into_iter()
        .map(|satisfy| (satisfy, evaluator.satisfaction(satisfy)))
        .collect()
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

/// An expression and the place its names are read from.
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
                .map(|operand| (self.evaluate(operand.site), operand.repetition))
                .and_then(|(settled, repetition)| {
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
            let operands = program
                .operands
                .iter()
                .map(|(operand, reference)| {
                    let target = match reference {
                        Some(reference) => self.operand_site(site.1, *reference),
                        None => Err(Obstacle::Unresolved {
                            name: self.text(site.0),
                        }),
                    };
                    (*operand, target)
                })
                .collect::<BTreeMap<_, _>>();
            let mut needed = None;
            let mut obstacles = BTreeSet::new();
            let value = match &program.shape {
                ExpressionEvalShape::Literal(value)
                | ExpressionEvalShape::ConstantFolded(value) => Some(value.clone()),
                ExpressionEvalShape::Unsupported => Some(EvaluatedValue::NonConstant),
                ExpressionEvalShape::HasOperand(tree) => {
                    fold_eval_node_pending(tree, &mut |operand| match operands.get(&operand) {
                        None => Some(EvaluatedValue::UnresolvedOperand.into()),
                        Some(Err(obstacle)) => {
                            obstacles.insert(obstacle.clone());
                            Some(OperandValue::from(match obstacle {
                                Obstacle::Unresolved { .. } => EvaluatedValue::UnresolvedOperand,
                                Obstacle::Cyclic => EvaluatedValue::NonConverged,
                                _ => EvaluatedValue::NonConstant,
                            }))
                        }
                        Some(Ok(target)) => {
                            if let Some(settled) = self.settled.get(&target.site) {
                                obstacles.extend(settled.obstacles.iter().cloned());
                                // Only the reason when the expression needs one value: a `sum`
                                // that takes them all settles, which clears the obstacles.
                                obstacles.extend(target.repeated.as_ref().map(|feature| {
                                    Obstacle::NotSingleValued {
                                        feature: feature.clone(),
                                    }
                                }));
                                return Some(OperandValue {
                                    value: settled.value.clone(),
                                    repetition: target.repetition,
                                });
                            }
                            if stack.contains(&target.site) {
                                obstacles.insert(Obstacle::Cyclic);
                                return Some(EvaluatedValue::NonConverged.into());
                            }
                            needed = Some(target.site);
                            None
                        }
                    })
                }
            };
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
            None if self.is_enumerated_value(place) => Err(Obstacle::EnumeratedValue {
                value: self.spelling(reference),
            }),
            None => Err(Obstacle::MissingValue {
                feature: self.spelling(reference),
            }),
        }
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
    /// constraint or calculation keeps the result expression of whatever it specializes.
    fn site(&mut self, place: PlaceId) -> Result<Option<Site>, Obstacle> {
        let Place {
            declaration, owner, ..
        } = self.place(place);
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
            [] => Ok(None),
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
            let within = self.referent(place)?;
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
            let bound = this.follow_path(from, reference)?;
            this.referent(bound)
        })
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
        let declaration = self.place(place).declaration;
        if matches!(self.site(place), Ok(Some(_))) {
            return true;
        }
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
        let place = Place {
            declaration,
            owner,
            context,
            subject,
        };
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
        self.model
            .storage
            .declaration(declaration)
            .and_then(|declaration| self.model.storage.document(declaration.document))
            .is_some_and(|document| document.role == SourceRole::StandardLibrary)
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
