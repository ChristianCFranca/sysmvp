# Validation and diagnostics

Run the same SysMVP analysis in your editor and in automation. `sysmvp check` validates a SysML/KerML file or a workspace directory and can emit reports for people and CI systems. All commands and options are listed in the [CLI reference](CLI-REFERENCE.md).

## Check a workspace

Run validation from the repository root, passing the model directory and an explicit workspace root when useful:

```bash
sysmvp check model --workspace-root .
```

The command exits successfully when there are no errors. By default, warnings and information diagnostics are reported but do not fail the command. Make warnings blocking in a quality gate with:

```bash
sysmvp check model --warnings-as-errors
```

## Choose a report format

`check` supports `text`, `json`, `sarif`, and `junit` output. For example, write a SARIF report for a CI integration:

```bash
sysmvp check model --format sarif > sysmvp.sarif
```

Reports identify the affected document, location, severity, and message. The text, JSON, and SARIF formats also carry the diagnostic code; use that code as the stable starting point for investigation rather than parsing display text.

For a known, intentionally accepted diagnostic set, pass a prior JSON validation report as a baseline:

```bash
sysmvp check model --baseline known-diagnostics.json
```

The baseline filters matching diagnostics from the current report; it is a migration aid, not a substitute for fixing newly introduced problems.

## Investigate a diagnostic

Ask the CLI for the meaning and typical fix of a code, optionally including a model path to list matching instances:

```bash
sysmvp explain-diagnostic --code unresolved_type_reference --path model
```

Common next checks are to correct a type or package path, include the defining file in the workspace, or configure the library that owns an external type. The editor can also offer a relevant quick fix when one is available.

A name that does not resolve is an error: `unresolved_type_reference`, `unresolved_import_target` and `unresolved_reference` identify no element, so the relationship they author cannot exist (KerML 8.2.3.5 name resolution; the OMG pilot reports these as errors too). SysMVP still analyses the parts of the model that resolve. If the cause is a missing defining file or library, add it to the workspace or configure the library rather than suppressing the error. Ambiguous references are errors because several candidates are visible and resolution cannot choose one. `unresolved_specializes_reference` and `view_expose_unresolved` remain warnings.

One unresolved form stays a warning on purpose: `unresolved_member_of_untyped_feature`. It is reported when a feature chain such as `f.transformation` stops at a member of a feature that declares no type and is bound to a value (`attribute f = bolts#(i).frame;`). Such a feature takes its types only from the result of its value expression (KerML 8.3.3.3.4 `checkFeatureValuationSpecialization`), and SysMVP does not type every expression, so it cannot tell a missing member from an unknown type. Declare the feature's type to get a definite answer.

A global qualification `$::A::b` starts in the global namespace, which holds every root namespace, the model libraries included (SysML 7.5.5). When a workspace package has the name of a library package (`package Parts`), both are global members: `$::Parts::b` resolves when exactly one of them has `b` and is an ambiguous reference when both do. The bare `$::Parts`, like the simple name `Parts`, names the workspace package. Inside the library nothing changes: its documents keep reading their own packages, so a workspace package may be called `Actions`, `Cases` or `Calculations` and every action, case and calculation still has its library base, `start` and `done` included. Reference messages include the target as written. Value type mismatch messages identify the receiving feature and include the value and expected types when available.

## Quantity diagnostics

A value must have the quantity dimension of its attribute (SysML 9.8.9.1), and so must the operands of an addition, a subtraction or a comparison:

| Written | Reported | Write instead |
|---|---|---|
| `velocity : SpeedValue = 0 [m]` | error `incompatible_unit_dimension` | `0 [m/s]` |
| `mass : MassValue = length` | error `incompatible_unit_dimension` | a value computed as a mass |
| `mass : MassValue = count` | error `incompatible_unit_dimension` | `count [kg]` |
| `length > 3 [s]` | error `incompatible_quantity_dimensions` | a length on both sides |
| `vehicle.mass <= 2000` | error `incompatible_quantity_dimensions`: a number has no unit | `vehicle.mass <= 2000 [kg]` |
| `vehicle.mass > 0` | warning `incompatible_quantity_dimensions`, because the OMG library writes it too | `vehicle.mass > 0 [kg]` |
| `torque : TorqueValue = 3 [J]` | warning `unit_of_another_quantity`: the dimension is the same, the quantity is not | `3 ['N⋅m']` |

Another unit of the same dimension, such as `250 [mm]` for a length, is valid. SysMVP uses the declared types and resolved units to derive dimensions through multiplication, division, unary minus, and integer powers. An unresolved operand can leave its expression's dimension unknown.

With the pinned OMG library, use `20 [SI::'°C']` for a temperature difference or a `CelsiusTemperatureValue`, which measures the difference from the ice point. Use `293.15 [SI::K]` for a `ThermodynamicTemperatureValue`. The library also defines `SI::'°C_abs'` as an absolute interval scale. SysMVP resolves that scale and leaves scale expressions unevaluated. The dimension check does not apply temperature offsets.

The pinned library declares two units with a wrong conversion factor, and `library_unit_wrong_factor` marks each use of them:

| Unit | The library says | The right value | Write instead of `2 [...]` |
|---|---|---|---|
| `SI::tonne` (also `'metric ton'`) | 0.001 kg | 1000 kg | `2000 [kg]` |
| `SI::'astronomical unit'` (also `ua`) | 1.49597870691e22 m | 149597870700 m | `299195741.4 [km]` |

SysMVP does not convert with these factors, so a comparison with another unit stays undecided. The error is in the OMG library, up to at least its 2026-10 release; SysMVP ships the library as published.

## Requirement satisfaction

`satisfy maxMass by heavy;` asserts that `maxMass` is true with `heavy` as its subject (SysML 7.21.1). SysMVP evaluates the requirement for that element and reports `requirement_not_satisfied` when the model's own values contradict the claim:

```text
'heavy' does not satisfy 'maxMass': `drone.mass <= limit` is false (drone.mass = 12 [kg], limit = 10 [kg]).
```

- The values are the ones the element has: its redefinitions, its inherited values and defaults, and the values bound in the body of the `satisfy`.
- Nested and referenced requirements count. If an assumed constraint is false, the requirement asks nothing of that element and the claim holds.
- `not satisfy` claims the opposite, and is reported when the element does meet the requirement.
- Without an explicit `by`, a `satisfy` inside a part is about that part.

When the requirement's subject and the part have the same name, `satisfy heaterPower by heater;` names the subject itself, because the name is looked up inside the `satisfy` first (KerML 8.2.3.5). No element satisfies the requirement then, and the error `satisfy_by_own_subject` gives the name to write: `by Design::heater`. A chain, `by kettle.heater`, also reaches the part.

A claim the values do not decide is not reported. Hover over the `satisfy` to see its verdict and what is missing: a feature without a value, a feature that may have several values, an expression SysMVP does not evaluate (a collection callback, for example), or a requirement written only in words. A [Grid View](DIAGRAM-VIEW.md#reading-a-satisfaction-matrix) shows the verdict of every `satisfy` in its cell.

## Asserted constraints

`assert constraint` claims that a constraint is true, and `assert not constraint` that it is false (SysML 7.20.3). When the model's own values contradict the claim, SysMVP reports the warning `analysis_constraint_failed`. The constraint may be written in place or come from a definition, with its parameters bound in the usage:

```sysml
constraint def AtMost { in value : Real; in limit : Real; value <= limit }
part pump {
    attribute load : Real = 4;
    assert constraint withinLimit : AtMost { in value = load; in limit = 3; }
}
```

```text
Constraint 'withinLimit' is asserted in 'pump', but `value <= limit` is false (value = 4, limit = 3).
```

The parts and usages that inherit the assertion are checked with their own values. An assertion over the ends of a `connection def`, `interface def` or `allocation def` is checked at each usage, with the values of what it connects. As with `satisfy`, a claim the values do not decide is not reported.

## How follow-on diagnostics are reported

One mistake can make later analysis fail too. SysMVP reports such cascades by these rules, identically in the editor and in `sysmvp check` unless a rule says otherwise:

- **Parse errors are reported where recovery starts.** Each carries source `parser` and severity error. The parser keeps every declaration it can recover, so a document with a parse error is still analysed and its semantic diagnostics are still reported. The exception today is an unclosed body (`{` without its `}`): that document publishes no declarations, and only the missing-brace error is reported for it.
- **Nothing is dropped by default.** Apart from exact duplicates (same range, severity, code and message), the editor and `sysmvp check` show every diagnostic the analysis produced, so both surfaces show the same set for the same files.
- **`--strict-diagnostics` hides reference cascades.** With this flag, `sysmvp check` drops `unresolved_type_reference`, `unresolved_import_target`, `unresolved_specializes_reference`, `unresolved_reference`, `ambiguous_reference` and `ambiguous_import_target` diagnostics that start on a line before the document's first parse error. The editor never applies this rule.
- **Each participant in a cycle is reported.** Every declaration in a specialization cycle gets its own `specialization_cycle` error, so the cycle can be broken at any of them.
- **Fix the earliest error first when recovery dominates.** When a document's report is mostly parser recovery, `sysmvp check` adds advice to fix the earliest error in each file first; that usually removes the rest.

## Actors bound to the wrong thing

An `include` binds each actor of the included use case to an actor of the use case around it. `reference_value_type_mismatch` marks an actor whose value has a type unrelated to its own:

```sysml
include deliverEnergy {
    subject station;
    actor :>> vehicle = chargeVehicle::driver;
}
```

```text
The value has type Charging::Driver, but actor 'vehicle' expects Charging::Vehicle, and neither type specializes the other.
```

Most often the value names the wrong actor: here, `chargeVehicle::vehicle` was meant. If one thing really plays both roles, give it both types or make one type specialize the other.

It is a warning because SysML accepts the model: two definitions are not disjoint unless the model says so. SysMVP does not report an actor or a value without a type, or types where one specializes the other.

## Connection and port diagnostics

SysML v2 allows logical **part-to-part** `connect` statements (for example `connect navigation to system` between part usages). SysMVP does **not** emit `connection_endpoint_not_port` when both endpoints are part-like.

Port compatibility checks apply when endpoints are ports:

- `port_type_mismatch` compares port features and definitions. If two ports share a simple type name (for example `FillState`) but resolve to different `port def` elements in different packages, the message names the qualified definitions so you can align imports or reuse one port definition. At an end of a typed `interface`, the port is compared with the type the interface definition gives that end, whether you write `connect tank.outlet to engine.inlet` or name the ends. It is an error there when the two port definitions declare a feature of the same name, because the end inherits both, and a warning otherwise.
- Conjugation and direction mismatches are reported separately when feature lists are unavailable.

### Flows between unrelated items

A flow transfers its payload; it does not change it. `flow_item_type_incompatible` marks a flow whose two ends hold items of unrelated types, or whose `of` type is unrelated to the item at one end:

```text
This flow carries 'Fuel' from 'fuelSupply', but 'fuelReturn' expects 'NotFuel', and neither type specializes the other (modeling guidance: SysML allows it).
```

There are three usual causes:

- The flow ends at the wrong item. Name the one that belongs with the source.
- The item changes on the way, as fuel becomes exhaust gas. Model an `action` that takes one and produces the other.
- Both types mean the same thing. Declare it: `item def Coolant :> Water;`.

It is a warning because SysML accepts the model: two definitions are not disjoint unless the model says so. SysMVP does not report an end without a type, a `message`, a flow between ports, ends where any two types are related, a flow whose `of` type specializes both ends, or ends that both redefine standard library features, whose types the library chose (`output` and `input` in `StateSpaceRepresentation`).

### Flows that run backwards

A flow goes from an output to an input. `flow_end_direction_reversed` marks a flow that leaves an `in` feature or arrives at an `out` one:

```text
This flow runs backwards: it leaves 'engine.q.supply', which is `in` (the `~` of its port reverses it), and arrives at 'tank.p.supply', which is `out`. Swap its ends (modeling guidance: SysML allows it).
```

When only one end is wrong, the message names that one:

```text
This flow arrives at 'amplify.torqueOut', which is `out`, but a flow delivers what it carries to an `in` feature (modeling guidance: SysML allows it).
```

- Both ends are wrong: swap `from` and `to`.
- One end is wrong: name the feature with the right direction, or add or remove the `~` of the port.

It is a warning because SysML describes flows this way but has no rule that forbids the opposite. SysMVP does not report features without a direction or with `inout`, a `message`, or the outer end of a flow between a part or action and something inside it: there, taking from the outer `in` and delivering to the outer `out` is right.

## Frames that miss their concern def

`frame concern C;` is a complete declaration: it creates a concern named `C`, without a type, and frames that one. When a `concern def C` is visible there, `framed_concern_hides_definition` points it out:

```text
This frames a new concern named `BrakingConcern`, not the `concern def BrakingConcern`. To frame the definition, write `frame concern brakingConcern : BrakingConcern;` (modeling guidance: SysML allows it).
```

It is a warning because SysML accepts the model. If you do mean a separate concern, give it another name.

## Running in CI

In CI, install the release archive and run `sysmvp check` with `--format sarif` to upload SARIF to GitHub Code Scanning.

Keep one validation command authoritative for both local and CI use. A directory-level check is usually the right command for a multi-file model because it catches broken cross-file imports and relationships that an isolated file cannot resolve.
