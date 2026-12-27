//! What each measurement unit is worth, derived from the unit's own library declaration.
//!
//! The library states a unit's relation to other units in two places: its `unitConversion`
//! (`kilogram` is `kilo` times `gram`, `minute` is 60 `second`) and its value (`newton` is
//! `kg*m/s^2`). A unit that states neither is a base of its own. Reducing every unit to a factor
//! over a product of bases is what lets `12000 [g]` be compared with `10 [kg]`; two units whose
//! bases differ are never converted, whatever they are called.

use std::collections::BTreeMap;
use std::sync::Arc;

use super::classify::{classify_authored, ExpressionEvalShape};
use super::fold::{fold_eval_node, EvalNode, EvalOperand};
use super::OperandTargets;
use crate::index::expressions::{
    conforms, find_anchor, Anchor, SettledUnit, UnitOutcome, MISDECLARED_UNITS,
};
use crate::index::types::{ScopeBits, TypeIndex};
use crate::lower::storage::{ParsedSources, SemanticModelStorage};
use crate::model::{
    AuthoredReferenceId, DeclarationId, DocumentIdx, EvaluatedValue, QuantityUnitBinding,
    ReferenceKind,
};
use crate::resolve::results::{ResolutionResults, ResolutionStatus};
use sysml_v2_parser::ast::{BinaryOperator, UnaryOperator};

/// A unit as a factor over integer powers of base units.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct UnitScale {
    factor: f64,
    bases: BTreeMap<DeclarationId, i64>,
}

impl UnitScale {
    fn base(unit: DeclarationId) -> Self {
        Self {
            factor: 1.0,
            bases: BTreeMap::from([(unit, 1)]),
        }
    }

    fn number(factor: f64) -> Option<Self> {
        (factor.is_finite() && factor > 0.0).then(|| Self {
            factor,
            bases: BTreeMap::new(),
        })
    }

    /// `self * other^power`, or `None` when a power or the factor leaves its domain.
    pub(crate) fn product(&self, other: &Self, power: i64) -> Option<Self> {
        let factor = self.factor * other.factor.powi(i32::try_from(power).ok()?);
        let mut result = Self::number(factor)?;
        result.bases = self.bases.clone();
        for (&base, &exponent) in &other.bases {
            let total = result
                .bases
                .get(&base)
                .copied()
                .unwrap_or(0)
                .checked_add(exponent.checked_mul(power)?)?;
            if total == 0 {
                result.bases.remove(&base);
            } else {
                result.bases.insert(base, total);
            }
        }
        Some(result)
    }

    /// `self^power`, or `None` when a base would keep a fractional exponent: the square root of
    /// `m^2` is `m`, and the square root of `m` is no product of units.
    pub(crate) fn power(&self, power: f64) -> Option<Self> {
        let mut result = Self::number(self.factor.powf(power))?;
        for (&base, &exponent) in &self.bases {
            result
                .bases
                .insert(base, multiplied_exponent(exponent, power)?);
        }
        result.bases.retain(|_, exponent| *exponent != 0);
        Some(result)
    }

    /// How many `other` one of this unit is, when both measure over the same bases.
    pub(crate) fn ratio_to(&self, other: &Self) -> Option<f64> {
        (self.bases == other.bases).then_some(self.factor / other.factor)
    }

    /// The plain number this scale stands for, when every base cancelled out.
    pub(crate) fn dimensionless_factor(&self) -> Option<f64> {
        self.bases.is_empty().then_some(self.factor)
    }
}

/// `exponent * power` where that is a whole number, as the exponent of a unit has to be. `power`
/// may be the nearest `f64` of a third, so a result this close to a whole number is one.
fn multiplied_exponent(exponent: i64, power: f64) -> Option<i64> {
    let product = exponent as f64 * power;
    let whole = product.round();
    ((product - whole).abs() < 1e-9 && whole.abs() <= f64::from(i32::MAX)).then_some(whole as i64)
}

/// A unit as it is written: powers of the units it was computed from, in the order they came in.
///
/// This is the display counterpart of [`UnitScale`]. `W*h/W` is `h` because `W` cancels out, while
/// `kg*m/g` stays: writing it as `m` would change the number in front of it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct UnitPowers(Vec<UnitPower>);

#[derive(Debug, Clone, PartialEq, Eq)]
struct UnitPower {
    unit: Option<DeclarationId>,
    name: String,
    exponent: i64,
}

impl UnitPowers {
    pub(crate) fn of(unit: Option<DeclarationId>, name: &str) -> Self {
        Self(vec![UnitPower {
            unit,
            name: name.to_owned(),
            exponent: 1,
        }])
    }

    /// `self * other^power`.
    pub(crate) fn product(&self, other: &Self, power: i64) -> Option<Self> {
        let mut result = self.clone();
        for added in &other.0 {
            let exponent = added.exponent.checked_mul(power)?;
            let same = result.0.iter_mut().find(|own| {
                if own.unit.is_some() && added.unit.is_some() {
                    own.unit == added.unit
                } else {
                    own.name == added.name
                }
            });
            match same {
                Some(own) => own.exponent = own.exponent.checked_add(exponent)?,
                None => result.0.push(UnitPower {
                    exponent,
                    ..added.clone()
                }),
            }
        }
        result.0.retain(|unit| unit.exponent != 0);
        Some(result)
    }

    pub(crate) fn power(&self, power: f64) -> Option<Self> {
        self.0
            .iter()
            .map(|unit| {
                Some(UnitPower {
                    exponent: multiplied_exponent(unit.exponent, power)?,
                    ..unit.clone()
                })
            })
            .collect::<Option<_>>()
            .map(Self)
    }

    /// The one declared unit this is, when nothing else is left.
    pub(crate) fn sole_unit(&self) -> Option<DeclarationId> {
        match self.0.as_slice() {
            [only] if only.exponent == 1 => only.unit,
            _ => None,
        }
    }

    /// The unit spelled as SysML would write it: `kg*m/s^2`, `W/(m^2*K)`, `s^-1`.
    pub(crate) fn text(&self) -> String {
        if let [only] = self.0.as_slice() {
            if only.exponent == 1 {
                return only.name.clone();
            }
        }
        let spelled = |unit: &UnitPower, exponent: i64| {
            let name = if unit.name.contains(['*', '/', '^']) {
                format!("({})", unit.name)
            } else {
                unit.name.clone()
            };
            match exponent {
                1 => name,
                _ => format!("{name}^{exponent}"),
            }
        };
        let (over, under) = self
            .0
            .iter()
            .partition::<Vec<_>, _>(|unit| unit.exponent > 0);
        let join = |units: &[&UnitPower], sign: i64| {
            units
                .iter()
                .map(|unit| spelled(unit, sign * unit.exponent))
                .collect::<Vec<_>>()
                .join("*")
        };
        match (over.is_empty(), under.len()) {
            (true, _) => join(&under, 1),
            (false, 0) => join(&over, 1),
            (false, 1) => format!("{}/{}", join(&over, 1), join(&under, -1)),
            (false, _) => format!("{}/({})", join(&over, 1), join(&under, -1)),
        }
    }
}

/// The operators of one authored unit expression (`km/h`, `kg*m/s^2`), whose names are the
/// source ranges of their `QuantityUnit` references.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum UnitShape {
    Unit {
        offset: usize,
        len: usize,
        name: String,
    },
    Product(Box<UnitShape>, Box<UnitShape>),
    Quotient(Box<UnitShape>, Box<UnitShape>),
    Power(Box<UnitShape>, i64),
}

impl UnitShape {
    fn scale(
        &self,
        unit: &impl Fn(usize, usize) -> Option<Arc<UnitScale>>,
    ) -> Option<Arc<UnitScale>> {
        Some(match self {
            Self::Unit { offset, len, .. } => unit(*offset, *len)?,
            Self::Product(left, right) => {
                Arc::new(left.scale(unit)?.product(right.scale(unit)?.as_ref(), 1)?)
            }
            Self::Quotient(left, right) => {
                Arc::new(left.scale(unit)?.product(right.scale(unit)?.as_ref(), -1)?)
            }
            Self::Power(base, exponent) => Arc::new(base.scale(unit)?.power(*exponent as f64)?),
        })
    }

    /// The same unit as powers of the names it is written with.
    fn powers(&self, unit: &impl Fn(usize, usize) -> Option<DeclarationId>) -> Option<UnitPowers> {
        match self {
            Self::Unit { offset, len, name } => Some(UnitPowers::of(unit(*offset, *len), name)),
            Self::Product(left, right) => left.powers(unit)?.product(&right.powers(unit)?, 1),
            Self::Quotient(left, right) => left.powers(unit)?.product(&right.powers(unit)?, -1),
            Self::Power(base, exponent) => base.powers(unit)?.power(*exponent as f64),
        }
    }
}

/// The library declarations a unit's scale is read through.
struct ConversionAnchors {
    conversion: Anchor,
    reference_unit: Anchor,
    factor: Anchor,
    prefix: Anchor,
    prefix_factor: Anchor,
    one: Anchor,
    /// [`MISDECLARED_UNITS`]. Each stays a base of its own, so nothing is computed from the wrong
    /// factor and tonnes still compare with tonnes.
    misdeclared: [Anchor; MISDECLARED_UNITS.len()],
    temperature_difference: Anchor,
    thermodynamic_temperature: Anchor,
}

impl ConversionAnchors {
    fn find(storage: &SemanticModelStorage) -> Self {
        let measurement = |owner: &str, member: &str| {
            find_anchor(storage, &["MeasurementReferences", owner, member])
        };
        Self {
            conversion: measurement("MeasurementUnit", "unitConversion"),
            reference_unit: measurement("UnitConversion", "referenceUnit"),
            factor: measurement("UnitConversion", "conversionFactor"),
            prefix: measurement("ConversionByPrefix", "prefix"),
            prefix_factor: measurement("UnitPrefix", "conversionFactor"),
            one: find_anchor(storage, &["MeasurementReferences", "one"]),
            misdeclared: MISDECLARED_UNITS.map(|unit| find_anchor(storage, unit.path)),
            temperature_difference: find_anchor(storage, &["ISQ", "TemperatureDifferenceUnit"]),
            thermodynamic_temperature: find_anchor(
                storage,
                &["ISQBase", "ThermodynamicTemperatureUnit"],
            ),
        }
    }
}

/// The settled facts a unit's scale is derived from.
pub(crate) struct UnitInputs<'a> {
    pub(crate) storage: &'a SemanticModelStorage,
    pub(crate) sources: &'a ParsedSources,
    pub(crate) resolution: &'a ResolutionResults,
    pub(crate) types: &'a TypeIndex,
    pub(crate) operand_targets: &'a OperandTargets,
}

struct ScaleDerivation<'a> {
    inputs: &'a UnitInputs<'a>,
    anchors: ConversionAnchors,
    children: BTreeMap<DeclarationId, Vec<DeclarationId>>,
    value_expressions: Box<[Option<DeclarationId>]>,
    /// Position of each expression's evaluation fact in storage.
    facts: BTreeMap<DeclarationId, usize>,
    /// `None` while a unit is being derived, so a circular definition ends without a scale.
    scales: BTreeMap<DeclarationId, Option<Arc<UnitScale>>>,
}

impl<'a> ScaleDerivation<'a> {
    fn new(inputs: &'a UnitInputs<'a>) -> Self {
        let mut children = BTreeMap::<_, Vec<_>>::new();
        for (index, declaration) in inputs.storage.declarations.iter().enumerate() {
            // Only a declaration that redefines something can state a conversion member.
            if let (Some(owner), Ok(id)) = (declaration.owner, DeclarationId::from_index(index)) {
                if inputs
                    .types
                    .specialization()
                    .entries(id)
                    .iter()
                    .any(|(_, scopes)| scopes & ScopeBits::Redefinition.bit() != 0)
                {
                    children.entry(owner).or_default().push(id);
                }
            }
        }
        Self {
            inputs,
            anchors: ConversionAnchors::find(inputs.storage),
            children,
            value_expressions: inputs.storage.value_expressions(),
            facts: inputs
                .storage
                .evaluation_facts
                .iter()
                .enumerate()
                .map(|(index, fact)| (fact.declaration, index))
                .collect(),
            scales: BTreeMap::new(),
        }
    }

    fn member(&self, owner: DeclarationId, anchor: Anchor) -> Option<DeclarationId> {
        let anchor = anchor?;
        self.children.get(&owner)?.iter().copied().find(|child| {
            self.inputs
                .types
                .specialization()
                .reaches(*child, anchor, ScopeBits::Redefinition)
        })
    }

    /// The value expression of `declaration`, classified, with the declaration its operands are
    /// recorded under.
    fn value(&self, declaration: DeclarationId) -> Option<(DeclarationId, ExpressionEvalShape)> {
        let expression = self
            .value_expressions
            .get(declaration.index())
            .copied()
            .flatten()?;
        let fact = &self.inputs.storage.evaluation_facts[*self.facts.get(&expression)?];
        // Unit definitions hold names and numbers, never quantity literals, so no unit site of
        // the expression needs binding.
        let shape = classify_authored(
            self.inputs.sources,
            &fact.expression,
            &UnitBindings::default(),
        );
        Some((expression, shape))
    }

    fn operand(&self, expression: DeclarationId, operand: EvalOperand) -> Option<DeclarationId> {
        self.inputs
            .operand_targets
            .get(&expression)?
            .get(&operand)
            .copied()
            .flatten()
    }

    fn number(&self, declaration: DeclarationId) -> Option<f64> {
        let (_, shape) = self.value(declaration)?;
        match shape {
            ExpressionEvalShape::Literal(value) | ExpressionEvalShape::ConstantFolded(value) => {
                match value {
                    EvaluatedValue::Integer(value) => Some(value as f64),
                    EvaluatedValue::Real(value) => Some(value),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    fn scale(&mut self, unit: DeclarationId) -> Option<Arc<UnitScale>> {
        if let Some(settled) = self.scales.get(&unit) {
            return settled.clone();
        }
        self.scales.insert(unit, None);
        let scale = self.derive(unit).map(Arc::new);
        self.scales.insert(unit, scale.clone());
        scale
    }

    fn derive(&mut self, unit: DeclarationId) -> Option<UnitScale> {
        if self.anchors.misdeclared.contains(&Some(unit)) || self.has_offset_zero(unit) {
            return Some(UnitScale::base(unit));
        }
        if let Some(conversion) = self.member(unit, self.anchors.conversion) {
            let reference = self.member(conversion, self.anchors.reference_unit)?;
            let (expression, shape) = self.value(reference)?;
            let reference = self.expression_scale(expression, &shape)?;
            let factor = match self.member(conversion, self.anchors.factor) {
                Some(factor) => self.number(factor)?,
                None => {
                    let prefix = self.member(conversion, self.anchors.prefix)?;
                    let (expression, shape) = self.value(prefix)?;
                    let ExpressionEvalShape::HasOperand(EvalNode::Operand(operand)) = shape else {
                        return None;
                    };
                    let prefix = self.operand(expression, operand)?;
                    self.number(self.member(prefix, self.anchors.prefix_factor)?)?
                }
            };
            return UnitScale::number(factor)?.product(&reference, 1);
        }
        let Some((expression, shape)) = self.value(unit) else {
            return Some(UnitScale::base(unit));
        };
        // `byte = one`, `bit = one`, `decibel = one`: the library says each is dimensionless and
        // nothing about how one relates to another, so equating them would be a guess.
        if let ExpressionEvalShape::HasOperand(EvalNode::Operand(operand)) = &shape {
            if self.operand(expression, *operand) == self.anchors.one {
                return Some(UnitScale::base(unit));
            }
        }
        self.expression_scale(expression, &shape)
    }

    /// Whether the unit also measures temperatures from a zero other than absolute zero. The
    /// library writes both a difference and a `CelsiusTemperatureValue` in `'°C'`, so converting
    /// it to kelvin would drop the offset of the second.
    fn has_offset_zero(&self, unit: DeclarationId) -> bool {
        let typed_by = |anchor: Anchor| {
            anchor.is_some_and(|anchor| {
                self.inputs
                    .types
                    .direct_types(unit)
                    .iter()
                    .any(|(ty, _)| conforms(self.inputs.types, *ty, anchor))
            })
        };
        typed_by(self.anchors.temperature_difference)
            && !typed_by(self.anchors.thermodynamic_temperature)
    }

    fn expression_scale(
        &mut self,
        expression: DeclarationId,
        shape: &ExpressionEvalShape,
    ) -> Option<UnitScale> {
        match shape {
            ExpressionEvalShape::HasOperand(node) => self.node_scale(expression, node),
            _ => None,
        }
    }

    fn node_scale(&mut self, expression: DeclarationId, node: &EvalNode) -> Option<UnitScale> {
        match node {
            EvalNode::Operand(operand) => {
                let unit = self.operand(expression, *operand)?;
                Some(self.scale(unit)?.as_ref().clone())
            }
            EvalNode::Literal(EvaluatedValue::Integer(value)) => UnitScale::number(*value as f64),
            EvalNode::Literal(EvaluatedValue::Real(value)) => UnitScale::number(*value),
            EvalNode::Arithmetic(operator, left, right) => match operator {
                BinaryOperator::Mul => {
                    let right = self.node_scale(expression, right)?;
                    self.node_scale(expression, left)?.product(&right, 1)
                }
                BinaryOperator::Div => {
                    let right = self.node_scale(expression, right)?;
                    self.node_scale(expression, left)?.product(&right, -1)
                }
                BinaryOperator::Pow | BinaryOperator::Exp => {
                    let exponent = match right.as_ref() {
                        EvalNode::Literal(EvaluatedValue::Integer(_))
                        | EvalNode::Unary(UnaryOperator::Minus, _) => {
                            fold_eval_node(right, &mut |_| EvaluatedValue::NonConstant.into())
                        }
                        _ => return None,
                    };
                    let EvaluatedValue::Integer(exponent) = exponent else {
                        return None;
                    };
                    self.node_scale(expression, left)?.power(exponent as f64)
                }
                _ => None,
            },
            _ => None,
        }
    }
}

/// Lookup by source occurrence, shared by authored and contextual evaluation.
#[derive(Default)]
pub(crate) struct UnitBindings {
    by_site: BTreeMap<(DocumentIdx, usize, usize), UnitBinding>,
    /// The unit each name inside a compound unit (`km` and `h` in `[km/h]`) resolved to.
    compound_names: BTreeMap<(DocumentIdx, usize, usize), DeclarationId>,
    scales: BTreeMap<DeclarationId, Arc<UnitScale>>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum UnitBinding {
    Resolved(DeclarationId),
    Invalid,
    Unsupported,
}

impl UnitBindings {
    pub(crate) fn new(units: &[SettledUnit], inputs: &UnitInputs<'_>) -> Self {
        let mut bindings = Self::default();
        let mut compounds = std::collections::BTreeSet::new();
        for unit in units {
            let binding = match unit.outcome {
                UnitOutcome::Resolved { unit, .. } => UnitBinding::Resolved(unit),
                UnitOutcome::UnknownSymbol
                | UnitOutcome::Unresolved
                | UnitOutcome::Ambiguous(_) => UnitBinding::Invalid,
                UnitOutcome::UnsupportedExpression => {
                    compounds.insert(unit.declaration);
                    UnitBinding::Unsupported
                }
                UnitOutcome::CatalogUnavailable => UnitBinding::Unsupported,
            };
            bindings
                .by_site
                .entry((unit.document, unit.span.offset, unit.span.len))
                .and_modify(|previous| {
                    if *previous != binding {
                        *previous = UnitBinding::Invalid;
                    }
                })
                .or_insert(binding);
        }
        if !compounds.is_empty() {
            for (index, reference) in inputs.storage.references.iter().enumerate() {
                if reference.kind != ReferenceKind::QuantityUnit
                    || !compounds.contains(&reference.source)
                {
                    continue;
                }
                let (Ok(id), Some(source)) = (
                    AuthoredReferenceId::from_index(index),
                    inputs.storage.declaration(reference.source),
                ) else {
                    continue;
                };
                if let Some(ResolutionStatus::Resolved(unit)) = inputs.resolution.outcome(id) {
                    bindings.compound_names.insert(
                        (source.document, reference.span.offset, reference.span.len),
                        unit,
                    );
                }
            }
        }
        let used = bindings
            .by_site
            .values()
            .filter_map(|binding| match binding {
                UnitBinding::Resolved(unit) => Some(*unit),
                _ => None,
            })
            .chain(bindings.compound_names.values().copied())
            .collect::<std::collections::BTreeSet<_>>();
        if !used.is_empty() {
            let mut derivation = ScaleDerivation::new(inputs);
            // A compound may name something that is not a unit; only a measurement unit has a
            // scale, so such a compound stays unsupported.
            let measurement_unit = find_anchor(
                inputs.storage,
                crate::index::expressions::MEASUREMENT_UNIT_PATH,
            );
            for unit in used {
                if !measurement_unit.is_some_and(|anchor| conforms(inputs.types, unit, anchor)) {
                    continue;
                }
                if let Some(scale) = derivation.scale(unit) {
                    bindings.scales.insert(unit, scale);
                }
            }
        }
        bindings
    }

    pub(super) fn bind(&self, tree: &mut EvalNode, document: DocumentIdx) {
        tree.visit_mut(&mut |node| {
            let EvalNode::Literal(value) = node else {
                return;
            };
            let EvaluatedValue::Quantity(_, unit) = value else {
                return;
            };
            let QuantityUnitBinding::Authored { offset, len, shape } = &unit.binding else {
                return;
            };
            match self.by_site.get(&(document, *offset, *len)) {
                Some(UnitBinding::Resolved(id)) => {
                    unit.scale = self.scales.get(id).cloned();
                    unit.powers = UnitPowers::of(Some(*id), &unit.text);
                    unit.binding = QuantityUnitBinding::Resolved(*id);
                }
                Some(UnitBinding::Invalid) => *value = EvaluatedValue::UnresolvedOperand,
                Some(UnitBinding::Unsupported) | None => {
                    let named =
                        |offset, len| self.compound_names.get(&(document, offset, len)).copied();
                    unit.scale =
                        shape.scale(&|offset, len| self.scales.get(&named(offset, len)?).cloned());
                    unit.powers = shape
                        .powers(&named)
                        .unwrap_or_else(|| UnitPowers::of(None, &unit.text));
                    unit.binding = QuantityUnitBinding::Unsupported;
                }
            }
        });
    }
}
