# Calculation expressions

Spec42 distinguishes parsing, semantic resolution and evaluation. A parsed expression can
resolve its references without being executable by the model-level evaluator. A clean
validation result therefore does not guarantee a computed value.

In VS Code, Spec42 shows computed feature values next to their expressions. It also shows types
inherited through redefinition or subsetting. Both are on by default. Use
`spec42.inlayHints.evaluatedValues` and `spec42.inlayHints.implicitTypes` to control them
independently.

To try a computed hint with the bundled models, add
`attribute nominalMillivolts : Integer = 3 * 1500;` to `BatteryOutlet` in the timer model,
or `attribute nominalMillivolts : Integer = 12 * 1000;` to `PowerPort` in the drone model.
The editor shows `⇒ 4500` and `⇒ 12000` respectively.

## Inherited roll-ups

Define a roll-up such as `attribute totalMass : MassValue = chassis.mass + supply.mass;`
on the architecture. A usage of a specialized architecture can supply different part
designs through redefinition. Spec42 evaluates the inherited roll-up using the effective
attribute values of that usage, so candidates can produce different totals from the
same expression.

Use [model-export](CLI-REFERENCE.md#model-export) to read each candidate's result. When
an input attribute has no value binding, the export can name it by its authored path,
such as `supply.mass`.

The same holds when you read the roll-up through a part: `candidateA.totalMass` is the total of
`candidateA`, with its own designs, and not the total of the general architecture.

## Quantities and units

The unit in square brackets is a reference. Spec42 resolves it through imports and scopes like
any other name, and calculates with the unit it resolves to, not with its text:

- Different names for the same unit, such as `[SI::kg]` and `[SI::kilogram]`, are the same unit
  in arithmetic and comparisons.
- A unit must be visible. `30 [A]` without importing `SI` reports `unresolved_reference`. Use
  `[SI::A]` or import the unit.
- A local name hides a unit of the same name. With `part def kg;` in scope, `3 [kg]` reports
  `unknown_unit_symbol`, because that `kg` is not a measurement reference.
- Operators check dimensions. With a speed `v_inf`, a force `mu_Moon` and a length
  `r_periapsis`, the expression `v_inf^2 + 2*mu_Moon/r_periapsis` reports
  `incompatible_quantity_dimensions`, because it adds L^2·T^-2 to M·T^-2. An operand whose type
  is unknown is not reported. A number without a unit has dimension 1, so `mass <= 2000` is reported
  too: write `mass <= 2000 [kg]`.
- A measured value bound to a scalar feature, such as `attribute mixed : Real = 2 [SI::kg];`,
  reports `attribute_value_type_mismatch`.

Values in different units of one dimension are converted before they are added or compared, with
the conversion factors the unit declarations give. `12000 [g] <= 10 [kg]` is false, and
`1 [kg] + 500 [g]` is `1.5 [kg]`: a sum keeps the unit of its first operand. Products, quotients
and powers combine units, so `2 [kg] * 3 [m/s^2] <= 6 [N]` is true, and the result is written in the
simplest product of the units it came from: `10 [W*h] / 2 [W]` is `5 [h]`. The quotient of two
quantities of one kind, such as `20 [kg] / 1200 [kg]`, is a plain number.

`x ^ 0.5` and the `sqrt` of `QuantityCalculations` give a root its unit when there is one: the root
of `25 [m^2]` is `5.0 [m]`. The root of `2 [m]` stays unevaluated.

Some conversions have no usable factor and stay unevaluated: temperatures in different scales (no
offset is applied), logarithmic units such as the decibel, `[bit]` with `[byte]`, and `[tonne]` or
`['astronomical unit']` with other units, because the pinned library declares those two with a wrong
factor (each use reports `library_unit_wrong_factor`). See [Quantity diagnostics](VALIDATION.md#quantity-diagnostics) for Celsius
temperatures.

## Sums over repeated parts

`sum(wheels.mass)` adds the mass of every wheel. With `part wheels : Wheel[4]` and a mass of
`5 [kg]`, the result is `20 [kg]`, and a chain multiplies along the way: five bolts on each of
four wheels are 20 bolts.

The sum stays unevaluated, and no constraint that uses it is reported, when the model does not fix
the values:

- the multiplicity is open, such as `[*]` or `[2..8]`
- a part of the element being evaluated subsets the feature and may change its value, such as
  `part spare :> wheels { :>> mass = 6 [kg]; }`.

`wheels.mass + 1 [kg]` is unevaluated too, because it needs one mass and there are four.

## Calls to your own calculations

A call to a `calc def` of the model has the value of its result expression with the arguments in
place of the parameters:

```sysml
calc def Payload { in capacity : Integer; in fuel : Integer default 10; return : Integer; capacity - fuel }
attribute left : Integer = Payload(100);                            // 90
attribute less : Integer = Payload(fuel = 30, capacity = 100);      // 70
```

Arguments go by position or by name. A parameter without an argument takes its default, and a
specialized calculation may add, redefine or inherit parameters. A call stays unevaluated when a
parameter it needs has neither argument nor value, or when the calculation calls itself.

## Enumerated values

`==` and `!=` compare two enumerated values: with `enum def Mode { enum normal; enum degraded; }`
and `mode = Mode::normal`, the condition `mode == Mode::degraded` is false. An enumeration gives its
values no order, so `<` and `>` between them stay unevaluated.

## Collection callbacks

A collection body has its own scope for parameters, local members and the result expression:

```sysml
package Calculations {
    private import ScalarValues::*;
    private import NumericalFunctions::*;

    calc def PositiveTotal {
        in contributions : Real[0..*];
        return result : Real = sum(contributions
            ->select { in value : Real; value > 0.0 });
    }
}
```

Spec42 resolves the callback parameter type and the references inside the body. Callback names
shadow enclosing names and do not become members of the enclosing calculation. The same scope
rules apply to `->collect`, `->forAll` and the braced dot shorthand forms.

Higher-order callback execution is not implemented. Expressions containing these callbacks
report an explicit unsupported evaluation outcome rather than being evaluated as if the callback
were absent. This includes the filtered `sum` above. Constant folding of ordinary scalar
expressions is supported; executing library functions is separate.

## What is not supported

These forms are rejected when a calculation is analysed:

- Infinity literals (`*`) in formula positions.
- Metadata classification (`@Metaclass`).
- Selector-based collect (`base.**selector`, distinct from braced `->collect`).
- Unary plus and complement operators.

Some supported forms have restricted operands or only partial semantic representation. Indexed
member access (such as `edges#(i).vertices`) resolves members through the index result, including
nested indices, casts and conditional index operands, but Spec42 does not evaluate an indexed
occurrence. The type in an extent expression (`all Type`) resolves too, but its instances are not listed. Do not infer that an invocation, constructor or higher-order call executes from the
fact that its references resolve. The [conformance matrix](../reference/CONFORMANCE-MATRIX.md)
marks expressions and units as partial.

The body scope follows [KerML 1.0](https://www.omg.org/spec/KerML/1.0/PDF), clauses
8.2.5.8.2–8.2.5.8.3. Remaining semantic gaps are tracked in
[#337](https://github.com/elan8/spec42/issues/337); full collection callback evaluation is tracked in
[#338](https://github.com/elan8/spec42/issues/338).
