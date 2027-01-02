# Spec interpretations: rules the OMG pilot does not check

Status: **approved** on 2026-12-20. Each rule below is executable evidence in
[`tests/snapshots/validation/spec_rules/`](../tests/snapshots/validation/spec_rules/); until SysMVP
implements a rule, its fixture is `BLOCKED` by a typed issue in
[`tests/snapshots/issues.toml`](../tests/snapshots/issues.toml), so the gap stays visible in
`cargo snapshot report`.

SysMVP is checked against the specification: SysML 2.0 (formal/26-03-02) and KerML 1.0
(formal/26-03-01), the versions pinned in [`specifications/`](../specifications/README.md). A
reading of both documents found 856 normative rules: OCL constraints, "must"/"shall" sentences and
grammar restrictions. 365 of them have a conforming and a violating model in the snapshot corpus;
the rest explain, permit, or are implicit relationships the tool completes. Rules stated outside
OCL are registered in
[`specifications/normative_statements.toml`](../specifications/normative_statements.toml) with
their clause, page and quotation.

For most rules the OMG pilot implementation (0.64.0) agrees with the text and serves as a second
opinion. For the 61 rules below it does not check anything, so each decision was taken from the
specification text and is recorded here. The example column shows a violation in one line: with an
**error** SysMVP rejects it, with a **warning** it flags it, and when **not checked** it stays
accepted.

## Policy

- **Error** when the specification says the model is invalid: an explicit `validate*` constraint,
  a grammar or lexical rule, or a "must/shall" sentence with a single reading that can be checked
  from declarations alone. Rules that depend on an expression's value or type raise the error only
  when it is determinable (a literal, a declared type, a statically evaluable expression);
  otherwise SysMVP stays silent rather than guess.
- **Warning** when the model is valid by the specification but is very likely a modelling mistake.
  SysML is open-world: a usage typed `Boat` may also be a `Vehicle` unless the types are disjoint,
  so a mismatch between non-disjoint types is a warning, not an error.
- Parity with the pilot is not a reason on its own: an explicit `validate` constraint is an error
  even where the pilot only warns.
- **The specification is the reference.** An OMG example, training model or Xpect test that
  contradicts it does not create an exception: the occurrence is recorded as a reviewed violation in
  `conformance/spec_rules.json`, with a conforming rewrite of the same intent validated in SysMVP
  and in the pilot.
- **Warning when the specification contradicts itself.** Where a prose "must" is broken by the
  normative model libraries (KerML.kerml, SysML.sysml, the Kernel and Systems Libraries) and no OCL
  constraint states it, the specification says two things. SysMVP flags the model but does not
  reject what the OMG does in its own normative model (K2-028, K3-007).
- **Not checked** when the sentence is an explanation or a permission rather than a prohibition,
  needs another language's parser, or describes an implicit relationship the tool completes itself.

### Conformance harness

`conformance/own_rules.json` exempts only warnings ("errors are never exempt"). An error the pilot
does not report counts as `FP_ERROR` unless `conformance/spec_rules.json` lists that exact
occurrence (suite, file, line, code): then it is reported as `SPEC`, a corpus model that violates
the specification. Each entry names the diagnostic code, the rule ID, a fixture and a conforming
rewrite, and each occurrence carries its review note. A listed occurrence that is no longer reported
fails the comparison, so the list cannot go stale.

## Summary

| Decision | Rules | SysMVP before: nothing | SysMVP before: warning |
|---|---:|---:|---:|
| Error | 50 | 36 | 14 |
| Warning | 4 | 3 | 1 |
| Not checked | 7 | 6 | 1 |

## Names and lexical rules

| Id | Rule | Example of a violation | Source | Decision | SysMVP before | Reason |
|---|---|---|---|---|---|---|
| [K1-004](../tests/snapshots/validation/spec_rules/k1_004.md) | A name may not contain a literal non-printable character (tab, newline, backspace). | `part def 'a⇥b';` (⇥ = literal tab) | KerML 1.0 7.2.2.2, p. 16: "The characters within the single quotes may not include non-printable characters (including backspace, tab and newline)." | **error** | nothing | Explicit lexical rule. |
| [S1-004](../tests/snapshots/validation/spec_rules/s1_004.md) | Same lexical rule, quoted SysML name with a literal tab. | `part def 'a⇥b';` (⇥ = literal tab) | SysML 2.0 7.3.1, p. 18: "The characters within the single quotes may not include non-printable characters (including backspace, tab and newline)." | **error** | nothing | Explicit lexical rule; same check as K1-004. |
| [S1-005](../tests/snapshots/validation/spec_rules/s1_005.md) | A quoted name may not be empty (`''`). | `part def '';` | SysML 2.0 7.3.1, p. 18: "An unrestricted name provides a way to represent a name that contains any character. It is represented as a non-empty sequence of characters surrounded by single quotes." | **error** | nothing | The lexical grammar defines it as a non-empty sequence. |
| [K1-021](../tests/snapshots/validation/spec_rules/k1_021.md) | A comment `locale` must follow the POSIX format `language[_territory][.codeset][@modifier]`. | `comment C locale "en US" /* text */` | KerML 1.0 8.3.2.3.4, p. 120: "The format shall be a POSIX locale conformant to ISO/IEC 15897, with the format [language[_territory][.codeset][@modifier]]." | **error** | nothing | "shall" is explicit and unambiguous; the validator does not weigh how important a rule is. Few models write `locale`, and the fix takes seconds. |

## Name distinguishability

| Id | Rule | Example of a violation | Source | Decision | SysMVP before | Reason |
|---|---|---|---|---|---|---|
| [K1-031](../tests/snapshots/validation/spec_rules/k1_031.md) | Two members of a namespace may not share a name or short name when their metaclasses conform. | `part def A; part def A;` | KerML 1.0 8.3.2.4.5, p. 131, `validateNamespaceDistinguishibility`: "All memberships of a Namespace must be distinguishable from each other." | **error** | warning (`duplicate_namespace_member`) | Error when the members' metaclasses conform, which is exactly what the `validate` OCL checks (two `part def A`). Only the prose catches a clash between non-conforming metaclasses (`part def A; part A;`); that case stays a warning. The pilot warns in both cases. The OMG corpus has none; the Xpect tests have 93 pilot warnings to review under `spec_rules`. |
| [K1-032](../tests/snapshots/validation/spec_rules/k1_032.md) | An alias may not reuse the name of another member. | `part def A; part def B; alias A for B;` | KerML 1.0 7.2.5.2, p. 23: "the set of names provided for any one member of a namespace must be disjoint from the set of names provided for any other member of the namespace." | **error** | nothing | Same rule as K1-031 for aliases: error when the alias and the other member have conforming metaclasses, warning otherwise. |
| [K1-033](../tests/snapshots/validation/spec_rules/k1_033.md) | A short name may not reuse another member's name or short name. | `part def <x> A; part def x;` | KerML 1.0 7.2.5.2, p. 23: "(short names) the set of names provided for any one member of a namespace must be disjoint from the set of names provided for any other member of the namespace." | **error** | warning (`duplicate_namespace_member`) | Same rule as K1-031 for short names: error when the metaclasses conform, warning otherwise. |
| [K2-002](../tests/snapshots/validation/spec_rules/k2_002.md) | Members inherited from different supertypes must have distinct names, also from owned members. | `part def A { part x; } part def C { part x; } part def B :> A, C;` | KerML 1.0 7.3.2.1, p. 26: "The member names of all inherited memberships must be distinct from each other and from the member names of all owned memberships." | **error** | nothing | Same rule as K1-031 for inherited members: error when the metaclasses conform (two inherited `part x`), warning otherwise. |
| [S2-006](../tests/snapshots/validation/spec_rules/s2_006.md) | A definition inheriting same-named features from two definitions, without redefining them, is invalid. | `part def A { part x; } part def B { part x; } part def C :> A, B;` | SysML 2.0 7.6.1, p. 32: "All inherited features must have names that are distinct from each other and any owned features of the specializing definition." | **error** | nothing | Same as K2-002 (SysML wording). |
| [A1-018](../tests/snapshots/validation/spec_rules/a1_018.md) | When `connect` names the association ends, each end name must appear exactly once. | `connection m : M connect (e1 ::> p, e1 ::> q);` | KerML 1.0 7.4.6.2, p. 48: "In this case, the name of each association end must appear exactly once in the list of connector end declarations." | **error** | warning (`duplicate_namespace_member`) | "must appear exactly once" is explicit and has no other reading; a repeated end name leaves an end unbound. |

## Composite features inside attributes and enumerations

The pilot is silent on S2-011, S3-001, S3-002, S3-004, S3-005 and S3-028 because it already follows
the SysML 2.1 beta: issue SYSML21-19, implemented in
[commit 87e395e](https://github.com/Systems-Modeling/SysML-v2-Pilot-Implementation/commit/87e395e),
makes these features referential instead of rejecting them. SysMVP checks SysML 2.0, where they are
errors. Writing `ref item` or `ref part` is valid in both versions.

| Id | Rule | Example of a violation | Source | Decision | SysMVP before | Reason |
|---|---|---|---|---|---|---|
| [S2-011](../tests/snapshots/validation/spec_rules/s2_011.md) | A composite usage must be featured by an occurrence; a composite `part` in an `attribute def` is invalid. | `attribute def A { part p; }` | SysML 2.0 7.6.3, p. 42: "A composite usage must be featured by an occurrence (such as an item, part or action; see 7.9 and following)." | **error** | nothing | Same check as S3-001/S3-002. |
| [S3-001](../tests/snapshots/validation/spec_rules/s3_001.md) | All features of an attribute definition must be non-composite. | `attribute def SensorRecord { part sensor : Sensor; }` | SysML 2.0 8.3.7.2, p. 278, `validateAttributeDefinitionFeatures`: "All features of an AttributeDefinition must be non-composite." | **error** | nothing | Explicit `validate` OCL. The OMG training 21 messages (`item picture` in `attribute def Show`) and three geometry CSG attributes (`item :>> elements`) violate it; they are recorded as reviewed violations in `conformance/spec_rules.json`. Conforming rewrite: mark the item `ref`. |
| [S3-002](../tests/snapshots/validation/spec_rules/s3_002.md) | All features of an attribute usage must be non-composite. | `attribute rec : Rec { part sensor : Sensor; }` | SysML 2.0 8.3.7.3, p. 279, `validateAttributeUsageFeatures`: "All features of an AttributeUsage must be non-composite." | **error** | nothing | Explicit `validate` OCL. |
| [S3-004](../tests/snapshots/validation/spec_rules/s3_004.md) | Nested features of an attribute usage must be referential. | `attribute rec : Rec { item mat : Material; }` | SysML 2.0 7.7.1, p. 45: "An attribute usage is always referential and any nested features of an attribute definition or usage must also be referential" | **error** | nothing | Prose of the S3-001/S3-002 rule; one diagnostic code. |
| [S3-005](../tests/snapshots/validation/spec_rules/s3_005.md) | Every usage in the body of an attribute definition shall be referential. | `attribute def Rec { item mat : Material; }` | SysML 2.0 7.7.2, p. 46: "In general, any kind of usage may be declared in the body of an attribute definition or attribute usage, but all such usages shall be referential." | **error** | nothing | Prose of the same rule; one diagnostic code. The OMG training 21 messages (`item picture` in `attribute def Show`) and three geometry CSG attributes (`item :>> elements`) violate it; they are recorded as reviewed violations in `conformance/spec_rules.json`. Conforming rewrite: mark the item `ref`. |
| [S3-028](../tests/snapshots/validation/spec_rules/s3_028.md) | Nested usages of an enumeration usage must be referential. | `enum c : Color { item mat : Material; }` | SysML 2.0 7.8.2, p. 49: "all the nested usages of an enumeration usage must also be referential." | **error** | nothing | An enumeration usage is an attribute usage; same rule. |

## What may type a usage

| Id | Rule | Example of a violation | Source | Decision | SysMVP before | Reason |
|---|---|---|---|---|---|---|
| [S3-062](../tests/snapshots/validation/spec_rules/s3_062.md) | An item usage may only be defined by item definitions (or KerML structures), not by a plain occurrence def. | `occurrence def Occ; item i : Occ;` | SysML 2.0 7.10.2, p. 57: "An item usage must only be defined by item definitions (of any kind) or KerML structures" | **error** | nothing | "must only be defined by item definitions" is explicit. |
| [S3-066](../tests/snapshots/validation/spec_rules/s3_066.md) | A part usage may only be defined by item/part definitions (or structures), not by a plain occurrence def. | `occurrence def Occ; part p : Occ;` | SysML 2.0 7.11.2, p. 60: "a part usage must only be defined by item definitions (including part definitions) or KerML structures" | **error** | nothing | Same rule for part usages. |
| S3-067 | At least one definition of a part usage must be a part definition. | `item def Itm; part p : Itm;` | SysML 2.0 8.3.11.3, p. 290: "At least one of the itemDefinitions of the PartUsage must be a PartDefinition." | not checked | nothing | The OCL (`partDefinition->notEmpty()`) is always satisfied: every part usage subsets `Parts::parts`, so `Part` is one of its definitions implicitly. The 7.11.2 note says so: "every part usage is always directly or indirectly defined by at least one part definition, implicitly if not explicitly, in addition to any other item definitions" (p. 61). `part p : Itm;` is valid; the pilot accepts it for the same reason. |
| [K3-003](../tests/snapshots/validation/spec_rules/k3_003.md) | If any type of a feature is a structure, all its types must be structures. | `part def S; attribute def D; ref x : S, D;` | KerML 1.0 7.4.4, p. 42: "If any of the types of a feature are structures, then all of them must be." | **error** | nothing | "all of them must be" is explicit; mixing a part def and an attribute def is contradictory (structures and data types are disjoint). |
| [S7-004](../tests/snapshots/validation/spec_rules/s7_004.md) | The subject of a viewpoint definition or usage must be a view. | `viewpoint def VP { subject s : Pd; }` (Pd is a part def) | SysML 2.0 7.26.3, p. 153: "The subject of a viewpoint definition or usage must be a view." | **warning** | nothing | Valid by construction, likely a mistake. The subject of a viewpoint redefines `ViewpointCheck::subj : View` (Views library; "the subject parameter ... will redefine the subject parameter of any requirement definitions or usages that it specializes", 7.21.2, p. 134), so `subject s : Pd` is a view that is also a `Pd`. The rule holds, but a non-view type on the subject is almost always an error of intent: `viewpoint_subject_not_view`. |

## Control nodes and successions

| Id | Rule | Example of a violation | Source | Decision | SysMVP before | Reason |
|---|---|---|---|---|---|---|
| [S4-020](../tests/snapshots/validation/spec_rules/s4_020.md) | Every succession into a control node must have target multiplicity 1..1. | `fork f; succession s1 first a1 then [2] f;` | SysML 2.0 8.3.17.6, p. 317, `validateControlNodeIncomingSuccessions`: "All incoming Successions to a ControlNode must have a target multiplicity of 1..1." | **error** | warning (`control_node_incoming_multiplicity`) | Explicit `validate` OCL; error only when the end multiplicity is declared. |
| [S4-022](../tests/snapshots/validation/spec_rules/s4_022.md) | Every succession out of a control node must have source multiplicity 1..1. | `fork f; succession s1 first [2] f then a1;` | SysML 2.0 8.3.17.6, p. 317, `validateControlNodeOutgoingSuccessions`: "All outgoing Successions from a ControlNode must have a source multiplicity of 1..1." | **error** | warning (`control_node_outgoing_multiplicity`) | Explicit `validate` OCL; error only when the end multiplicity is declared. |
| [S4-026](../tests/snapshots/validation/spec_rules/s4_026.md) | A decision node has at most one incoming succession. | `decide n; first a1 then n; first a2 then n;` | SysML 2.0 8.3.17.7, p. 318, `validateDecisionNodeIncomingSuccessions`: "A DecisionNode may have at most one incoming Succession." | **error** | warning (`decision_node_multiple_incoming`) | Explicit `validate` OCL. |
| [S4-027](../tests/snapshots/validation/spec_rules/s4_027.md) | Every succession out of a decision node must have target multiplicity 0..1. | `decide d; succession s1 first d then [1] a1;` | SysML 2.0 8.3.17.7, p. 318, `validateDecisionNodeOutgoingSuccessions`: "All outgoing Successions from a DecisionNode must have a target multiplicity of 0..1." | **error** | warning (`decision_node_outgoing_multiplicity`) | The description has a single reading. The OCL omits `.multiplicity` after `connectorEnd->at(2)`, which its sibling `validateControlNodeIncomingSuccessions` has: a typo, not a second meaning. Error only when the end multiplicity is declared. |
| [S4-029](../tests/snapshots/validation/spec_rules/s4_029.md) | A fork node has at most one incoming succession. | `fork n; first a1 then n; first a2 then n;` | SysML 2.0 8.3.17.8, p. 319, `validateForkNodeIncomingSuccessions`: "A ForkNode may have at most one incoming Succession." | **error** | warning (`fork_node_multiple_incoming`) | Explicit `validate` OCL. |
| [S4-039](../tests/snapshots/validation/spec_rules/s4_039.md) | A join node has at most one outgoing succession. | `join n; first n then x; first n then y;` | SysML 2.0 8.3.17.11, p. 322, `validateJoinNodeOutgoingSuccessions`: "A JoinNode may have at most one outgoing Succession." | **error** | warning (`join_node_multiple_outgoing`) | Explicit `validate` OCL. |
| [S4-042](../tests/snapshots/validation/spec_rules/s4_042.md) | Every succession into a merge node must have source multiplicity 0..1. | `merge m; succession s1 first [1] a1 then m;` | SysML 2.0 8.3.17.13, p. 324, `validateMergeNodeIncomingSuccessions`: "All incoming Successions to a MergeNode must have a source multiplicity of 0..1." | **error** | warning (`merge_node_incoming_multiplicity`) | Same typo as S4-027 (`connectorEnd->at(1)` without `.multiplicity`); the description has a single reading. Error only when the end multiplicity is declared. |
| [S4-043](../tests/snapshots/validation/spec_rules/s4_043.md) | A merge node has at most one outgoing succession. | `merge n; first n then x; first n then y;` | SysML 2.0 8.3.17.13, p. 324, `validateMergeNodeOutgoingSuccessions`: "A MergeNode may have at most one outgoing Succession." | **error** | warning (`merge_node_multiple_outgoing`) | Explicit `validate` OCL. |
| [S4-057](../tests/snapshots/validation/spec_rules/s4_057.md) | Every succession into a join node must have source multiplicity 1..1. | `join j; succession s1 first [0..1] a1 then j;` | SysML 2.0 8.4.13.4, p. 424, `validateJoinNodeIncomingSuccessions`: "validateJoinNodeIncomingSuccessions constraint requires that all incoming Successions to a JoinNode have source multiplicity 1..1." | **error** | nothing | `validateJoinNodeIncomingSuccessions` (8.4.13.4); error only when the multiplicity is declared. |
| [S4-058](../tests/snapshots/validation/spec_rules/s4_058.md) | Every succession out of a fork node must have target multiplicity 1..1. | `fork f; succession s1 first f then [2] a1;` | SysML 2.0 8.4.13.4, p. 425, `validateForkNodeOutgoingSuccessions`: "validateForkNodeOutgoingSuccessions requires that all outgoing Successions from a ForkNode have target multiplicity 1..1." | **error** | nothing | `validateForkNodeOutgoingSuccessions` (8.4.13.4); error only when the multiplicity is declared. |
| [S4-074](../tests/snapshots/validation/spec_rules/s4_074.md) | The source of a succession must be an occurrence usage (not, e.g., an attribute). | `attribute x : Integer; first x then a1;` | SysML 2.0 7.17.5, p. 103: "The source of a succession must be an occurrence usage." | **error** | warning (`succession_endpoint_invalid`) | Explicit; a succession between attributes has no meaning. Today's warning also fires on the valid twin and must be fixed with the upgrade. |
| [S4-095](../tests/snapshots/validation/spec_rules/s4_095.md) | A control node body may contain only annotating elements. | `fork f { action x; }` | SysML 2.0 7.17.3, p. 101: "A control node declaration can have a body, but only containing annotating elements related to it via annotation relationships" | **error** | nothing | Normative prose with a single reading. The grammar (`ActionBody`) is looser, but the neighboring sentence of the same paragraph ("the ref keyword is never used in a control node declaration") also restricts what the grammar (`RefPrefix`) allows, and the pilot already rejects that one. A control node has no behavior of its own, so a nested action has no meaning. Parameters (`in a; out b;`) are members too, so they are an error. The OMG's own ControlNodeTest (examples and Xpect) declares them in a fork body; it is recorded as a reviewed violation in `conformance/spec_rules.json`. Conforming rewrite: flow the item straight from producer to consumers and keep the fork for control only. |

## Boolean results

| Id | Rule | Example of a violation | Source | Decision | SysMVP before | Reason |
|---|---|---|---|---|---|---|
| [K3-009](../tests/snapshots/validation/spec_rules/k3_009.md) | A declared result parameter of a predicate must be Boolean with multiplicity 1..1. | `constraint def K { in x : Integer; return r : Integer; }` | KerML 1.0 7.4.8.4, p. 56: "However, if a result parameter is declared, then it must have type Boolean from the ScalarValues library model (see 9.3.2 ) and multiplicity 1..1 (see 7.4.12 )." | **error** | nothing | "must have type Boolean"; the declared type is checkable without inference. |
| [K3-010](../tests/snapshots/validation/spec_rules/k3_010.md) | The result expression of a predicate must be Boolean. | `constraint def K { in x : Integer; x + 1 }` | KerML 1.0 7.4.8.4, p. 56: "If a result expression is included, then it must have a Boolean result." | **error** | nothing | Error only when the type is determinable (literal or declared type). |
| [K3-011](../tests/snapshots/validation/spec_rules/k3_011.md) | The body of a `collect` expression must have exactly one input parameter. | `attribute v = (1, 2).{ in x : Integer; in y : Integer; x + 1 };` | KerML 1.0 7.4.9.3, p. 60: "The expression body must have a single input parameter." | **error** | nothing | Structural rule. |
| [K3-012](../tests/snapshots/validation/spec_rules/k3_012.md) | The body of a `select` expression must have one input parameter and a Boolean result. | `attribute v = (1, 2).?{ in x : Integer; x + 1 };` | KerML 1.0 7.4.9.3, p. 61: "The expression body must have a single input parameter and a Boolean result." | **error** | nothing | Error only when the result type is determinable. |
| [S5-021](../tests/snapshots/validation/spec_rules/s5_021.md) | A transition guard must be a Boolean expression with multiplicity 1..1. | `transition t first a if 1 then b;` | SysML 2.0 8.3.18.8, p. 340, `validateTransitionFeatureMembershipGuardExpression`: "If the kind of a TransitionUsage is guard, then its transitionFeature must be a kind of Expression whose result is a Boolean value." | **error** | warning (`transition_guard_non_boolean`) | Explicit `validate` OCL; SysMVP only warns today. |
| [S6-017](../tests/snapshots/validation/spec_rules/s6_017.md) | The result expression of a constraint definition or usage must be Boolean. | `constraint def Pos { in x : Integer; x + 1 }` | SysML 2.0 7.20.2, p. 128: "For a constraint definition or usage, the result expression must be Boolean valued." | **error** | nothing | "must be Boolean valued"; error only when the type is determinable. |
| [S6-018](../tests/snapshots/validation/spec_rules/s6_018.md) | The result parameter of a constraint definition must be Boolean (or a specialization). | `constraint def Pos { return : Integer; }` | SysML 2.0 8.4.16.1, p. 445: "However, the result parameter of BooleanEvaluation has type ScalarValues::Boolean, so the result of a ConstraintDefinition must also have type Boolean (or a specialization of it)" | **error** | nothing | Declared type, checkable without inference. |

## Multiplicity, subsetting and redefinition

| Id | Rule | Example of a violation | Source | Decision | SysMVP before | Reason |
|---|---|---|---|---|---|---|
| [S2-005](../tests/snapshots/validation/spec_rules/s2_005.md) | The lower bound of a multiplicity must be finite (`*` is not allowed). | `part wheels : Wheel[*..3];` | SysML 2.0 7.6.1, p. 32: "The lower bound must be finite, but the upper bound may also have the infinite value *." | **error** | nothing | "The lower bound must be finite". |
| [K2-028](../tests/snapshots/validation/spec_rules/k2_028.md) | If the subsetted feature is ordered, the subsetting feature must be ordered too. | `attribute a [*] ordered : Integer; attribute b [*] :> a;` | KerML 1.0 7.3.4.4, p. 36: "If a subsetted feature is ordered, then the subsetting feature must also be ordered." | **warning** | nothing | The specification contradicts itself: the normative libraries break this sentence 65 times (KerML.kerml, SysML.sysml, Links, Objects, the connection libraries; e.g. `ownedFlow [0..*] subsets ownedConnection` in SysML.sysml), and the OCL states `validateSubsettingUniquenessConformance` but no ordered counterpart. Ten OMG validation models (`frontWheel_1 subsets frontWheel`) break it too. Flagged, not rejected. |
| [K2-030](../tests/snapshots/validation/spec_rules/k2_030.md) | A feature can be redefined only once for a given featuring type. | `part def B :> A { part y :>> x; part z :>> x; }` | KerML 1.0 7.3.4.5, p. 36: "A feature can only be redefined once for any featuring type." | **error** | nothing | Two redefinitions of the same feature in one owner have no valid reading. |
| [K3-005](../tests/snapshots/validation/spec_rules/k3_005.md) | Each owned parameter of a specialized behavior must redefine, in order, the parameter at the same position of the general one. | `action def A { in a1; in a2; } action def B :> A { in b2 :>> a2; in b1 :>> a1; }` | KerML 1.0 7.4.7.2, p. 52: "If a behavior has owned subclassifications whose superclassifiers are behaviors, then each of the owned parameters of the subclassifier behavior must, in order, redefine the parameter at the same position of each of t..." | **error** | nothing | Only an explicit redefinition out of position violates it: without one, KerML 7.4.7.2 adds the implicit positional redefinition (`in y;` after `in x` is fine; the pilot accepts it). The explicit case has a single reading. The mapping's original pair (`in y : Integer;`) was not a violation; the example is the corrected one. |
| [K3-007](../tests/snapshots/validation/spec_rules/k3_007.md) | With several general behaviors, every parameter of each must be redefined. | `action def A { in a1; in a2; } action def B { in b1; } action def C :> A, B { in c1; }` (a2 is never redefined) | KerML 1.0 7.4.7.2, p. 52: "If there is more than one superclassifier behavior, then every parameter from every superclassifier must be redefined by an owned parameter of the subclassifier." | **warning** | nothing | The specification contradicts itself: the normative Systems Library breaks this sentence four times (`SendAction :> Action, SendPerformance` leaves `sender` and `receiver` unredefined; also `AcceptMessageAction`, `DecisionTransitionAction`, `Flow`), and `checkFeatureParameterRedefinition` only constrains owned parameters. With one general behavior, fewer parameters are allowed (the rest is inherited). Flagged, not rejected. |
| K3-008 | A function specializing functions must redefine their result parameters. | `calc def F1 { return r : Integer; } calc def F2 :> F1 { return s : Integer; }` (valid: s implicitly redefines r) | KerML 1.0 7.4.8.2, p. 54: "If some of the superclassifier behaviors are functions, then the result parameter of the subclassifier function must redefine the result parameters of the superclassifier functions." | not checked | nothing | The implicit redefinition of the result always satisfies it; redefining another parameter instead is already the direction-mismatch error both tools report. |
| [S4-071](../tests/snapshots/validation/spec_rules/s4_071.md) | Owned parameters of a specialized action definition must redefine, in order, the general parameters. | `action def A { in a1; in a2; } action def B :> A { in b1 :>> a2; }` | SysML 2.0 7.17.2, p. 100: "If an action definition has superclassification relationships (implicit or explicit) with other action definitions (or KerML behaviors), then each of the owned parameters of the specialized action definition must rede..." | **error** | nothing | Same rule as K3-005 in SysML; only an explicit out-of-position redefinition violates it. |

## Connectors, flows and satisfy

| Id | Rule | Example of a violation | Source | Decision | SysMVP before | Reason |
|---|---|---|---|---|---|---|
| [A1-014](../tests/snapshots/validation/spec_rules/a1_014.md) | A binding may not connect a feature typed by data types with one typed by classes. | `attribute rpm : Real; part sensor : SensorRPM; bind rpm = sensor;` | KerML 1.0 7.4.6.1, p. 47: "Since the interpretations of data types are disjoint from those of classes, this means that a feature typed by data types can only be bound to another feature typed by data types." | **error** | nothing | Error only when one side is typed by data types and the other by classes: KerML makes them disjoint, so the binding can never hold and there is no false positive. Other type mismatches in a binding stay warnings, as in the pilot, because the types may share subtypes. Typical cause: `bind rpm = sensor;` instead of `bind rpm = sensor.leitura;`. |
| [A1-019](../tests/snapshots/validation/spec_rules/a1_019.md) | Named ends in `connect` must follow the order the association declares them. | `interface d : Duto connect destino ::> tanque.entrada to fonte ::> bomba.saida;` (Duto declares fonte, then destino) | KerML 1.0 7.4.6.2, p. 49: "However, since the connector ends are always declared in order from source to target in this notation, the association end names given must match those from the type in the order they are declared for that type." | **error** | nothing | "must match those from the type in the order they are declared" has a single reading: in the binary form the position decides the end, so out-of-order names contradict it and mislead the reader about direction. The diagnostic should point to the n-ary form, `connect (destino ::> x, fonte ::> y)`, where names may come in any order. Without names there is nothing to check. |
| A1-059 | Each related feature of a connector must have the connector's featuring types. | `part def U { part z : A; } part def T { part y : A; connection c connect y to U::z; }` | KerML 1.0 8.3.4.5.3, p. 187, `checkConnectorTypeFeaturing`: "Each relatedFeature of a Connector must have each featuringType of the Connector as a direct or indirect featuringType (where a Feature with no featuringType is treated as if the Classifier Base::Anything was its feat..." | not checked | nothing | Already covered: the only way to violate it in SysML text, an end reached by qualified name from an unrelated context (`connect y to U::z`), is an error in both tools (pilot: "Must be an accessible feature"; SysMVP: `connector_end_not_accessible`). The mapping's pair connected to a package-level part, which is valid: a feature with no featuring type counts as featured by `Base::Anything`, so it is reachable from any context. |
| [A3-008](../tests/snapshots/validation/spec_rules/a3_008.md) | The usages a flow connects (its ends, what precedes the last dot) must be occurrences. | `part a { out attribute est : Estado; } flow from a.est.temp to b.temp;` (the end would be a.est, an attribute) | SysML 2.0 7.16.1, p. 80: "It represents the performance of a transfer, as classified by its flow definition, between the values of the interacting usages, which must be occurrences." | **error** | nothing | The flow ends reference the owners (`a.p` in `a.p.temp`) and are typed `Occurrence` by the library; `temp` is only the source output and may be anything, attribute values included. So flows of attributes through ports stay valid (pilot accepts; the OMG corpus only flows from actions and ports). An end that is an attribute can never hold. The diagnostic should suggest flowing the whole structure (`flow from a.est to b.est`) or exposing the field on a port. |
| [B1-027](../tests/snapshots/validation/spec_rules/b1_027.md) | The satisfying feature must conform to the requirement's subject type. | `part def Veiculo; part def Barco; requirement def R { subject v : Veiculo; } requirement r1 : R; part b : Barco; satisfy r1 by b;` | SysML 2.0 7.21.1, p. 129: "A requirement usage can only be satisfied by an entity that conforms to the definition of its subject." | warning | warning (`satisfy_subject_type_mismatch`) | No constraint; the mechanism is binding type conformance, which the pilot only warns about. SysMVP already warns. |
| [B1-034](../tests/snapshots/validation/spec_rules/b1_034.md) | `satisfy r;` without `by` is allowed only inside a definition or usage; at package level it is an error. | `package P { requirement r1; satisfy r1; }   // ok: part def Carro { satisfy r1; }` | SysML 2.0 7.21.4, p. 136: "A satisfy requirement usage can be declared without an explicit satisfying feature if it is nested in definition or usage." | **error** | nothing | "Can be declared without an explicit satisfying feature if it is nested in a definition or usage" (7.21.4) states the condition for the shorthand. 8.4.17.3 gives meaning only to the nested case: the subject is bound to Base::things::that, the containing instance. A package has no containing instance, so the implicit binding would assert that everything satisfies the requirement. OMG corpus: 4 uses, all nested. Diagnostic should suggest `satisfy r by x;` or moving the satisfy into the definition that satisfies it. |

### The type of a port at an interface end

```sysml
interface def FuelLink { end port tank : FuelPort; end port engine : ~FuelPort; }
interface link : FuelLink connect tank.oil to engine.inlet;     // tank.oil : OilPort
```

An end of `link` redefines the end of `FuelLink` at its position and reference-subsets the port it
names (SysML 2.0 8.4.10.2), so it has the types of both. No constraint compares the two types, and
two port definitions are not disjoint by default, so a port may have both.

Decision (2026-12-27), `port_type_mismatch`, only when no type of one side specializes a type of
the other:

- an **error** when the two port definitions declare a feature of the same name. The end inherits
  both, and `validateNamespaceDistinguishibility` (KerML 1.0 8.3.2.4.5) forbids two memberships
  that cannot be told apart. The pilot warns about the duplicate name;
- a **warning** otherwise. The model is valid, but the flows of the interface name items the port
  does not have.

An end that is a port of the right type with its items the other way round keeps its warning,
`interface_end_direction_reversed`, whether the ends are named or only listed. Fixture:
[interface_end_ports](../tests/snapshots/conformance/interface_end_ports.md).

### The direction of a flow

```sysml
port def FuelPort { out item supply : Fuel; }
part tank { port p : FuelPort; }
part engine { port q : ~FuelPort; }
flow engine.q.supply to tank.p.supply;     // leaves an `in`, arrives at an `out`
```

SysML 2.0 describes a streaming flow by "the source output feature" and "the target input feature"
(7.16.1, p. 81), and says that a transfer "can occur from the out features of one port usage to the
matching in features of connected port usages" (7.12.1, p. 61). No constraint requires it.
`validateRedefinitionDirectionConformance` does not either: the feature of a flow end gets the
direction of the feature it redefines, whichever that is (8.2.2.16, note 1, p. 179), and
`Transfers::Transfer::source::sourceOutput` has none. The pilot accepts the flow.

Decision (2026-12-29): a **warning**, `flow_end_direction_reversed`, once per flow. Directions are
read from the port or action that has the feature, so `~` reverses them. Not reported:

- a feature without a direction, or `inout`, and a flow between whole ports;
- the outer end of a flow between a part or action and something inside it. A direction says how a
  feature looks from outside, so from inside the `in` features are what there is to take from;
- a flow between a part and an action that is not inside it, because the part may perform that
  action;
- a port nested in a conjugated port. 7.12.3 reverses the directed features of the port definition
  and says nothing about those of its nested ports, while the OMG Arrowhead example relies on their
  being reversed too;
- a flow with one wrong end whose connection already has `flow_direction_incompatible` or
  `interface_end_direction_reversed`, or whose items already have `flow_item_type_incompatible`.

Fixture: [flow_directions](../tests/snapshots/conformance/flow_directions.md).

## Variations, enumerations, views and metadata

| Id | Rule | Example of a violation | Source | Decision | SysMVP before | Reason |
|---|---|---|---|---|---|---|
| [S2-018](../tests/snapshots/validation/spec_rules/s2_018.md) | A variation definition or usage may own only variant usages: a nested definition or an alias inside it is an error. Annotations (doc, comment, metadata) remain allowed. | `variation part def V { part def N; variant part a; }   // error: N is not a variant. Fine: variation part def V { doc /* options */ variant part a; }` | SysML 2.0 8.3.6.2, p. 262: "In this case, all of its members must be variant Usages, related to the Definition by VariantMembership Relationships." | **error** | nothing | Three clauses agree: the isVariation description ("all the memberships of the Definition must be VariantMemberships"), 8.4.2.3 p. 402 ("all the ownedMembers ... be variant Usages") and 7.6 ("All usages declared within the body of a variation ... are declared as variant usages"). The OCL listed in 8.3.6.2 (validateDefinitionVariationOwnedFeatureMembership) only covers usages, which both tools already flag; nested definitions and aliases fall outside it. Annotations are exempt because they describe the variation itself rather than add model content; a literal reading would forbid even `doc`, which no clause motivates. OMG corpus: 61 top-level members of variations, all variants. |
| [S3-030](../tests/snapshots/validation/spec_rules/s3_030.md) | Enumerated values bound to expressions must have distinct results: an error when two results can be evaluated statically and are equal. | `enum def Level :> Integer { enum low = 1; enum high = 1; }` | SysML 2.0 7.8.1, p. 47: "In this case, the results of all the expressions must be distinct (typically they will just be literals)." | **error** | nothing | "Must" with a single reading, repeated in 8.3.x (enumeratedValue: "EnumerationUsages ... that have distinct, fixed values"). The check fires only when both expressions evaluate statically (literals, constant arithmetic, quantities with comparable units); when they cannot be evaluated, nothing is reported, so there are no false errors. |
| [S7-013](../tests/snapshots/validation/spec_rules/s7_013.md) | `render x;` must reference a rendering usage; referencing anything else is an error. | `part p; view def VD { render p; }   // error. Fine: view def VD { render Views::asTreeDiagram; }` | SysML 2.0 8.3.26.10, p. 390: "The referencedRendering of a ViewRenderingMembership is the the featureTarget of the referencedFeature of the ownedReferenceSubsetting (which must be a RenderingUsage) of the ownedRendering, if there is one, and, othe..." | **error** | warning (`view_rendering_invalid_target`) | "Must" with a single reading, repeated in 7.26.3 p. 152 ("the keyword render may be followed by just a qualified name or feature chain identifying a rendering usage"). The OCL derivation returning null does not make it optional: /referencedRendering : RenderingUsage has the default multiplicity [1], so a null result also violates the metamodel. SysMVP already reports `view_rendering_invalid_target` as a warning; only the severity changes. |
| [S7-031](../tests/snapshots/validation/spec_rules/s7_031.md) | A metadata usage must bind every required feature of its definition (lower multiplicity >= 1 and no default value); leaving one unbound is an error. | `metadata def MD { attribute approved : Boolean; } metadata m : MD about X;   // error. Fine: @Risk { technicalRisk = medium; } (other features are [0..1])` | SysML 2.0 7.27.1, p. 157: "If the definition does have features, then the metadata usage must provide value bindings for all of them, specifying metadata for the annotated element." | **error** | nothing | "Must provide value bindings for all of them" (7.27.1; KerML 7.4.13 says the same). Taken literally it would reject the spec's own Annex A, which binds only some optional features of @Risk and @StatusInfo (all [0..1]). The reading that fits both texts and the examples: optional features ([0..1], [0..*]) and features with a default value in the definition may be omitted; a required feature without default leaves the metadata with no value where multiplicity demands one, so it is an error. |
| S7-042 | A `#Name` prefix keyword carries only the typing; a body is a syntax error. | `#MD { a = true; } part def Y;` | SysML 2.0 8.2.2.27, p. 192: "PrefixMetadataUsage : MetadataUsage = ownedRelationship += OwnedFeatureTyping" | not checked | warning (`unsupported_package_member`) | The example is valid text. `PrefixMetadataUsage` has no body, but `#MD { a = true; }` also matches `ExtendedUsage` (8.2.2.6 and 8.2.2.27: `UnextendedUsagePrefix UsageExtensionKeyword+ Usage`, every part of the prefix and the name optional), a member of `NonOccurrenceUsageElement`: an anonymous usage tagged `#MD` with a body of its own, followed by a separate `part def Y`. The pilot accepts it. The note restricting `UsageExtensionKeyword` to `SemanticMetadata` belongs to the graphical notation (8.2.3), not to the text. SysMVP does not model this usage yet, hence its warning. |

### The values of a variant that names another usage

```sysml
part heavy : Motor { :>> mass = 9; }
part def Drill { variation part motor : Motor { variant heavy; } }
part drill : Drill { part :>> motor = motor::heavy; }
```

`variant heavy;` declares a variant that reference-subsets `heavy` (SysML 2.0 7.6.7, p. 43), so it has
no default multiplicity: 7.6.3 gives `1..1` only to a usage without a subsetting. The binding does
decide it. Both sides of a binding have the same values (KerML 1.0 7.4.6.1), and `drill.motor` has
exactly one. Decision (2026-12-28): what a feature with one value is bound to is read as one value,
so `drill.motor.mass` is 9. A variation that declares another multiplicity (`motors : Motor[2]`) is
still not decided. Fixture:
[value_through_variant_of_usage](../tests/snapshots/resolution/value_through_variant_of_usage.md).

### What the body of an include says

```sysml
use case checkTyres { subject vehicle : Vehicle; actor driver : Person; }
use case prepareTrip {
    subject vehicle : Vehicle;
    actor driver : Person;
    include checkTyres {
        subject vehicle;
        actor :>> driver = prepareTrip::driver;
    }
}
```

`include checkTyres { ... }` is an IncludeUseCaseUsage that reference-subsets `checkTyres` (SysML
2.0 8.3.25.2), so its body is that of any use case usage and every rule applies to it. Until
0.15.1 SysMVP recorded only the name after `include` and dropped the body without a word.

Decisions (2027-01-01):

- **A name that nothing declares** (`actor :>> driveraa`) is the usual **error**,
  `unresolved_reference`. Fixture: [include_body](../tests/snapshots/conformance/include_body.md).
- **An actor and no subject** is a **warning**, `subject_member_not_first`. The spec contradicts
  itself: `validateCaseUsageSubjectParameterPosition` (8.3.22.3) wants the subject first in every case
  usage, and the example of 7.25.3 (p. 148) includes `'enter vehicle'` with an actor only. The same
  position in any other requirement or case, `include use case i : U { actor ...; }` too, has no such
  example and stays an error. Fixture:
  [include_without_subject](../tests/snapshots/conformance/include_without_subject.md).
- **A subject of an unrelated type** is a **warning**, `include_subject_type_mismatch`. "The subject
  of the included use case is the same as the subject of the containing use case, so the subject
  parameter of the included use case must have a definition that is compatible" (7.25.1, p. 145), which
  no constraint states. We read compatible as: one type specializes the other. 7.25.3 binds the
  subject only "by default", so a subject with a value is judged by the type of the value. Fixture:
  [include_subject_type](../tests/snapshots/conformance/include_subject_type.md).
- **An actor bound to a value of an unrelated type** (`actor :>> vehicle = prepareTrip::driver`) is a
  **warning**, `reference_value_type_mismatch` (2027-01-02). The actors of the included use case "may
  be bound to corresponding actor parameters" (7.25.1) and "should be explicitly bound to appropriate
  actors" (7.25.3, p. 148), which no constraint states, and nothing stops one thing from being a
  `Vehicle` and a `Driver`. Only types of which neither specializes the other are reported, so an
  actor `Car` bound to a `Vehicle` is not. An actor without a type, a value without one, and a value
  that also has the type expected are not reported either. The rule holds for every actor: of a use
  case, of any other case and of a requirement. A data type (`= 3`) is an **error**: a part and a
  data value share no instance (KerML 1.0 7.4.6.1). Fixture:
  [actor_value_type](../tests/snapshots/conformance/actor_value_type.md).

Two more warnings came from the same model and hold for any usage. Both models are valid, and the
pilot accepts them:

- `redefines_enclosing_feature`: in `include checkTyres { actor :>> driver; }`, when `checkTyres` has
  no `driver`, the name is looked up outside (KerML 1.0 8.2.3.5) and the actor redefines the `driver`
  of `prepareTrip`. Only a simple name is reported. Not reported: a feature of a package, which the
  OMG interaction examples redefine on purpose; a variant that redefines a feature of its variation,
  which it has by implicit specialization (SysML 2.0 7.6.7); a snapshot or timeslice; a usage
  without a type. Fixture:
  [redefines_enclosing_feature](../tests/snapshots/conformance/redefines_enclosing_feature.md).
- `feature_value_is_itself`: in `actor :>> driver = driver;` the name of the value is looked up in the
  include first, where `driver` is the actor itself. Fixture:
  [feature_value_is_itself](../tests/snapshots/conformance/feature_value_is_itself.md).

In a General View an include that names a use case is still the `«include»` arrow to it, not a box.

### Names in the value and the body of every usage

`include` was not alone. A usage takes a value and a body whatever its keyword (SysML 2.0 8.2.2.6.2,
`UsageCompletion = ValuePart? UsageBody`), and a name in either has to resolve (KerML 1.0 8.2.3.5).
On 2027-01-01 we put a name that nothing declares in the value and in the body of each construct, 152
forms, and compared the answers with the pilot. Until then these forms passed without a word:

- the value of an action, actor, calc, connection, interface, enumeration, flow, message, objective,
  port, rendering, requirement or view usage, and of `satisfy requirement` and `verify requirement`;
- the body of `return x : T { ... }`, `succession ... { ... }`, `first a then b { ... }`,
  `transition ... { ... }` and `verify r { ... }`.

All of them are now the usual **error**, `unresolved_reference`. The body of `satisfy r`, `verify r`
and `entry`, `do` or `exit a` can use the features of what it names, because the usage
reference-subsets it. Fixtures, with one package for each form:
[usage_values_are_read](../tests/snapshots/conformance/usage_values_are_read.md),
[usage_bodies_are_read](../tests/snapshots/conformance/usage_bodies_are_read.md) and, with names that
exist, [usage_values_and_bodies_valid](../tests/snapshots/conformance/usage_values_and_bodies_valid.md).

A value is read, and was refused as a syntax error until then, on a state, use case, analysis,
verification, case, constraint, concern, viewpoint or stakeholder usage, and on `include`, `exhibit`,
`assert constraint`, `render rendering` and the payload of `accept`. `assign` and `terminate` take a
body (`ActionBody`), and a `stakeholder` is a usage like any other, with multiplicity,
specializations, value and body.

The value after a subsetting, `part x :> y = z;`, is the value of the usage as well, not part of the
clause. Until 2027-01-02 it was read as part of the clause in almost every usage and then dropped, so a
name that nothing declares passed without a word. An `allocation`, which has no `ValuePart`, took such a
value only there and now refuses it as it does everywhere else. Fixture:
[values_after_subsetting](../tests/snapshots/conformance/values_after_subsetting.md).

Still a syntax error, because the grammar has no `ValuePart` there: the forms that only name an
element (`require c = x`, `assert c = x`, `render r = x`), an `allocation x = y allocate a to b`, and a
payload without a type (`accept x = y`; `PayloadFeature` wants a specialization before the value). The
pilot accepts the last one.

The payload of a flow and of an `accept` is a feature with the type that it is given (SysML 2.0
8.2.2.16), so `f.y.k` is found after `flow f of y : Item ...`, and `t.y.k` after `action t accept y : Item`.
Both were reported as unresolved.

A value that only names a constraint or a calculation is that usage, not its result: `constraint x : Limit
= other;` binds no Boolean.

### Lists of types

A usage may have several types (SysML 2.0 8.2.2.6.5, `Typings = TypedBy ( ',' FeatureTyping )*`), and
the grammar gives that list to every usage that has a `UsageDeclaration` or a `PayloadFeature`. Until
2027-01-02 a few usages took one type and refused the comma as a syntax error: `actor x : A, B;`, the
parameters `in`, `out` and `inout`, the payload of `accept`, `do action x : A, B` in a transition, and
the declaration of a `succession` or a `binding`. An actor also takes every specialization that other
usages take, such as `actor x :> y;`. The payload of a flow or a message, `flow of x : A, B from ...`,
took the list and read only its first type, so a second type that nothing declares went unnoticed.

`of x : A, B` carries one thing that is both, so `flow_item_type_incompatible` is given only when none
of the types is related to what an end of the flow holds.

Some usages accept the list as text and then refuse it by a rule of their own, which is unchanged: a
constraint, calculation, requirement, case or view has one definition (`invalid_usage_type`), and so
has an end of a connection (`association_end_type_not_one`). `metadata x : A, B;` stays a syntax error,
because `MetadataUsageDeclaration` takes a single `OwnedFeatureTyping` (8.2.2.27).

Fixture, each form with a valid list and with a second type that nothing declares:
[usage_type_lists](../tests/snapshots/conformance/usage_type_lists.md). Payloads against the ends of
their flow: [flow_item_type](../tests/snapshots/conformance/flow_item_type.md).

### The name of an unnamed `return`

`calc def F { return : Item; }` gives its result no name. The result has to redefine the result of
each calculation that `F` specializes (SysML 2.0 8.4.15.1, KerML `checkFeatureResultRedefinition`),
and a feature without a name takes the one of the first feature it redefines (KerML
`Feature::effectiveName`). In the end that is `Performances::Evaluation::result`.

Decision (2027-01-01): `F::result` and `f.result.x` find an unnamed `return`. When `F` specializes a
calculation with `return res : Item;`, the name is `res`, and `F::result` is an error. Views, tables
and outlines show that name too. Until then `F::result` was reported as unresolved. Fixture:
[unnamed_return](../tests/snapshots/conformance/unnamed_return.md).

### The action flow of a case

```sysml
use case prepareTrip {
    first start;
    then include checkTyres;
    then use case loadBags;
    then done;
}
view tripFlow : ActionFlowView { expose prepareTrip; }
```

A case and a calculation are actions. SysML 2.0 adds `calc`, `analysis`, `verification` and
`use-case`, definitions and usages, to `action-flow-element`, and gives each box an
`action-flow-view` (8.2.3.19, 8.2.3.23 to 8.2.3.25); Annex A, Figure 67 is the action flow of a use
case. An Action Flow View therefore draws their steps as it does those of an action, and a plain
`case` the same way, although 8.2.3.22 gives it no production of its own.

Decisions (2027-01-01):

- **The subject, the actors and the objective** stay in compartments. Figure 67 draws the subject as a
  parameter on the border, which the grammar allows too; the `subject` and `actors` compartments
  also say what each is bound to.
- **The steps** come right under the name when the box has nothing else, as in Figure 67. After
  another compartment they are in an `action flow` compartment of their own
  (`action-flow-compartment`, 8.2.3.17; Table 15 draws one after `attributes`), or they would read as
  members of the one above. Nested states do the same with `state transition` (8.2.3.18).
- **The objective** of any case is in an `objective` compartment (8.2.3.22), here and in a General
  View, with its documentation, or its name when it has none; `^` marks an inherited one.
- **The result** of a calculation or a case is an `out` parameter on the border: its
  `ReturnParameterMembership` fixes the direction.
- **An unnamed `include checkTyres;`** is shown as `«include use case» checkTyres`, the name its
  naming feature gives it ([below](#the-name-of-an-unnamed-usage-that-references-another)), and
  `first checkTyres then loadBags;` draws an arrow between the two steps.

Fixtures:
[diagram_action_flow_cases](../tests/snapshots/generation/diagram_action_flow_cases.md) and
[diagram_action_flow_named_steps](../tests/snapshots/generation/diagram_action_flow_named_steps.md).

### The name of an unnamed usage that references another

```sysml
use case prepareTrip {
    include checkTyres;
    include loadBags;
    first checkTyres then loadBags;
}
```

KerML gives an unnamed feature the name of its `namingFeature`. SysML 2.0 makes that the referenced
element in two places: `PerformActionUsage` (8.3.17.14), which `include` and `exhibit` are too, and
`ConstraintUsage` (8.3.20.4) owned by a `RequirementConstraintMembership`, which covers `require`,
`assume`, `frame` and `verify`. `assert c;`, `satisfy r;` and `event o;` have no such rule.

Decisions (2027-01-01):

- **`perform`, `include`, `exhibit`, `require`, `assume`, `frame` and `verify`** without a name of
  their own are found by the name of what they reference, which hides an element of that name
  outside: `first checkTyres then loadBags;` means the two steps above. `prepareTrip::checkTyres` is
  the include.
- **`assert`, `satisfy` and `event`** stay unnamed, and so does `render r;`, which the specification
  gives no rule.
- **A repeated name** is an error, as for any other member (KerML 8.3.2.4.5): `use case land; include
  land;` in one body, an inherited `land` next to `include land;`, or `include land;` twice. A name
  of its own tells them apart: `include use case secondLanding references land;`. The pilot reports the
  first two and not the third.

Fixture:
[usages_named_by_reference](../tests/snapshots/conformance/usages_named_by_reference.md).

### Comparing enumerated values

`enum def Mode { enum normal; enum degraded; }` gives its values no expression. An enumeration
definition has EnumerationUsages "that have distinct, fixed values" (SysML 2.0 8.3.8.2), so without
a value to read, `==` and `!=` still have an answer: a value equals itself and differs from the
other values of its definition.

Decision (2026-12-27): SysMVP evaluates `==` and `!=` between enumerated values by identity.
`<`, `>` and the other operators stay undecided, because the definition gives no order. Fixture:
[enumerated_value_comparison](../tests/snapshots/resolution/enumerated_value_comparison.md).

### Which metadata a filter condition sees

A filter condition (in a package, a filtered import or a view) reads only the metadata the element
owns. `Package::includeAsMember` (KerML 8.3.4.13) and `ViewUsage::includeAsExposed` (SysML 2.0
8.3.26.11) both start from `element.ownedAnnotation.annotatingElement`, and `ownedAnnotation` holds
the annotations among the element's own relationships. So `#Open part def X;`, `part def X { @Open; }`
and `part def X { metadata m : Open; }` pass `filter @Open;`, while `@Open about X;` or
`metadata m : Open about X;` written outside `X` annotate `X` but are not seen by the filter. The
OMG training material says the same ("Currently, a metadata annotation must be owned by the
annotated element to be accessed in a filter condition", Textual Notation, Element Import
Filtering). An annotating member without `about` has no Annotation relationship of its own, so a
literal reading of the OCL would also miss the body forms; SysMVP counts them because the KerML annotations overview (7.2.4.1)
makes the owning namespace their annotated element and the KerML packages clause (7.4.14) filters on exactly that form
(`struct System { @ApprovalAnnotation { approved = true; ... } }`). Fixture:
[sysml_view_filter_annotation_forms](../tests/snapshots/validation/sysml_view_filter_annotation_forms.md).

A filter condition can also test the element's own abstract syntax: "abstract syntax metadata for
the element can be tested as if the element had an implicit metadata usage defined by the
definition from the SysML package corresponding to the abstract syntax metaclass of the element"
(SysML 2.0 7.5.4, p. 30). So `not (as SysML::PartUsage).isReference` keeps the composite parts.
SysMVP evaluates the attributes it owns a settled fact for: `isReference`, `isComposite`,
`isAbstract`, `isVariation`, `isIndividual`, `isDerived`, `isEnd`, `isConstant`, `isOrdered`,
`isUnique`, `isParallel`, `isPortion`, `name`, `declaredName` and `declaredShortName`. Any other
property leaves the element undecided, and the view says that its form is not evaluated instead of
answering false. Fixture:
[sysml_view_filter_abstract_syntax](../tests/snapshots/validation/sysml_view_filter_abstract_syntax.md).

### What `expose T::*` exposes

An `Expose` is an import of all members: `isImportAll` is always true, and "Visibility is always
ignored for an Expose" (SysML 2.0 8.3.26.2, p. 383). The memberships it imports are the visible memberships
of `T`, which for a type include the ones it inherits (KerML 8.3.3.1.10,
`Type::visibleMemberships`). So `expose T::*` exposes the private and protected members of `T`, and
the members `T` inherits, except those `T` redefines; `T::**` goes on through the members `T` owns.
A table gives every exposed element its row (SysML 2.0 9.2.19.2.1), inherited or not. Where the view
also exposes the element that inherits a member (`T::**` exposes `T`), a drawing draws the member
once, inside that element, and a matrix lists it for the relationships it has.

Two sets that the OCL includes are left out, because a view of them says nothing about the model:

- what `T` inherits from the standard library (`Parts::Part::ownedPorts` and dozens more);
- what a private `import` in `T` brings in: the import says that the names are for use inside `T`.

Fixture:
[sysml_view_exposes_inherited_members](../tests/snapshots/validation/sysml_view_exposes_inherited_members.md).

### Which occurrence a relationship is drawn on

A view can draw the same feature several times: `jug` of `part def Kettle` is in every kettle. The
specification says which of them a relationship means:

- "A Usage may have nestedUsages that model features that apply in the context of the owningUsage"
  (SysML 2.0 8.3.6.4, p. 269). So a `bind`, `connect`, `allocate` or `satisfy` written in
  `part wired : Kettle` is not drawn in `prototype`, another part of the same type.
- "A redefining usage replaces the redefined usage in the context of redefining usage" (7.6.1,
  p. 32). So an end that names `jug.supply` is drawn on the `jug` that redefines it, also when the
  relationship is inherited.
- A feature chain records its path, so "different paths to the same usage can be distinguished"
  (7.6.6, p. 43). So `satisfy r by kettle.heater` is drawn on the `heater` of `kettle`, not on the
  one in `part def Kettle`.

A specialization, a redefinition or a typing relates two declarations, not features in a context: the
arrow of Table 4 goes from one usage to the other (p. 37; 8.2.3.6, p. 200). A view that draws the
redefined feature in the definition that owns it, and again in every part that inherits it, has several
occurrences of it. SysMVP draws the arrow to the one around the redefinition, or else to the
declaration, and never to a copy that another part inherits. When the view leaves the declaration out,
there is no arrow, and the redefining usage is written `pedals :>> pedals`. Fixtures:
[diagram_general_redefined_feature_drawn_twice](../tests/snapshots/generation/diagram_general_redefined_feature_drawn_twice.md)
and
[diagram_general_redefined_feature_outside](../tests/snapshots/generation/diagram_general_redefined_feature_outside.md).

A view that exposes a feature by itself draws nothing around it, so nothing in the drawing says whose
it is. SysMVP then reads how the `expose` names it: `expose prototype.jug` and `expose prototype::*`
show the `jug` of `prototype`, without what `wired` declares. The specification does not define this
case. A feature exposed through its definition, `expose Kettle::jug`, belongs to every kettle, and
shows what the exposed definition or a usage of it declares about it. The package or the definition
that the definition is in changes nothing: `expose Kettle::*` and `expose Lib::Kettle::*` are the same
features. Fixtures:
[diagram_general_relationships_of_another_usage](../tests/snapshots/generation/diagram_general_relationships_of_another_usage.md),
[diagram_general_redefined_ends](../tests/snapshots/generation/diagram_general_redefined_ends.md),
[diagram_grid_relationships_of_another_usage](../tests/snapshots/generation/diagram_grid_relationships_of_another_usage.md) and
[diagram_grid_path_end_exposed_through_definition](../tests/snapshots/generation/diagram_grid_path_end_exposed_through_definition.md).

### What a column view shows

`asElementTable` "renders a View as a table, with one row for each exposed Element and columns rendered
by applying the columnViews in order to the Element in each row" (SysML 2.0 9.2.19.2.1, p. 507).
Neither that clause nor the library says what applying a view to an element gives: "there are no
specific constructs provided in SysML for specifying that" (7.26.4, p. 154). The OMG examples only
render a column with `asTextualNotation`.

Decision (2026-12-27): a column view that exposes a feature shows what that feature is in the element
of the row, which is the feature itself, inherited or owned, or the one that redefines it. The same
reading gives the text of a rationale. The features in the body of a metadata usage "redefine each of
the features of the definition and binds them" (7.27.2, p. 159), so a column that exposes
`ModelingMetadata::Rationale::text` shows the `text` of each `@Rationale` that annotates the element.

Decision (2026-12-30), on what three kinds of feature are in a row:

- A requirement is its text, "derived from the bodies of the documentation of the RequirementUsage"
  (8.3.21.9). The objective of a case is a requirement usage that redefines `Cases::Case::obj`, so a
  column that exposes `obj` shows the `doc` of the objective.
- A feature that only the library declares says nothing of the row. It stands for the features of the
  row that specialize it: every actor of a case specializes `Cases::Case::actors` (8.3.11.3,
  `checkPartUsageActorSpecialization`), so a column that exposes `actors` names them.
- The `SysML` package of the library reflects the abstract syntax (9.2.22), and every element of a model
  is an instance of its metaclass there. A column that exposes `SysML::Element::documentation`, or the
  `text` of `SysML::RequirementUsage` or `SysML::RequirementDefinition`, shows the `doc` of the element
  of the row. The other features of that package are not read yet, and give empty cells.

Decision (2026-12-31), on the column that every table has without a declaration: it is ours, and it is
called Doc, after what a person writes. It shows the `doc` of the element, the text of a requirement, and
for a case without a `doc` of its own the `doc` of its objective. A cell that a declared column shows in
the same row stays empty there, and the column leaves when declared columns show all of it.

A column exists only where the rendering declares it: a filter such as `[@Rationale]` selects rows and
adds no column. Fixtures:
[diagram_element_table_column_values](../tests/snapshots/generation/diagram_element_table_column_values.md),
[diagram_element_table_metadata](../tests/snapshots/generation/diagram_element_table_metadata.md),
[diagram_element_table_case_columns](../tests/snapshots/generation/diagram_element_table_case_columns.md),
[diagram_element_table_case_doc_column](../tests/snapshots/generation/diagram_element_table_case_doc_column.md),
[diagram_element_table_case_text](../tests/snapshots/generation/diagram_element_table_case_text.md),
[diagram_element_table_text_columns](../tests/snapshots/generation/diagram_element_table_text_columns.md) and
[diagram_element_table_metadata_undeclared](../tests/snapshots/generation/diagram_element_table_metadata_undeclared.md).

### The substates of a parallel state

A parallel state is marked with «parallel» under its name and nothing else: its substates are boxes
like any others (SysML 2.0 Table 17, p. 115; `state-name-compartment` and `state-def-name-compartment`,
8.2.3.18). The dashed line that UML draws between concurrent regions is not in the notation, where a
dashed box is a reference to a state (`state-ref`), so SysMVP draws none.

### The objective a use case inherits

A use case usage without an `objective` has that of its definition, as it has every other feature of
it (SysML 2.0 7.6.1). The elements of an `objective` compartment start with an optional
`comp-prefix` (8.2.3.22), which no production defines. Every other compartment writes
`el-prefix = '^' | '/'` in that place, with `^` for what is inherited.

Decision (2026-12-31): we read `comp-prefix` as `el-prefix`, so a use case that inherits its objective
shows the text after `^`. As with every inherited member, only the definition says it when the view
shows the definition too. The text of an objective is that of a requirement (8.3.22.4), so it also stays
in a view that asks for names and texts only (`showCompartments = false`). A `doc` is different: its
compartment has no prefix at all (8.2.3.4), so a box shows only the `doc` written in the element itself.
Fixture: [diagram_use_case_inherited_objective](../tests/snapshots/generation/diagram_use_case_inherited_objective.md).

### Connectors inside an action, in an Interconnection View

The graphical notation lists what an interconnection view holds as alternatives of
`interconnection-element`: parts, ports, items, connections, bindings, interfaces, flows and others
(SysML 2.0 8.2.3.10 to 8.2.3.26). An action is not among them. A binding or a flow between the
parameters of an action is an `action-flow-relationship` of the action flow view (8.2.3.17,
p. 225). So when a part performs an action, SysMVP leaves out of the part's Interconnection View
the connectors the action declares between its own parameters, and does not report them as
missing. A connector inside an action that joins parts or ports is drawn. Fixture:
[diagram_interconnection_action_connectors](../tests/snapshots/generation/diagram_interconnection_action_connectors.md).

### What a Sequence View shows beside its notation

SysML 2.0 8.2.3.9 (p. 206) gives a sequence view parts and ports with lifelines, events, messages and
successions, and 9.2.20.2.7 (p. 518) says that time runs down the page. Neither says how to place
what the model leaves without an order. Our choices:

- **Order**: it comes from successions (7.13.5) and from each message, which is sent before it is
  received (9.2.9.2.3, p. 473). Rows the model does not order stand in declaration order. An event
  that several of them name is one moment to all of them: what comes before it in one statement comes
  before what follows it in another.
- **The order is drawn on the lifelines**, so that an exported image says it too. Between two
  neighbours on a lifeline that the model orders, the lifeline is solid. Where the order passes over
  an event that is free, a solid line goes round that event. An order between two lifelines that
  follows from several statements, with no message or succession of its own, is a dashed arrow, and
  an arrow joins two ordered phases. Where two of these lines only cross, one goes over the other
  with a gap. One event comes before another exactly when these lines and the messages lead from it
  to the other; otherwise the model leaves the two free, whatever their height. The only exception is
  the red of a contradiction. A legend under the drawing says all this.
- **What sets no order**: a succession with an optional end and no end that has to be there. The
  example of 7.13.5 (p. 73) says of `first [0..1] shoot then focus` that the camera "can be focused
  after shooting", and of `first [1] focus then [0..1] shoot` that each shoot "must follow a focus":
  only the second one sets an order. A succession without multiplicities sets one, although the
  specification gives its ends no default.
- **The order is of events that happen**: the drawing shows an interaction in which every event it
  draws happens, one with the multiplicity `[0..1]` too.
- **What is ordered through something that is not drawn stays ordered**: when `a` comes before a
  snapshot, a `timeslice` inside a part or an occurrence outside every part, and `b` after it, `a`
  comes before `b`. Not so when that occurrence is optional (`event occurrence pause [0..1];`), since
  it may not happen. An event that refers to another one (`event a;`) stands for it.
- **The `start` and the `done` of an action** (7.17.4) are the first and the last moment of it: what
  comes before `heat.start` comes before everything in `heat`, and what comes after `heat.start` may
  be anywhere in it.
- **One event on several lifelines** (`event bell;` in two parts) is a point on each of them. The
  drawing does not say that they are one moment: against a chosen one, the others show as free.
- **What the specification says about that**: `lifeline` (p. 207) is a dashed line, and nothing in the
  notation shows on it which events are ordered. The solid lines, the arrows of the order and the
  legend are SysMVP's own, not SysML notation. A conforming tool may provide "additional notational
  elements that are not defined in SysML" (Clause 2, p. 3). They add no meaning: each one shows
  an order that the successions and messages of the model already set. Where a solid line stands, it
  covers the dashes of the lifeline, which stay everywhere else.
- **A message from a part to itself** goes out to the right of its lifeline and comes back. Where
  another message stands at the same event, this line leaves or arrives aslant: both are at one
  event, and neither lies on the other.
- **A message is level** when nothing else happens between its two ends. Messages that cross in
  transit are drawn slanted, since no level line can hold their order.
- **A succession within one lifeline** has no line of its own: the solid line between its two events
  already shows it. One between two lifelines is a dashed line, as in the notation.
- **A chosen event or message**: the panel can mark every event as always before it, always after it,
  or free, and an export keeps the marks. These too are outside the notation.
- **Every event is a point**, as `sq-proxy` (p. 207) draws one, since the order is read from point
  to point. **Event names** appear where they tell something: at the ends of a slanted message, at
  the ends of a succession between lifelines, with a multiplicity, on an event without a message,
  and in a contradiction.
- **An event without a message** is a point on its lifeline, as `sq-proxy` (p. 207) draws one. The
  grammar allows any number of them, and does not say which. We draw those that the interaction
  declares in its parts, or inherits from a more general interaction, `perform` actions included, and
  those that one of its successions orders. What a part only has from its definition is left out,
  since the definition serves other interactions too. An event with no name of its own, as in
  `event braking;`, has the name of what it stands for. Where the order is open, the event stands
  next to one it is ordered with.
- **Ports**: `sq-port` gives a port a lifeline. We draw it for a port that has an event of its own.
- **Phases**: a `timeslice` that holds messages is a titled area around them. A succession between
  two phases orders everything in them. The panel closes a phase to one bar, which says how many
  messages and lifelines it holds, and then leaves out the lifelines that nothing open uses.
- **An event takes time**, as any occurrence does. So `first call then reply` holds when `call` ends
  in the event where `reply` starts.
- **A contradiction** is drawn, not hidden: the succession that closes the cycle goes up the page, in
  red, and the view is reported as incomplete. The events of the cycle and the messages between them
  are red too, since no run can follow all of it. Of several cycles that one succession closes, one is
  shown. A cycle can go through phases or through what is not drawn: a notice names all of it, and
  nothing is red where there is no event. The specification makes such a model unsatisfiable,
  not badly formed, so the model itself gets no error.

Fixtures: [crossing messages](../tests/snapshots/generation/sequence_crossing_messages.md),
[no order](../tests/snapshots/generation/sequence_readings_in_any_order.md),
[an order past a free event](../tests/snapshots/generation/sequence_free_event_between.md),
[an order past what is not drawn](../tests/snapshots/generation/sequence_order_past_undrawn.md),
[the start and the done of an action](../tests/snapshots/generation/sequence_start_and_done.md),
[events without a message](../tests/snapshots/generation/sequence_events_without_message.md),
[ports](../tests/snapshots/generation/sequence_use_case_ports.md),
[phases](../tests/snapshots/generation/sequence_phases.md),
[a contradiction](../tests/snapshots/generation/sequence_contradiction.md),
[one between phases](../tests/snapshots/generation/sequence_phases_contradiction.md) and
[one event](../tests/snapshots/generation/diagram_sequence_complete.md).

### The arrangement of a traceability view

The specification has a tree diagram rendering, `asTreeDiagram`, "a View as a tree diagram"
(9.2.19.2.4), and does not say how the tree is arranged. For a view that says so with
`attribute showCompartments` in the rendering, SysMVP reads it from the reasons down: what an element
comes from is above it, and what realizes or verifies it below. The sides are those of the
[Traceability Tree](user/TRACEABILITY-TREE.md#which-side-each-relationship-is-on), so the arrow of a
`satisfy` points up and that of a derivation points down. The arrows are the specification's own. The
attribute is ours: a rendering can own features, and the language gives none for this choice. Every
other view with `asTreeDiagram` is drawn as before.

### A satisfy the model's values contradict

`satisfy R by x` is a kind of assert constraint usage that asserts `R` is satisfied with `x` as its
subject (SysML 2.0 7.21.1, p. 130). When the values in the model make `R` false for `x`, 7.20 calls
it "a logical inconsistency in the model" that "can be flagged by tooling as needing resolution",
without a level. No `validate*` constraint covers it. The FuelTank example of Annex A says model
validation "should generate an error" for a false assertion, but Annex A is informative.

Decision (2026-12-24): a **warning**, `requirement_not_satisfied`. While a design is being refined,
a requirement it does not meet yet is an ordinary state, and it must not fail `sysmvp check` or
anything built on it; the warning says the model is inconsistent. A false `assert constraint` keeps
its warning, `analysis_constraint_failed`, for the same reason, also when its constraint comes from
a constraint definition and its parameters are bound in the usage. `assert not constraint` asserts
that the constraint is false (SysML 2.0 7.20.3), so there the warning is for a constraint that is
true. A claim the values do not decide is not reported. Fixtures:
[requirement_satisfaction_claim](../tests/snapshots/conformance/requirement_satisfaction_claim.md) and
[asserted_constraint_with_parameters](../tests/snapshots/conformance/asserted_constraint_with_parameters.md).

### An assertion over the ends of a connector

```sysml
interface def Joint {
    end port a : Face;
    end port b : Face;
    assert constraint { a.holes == b.holes }
}
interface flanges : Joint connect pump.face to pipe.face;
```

"An interface definition or usage can contain constraints (see 7.20) to constrain the values of the
features of the ports on its ends" (SysML 2.0 7.14.1, p. 74), and an asserted constraint must be true
at all times (7.20.3, p. 128). The specification does not oblige a tool to evaluate it, only allows
it to flag the inconsistency (7.20.1, p. 126). SysMVP does so for the same assertion in a part, so
silence at an interface would read as a pass.

Each end of `flanges` redefines the end of `Joint` at its position and reference-subsets the port it
connects (8.4.10.2). It has exactly one value (7.13.2, p. 68), which is a value of that port
(KerML 1.0 8.4.4.6.1). Decision (2026-12-28): `a.holes` in `flanges` is read from `pump.face`, as
`pump` has it where `flanges` is declared, and a false assertion is the warning
`analysis_constraint_failed` at the usage. Named ends, unnamed ends and connections, allocations and
interfaces are alike. An end that connects a feature of several parts (`pumps : Pump[2]`) decides
nothing. Fixture:
[constraint_over_connection_ends](../tests/snapshots/resolution/constraint_over_connection_ends.md).

### The ends a connector has

```sysml
part def Pump {
    interface joint : Joint connect outlet.face to b ::> pipe.face;   // one end has a name
}
part red : Pump {
    interface :>> joint { doc /* Sealed with paste. */ }              // no ends of its own
}
```

A connector's ends "may either be owned by the connector or inherited from the associations that type
it or other connectors that it subsets" (KerML 1.0 7.4.6.2, p. 47), and an end redefines the one at
its position (8.3.3.3.4). A concrete connector must relate at least two features
(`validateConnectorRelatedFeatures`, 8.3.4.5.3), so that count includes the ends it inherits:
`interface :>> joint;` connects what `joint` connects. An Interconnection View draws it as that line,
in the place of `joint` (SysML 2.0 7.6.1). An inherited end that relates nothing, as those of an
interface definition usually do, does not count.

Each end may have a name or not (SysML 2.0 8.2.2.13.1 and 8.2.2.14.2). A named end keeps the place it
is written in, so `b` above is the second end. `connect outlet.face to a ::> pipe.face` is an error,
because `a` is the first end of `Joint` (A1-019, above).

Between parentheses the specification contradicts itself. The text of KerML 1.0 7.4.6.2 (p. 48) lets
the names come in any order, and 8.3.3.3.4 still pairs the ends by position, which would join each
name to the wrong end. Decision (2026-12-28): a name out of its place is the error
`connect_end_name_out_of_order` there too, so that no value is read at the wrong end. Fixtures:
[connector_ends_inherited](../tests/snapshots/resolution/connector_ends_inherited.md),
[connect_with_some_ends_named](../tests/snapshots/resolution/connect_with_some_ends_named.md) and
[diagram_interconnection_connector_inherited_ends](../tests/snapshots/generation/diagram_interconnection_connector_inherited_ends.md).

### Where a satisfy without `by` is shown

`part casing { satisfy light; }` has as its satisfying feature the "containing definition or usage"
(SysML 2.0 7.21.4, p. 136), and Table 20 (p. 132) gives it the same drawing as `satisfy light by
casing;`: an arrow from `casing` to `light`. Where the requirement is not in the view, or is in the
same box, there is no arrow, and the `satisfy requirements` compartment of Table 20 names it. The
grammar leaves the text of that compartment open (`text-block`, 8.2.3.21); a line there is what the
satisfy says after its keyword: `light`, `not strong`, `short by rotor`.

Decision (2026-12-28): the arrow, and the cell of a matrix, belong to the element the satisfy is
written in. A usage that inherits the satisfy lists it with `^` in its compartment and has no arrow
of its own, because the verdict on the arrow is about the values of the declaring element. Fixtures:
[diagram_general_satisfy_without_by](../tests/snapshots/generation/diagram_general_satisfy_without_by.md)
and [diagram_grid_satisfy_without_by](../tests/snapshots/generation/diagram_grid_satisfy_without_by.md).

### Which row a concern framed by an objective marks

```sysml
use case def Refill {
    objective { frame concern dryness : Dryness; }
}
```

The objective of a case is a requirement usage (SysML 2.0 8.3.22.4), so it is the objective that
frames the concern. The specification does not say how a matrix shows it.

Decision (2026-12-30): in a matrix, the case stands for its objective, own or inherited, as it does
for what the objective verifies: the mark goes to the row of `Refill`. A row for each objective would
repeat the name `objective` and leave every use case yellow, as if it addressed nothing. Where the
view shows the objective and not its case, the objective has the row.

### A satisfy whose `by` names its own subject

```sysml
requirement heaterPower { subject heater : Heater; }
part heater : Heater;
satisfy heaterPower by heater;          // the subject, not the part
```

The name after `by` is a feature reference, looked up first in the namespaces around it, from the
inside out (KerML 1.0 8.2.3.5.2 and 8.2.3.5.4). The satisfy is one of them, and its subject takes
the name `heater` from the subject it redefines, so `heater` is that subject and not the part
declared outside. The subject is then bound to itself, while
`checkSatisfyRequirementUsageBindingConnector` (SysML 2.0 8.3.21.10, p. 363) asks for a binding with
"some Feature other than the subjectParameter". The OMG pilot 0.64.0 resolves the name the same way
and reports nothing.

Decision (2026-12-24): an **error**, `satisfy_by_own_subject`. The satisfy names no element, so it
would disappear from every trace without a word. The message gives the qualified name of the outer
element when there is one. A satisfy without `by` directly in a package, the same gap, is an error
too (B1-034). Fixture:
[satisfy_by_own_subject](../tests/snapshots/conformance/satisfy_by_own_subject.md).

### `sum` over a feature with a multiplicity

`wheels.m` with `wheels : Wheel[4]` has a value for each wheel: the values of a chain are found "by
starting with the values of the first feature" and then, "on each of those, finding the values of
the second feature" (KerML 1.0 7.3.4.6). `sum` adds "the elements in the operand" (the function
table of the SysML Quantities and Units library), so with `m = 5` the result is 20.

The library declares the parameter as `in collection: ScalarValue[0..*]` without `nonunique`, and a
feature is unique by default (KerML 7.3.4.2). Read literally, `collection` could not hold 5 four
times. The specification's own example, `derived feature balance = sum(entries.amount)`, adds the
amounts of an account, where two equal entries are ordinary, so SysMVP takes this as an omission.

Decision (2026-12-24): a fixed multiplicity counts every value. An open one (`[*]`, `[2..8]`), or a
value that a subset may change (`part spare :> wheels { :>> m = 6; }`) in the element being
evaluated, leaves the sum undecided, and nothing is reported. The same holds for a chain with
several values where one is read (`wheels.m + 1`). Fixture:
[sum_multiplicity](../tests/snapshots/resolution/sum_multiplicity.md).

### Units the library declares with a wrong factor

`SI::tonne` has `conversionFactor = 1.0e-3` to `kg`, and `SI::'astronomical unit'` has
`149597870691e11` to `m` (`SI.sysml`, SysML-v2-Release 2026-04; unchanged in 2026-10). In
`ConversionByConvention` the factor is the size of the unit in its reference unit (`minute` is 60
`s`), so 1 tonne would be 0.001 kg. The library is normative, but these two values contradict ISO
80000 and the SI Brochure, which the library follows.

Decision (2026-12-24): the library ships as published, no conversion uses the two factors, and
each use of the units gets a **warning**, `library_unit_wrong_factor`, with the right value. The
units are listed in `MISDECLARED_UNITS`; an entry goes when the pinned library corrects it.
Fixture: [library_unit_wrong_factor](../tests/snapshots/conformance/library_unit_wrong_factor.md).

### Quantity dimensions

The reading that produced the 856 rules did not cover the library clauses, so these three sentences
of SysML 2.0 9.8.9.1 are recorded here. None has an OCL constraint, and the pilot checks none.

- p. 626: "The provided ScalarMeasurementReference must have a quantity dimension that is the same as
  the quantity dimension of the scalar quantity attribute being bound, assigned, defaulted or
  compared."
- p. 628: "The operands and result of addition (+) and subtraction (-) operations must all have the
  same quantity dimension, and be of the same top level quantity type." Note 1 asks the same type of
  the operands of `min`, `max` and the relational operators.
- p. 626: "A mathematical number or a quantity defined by DimensionOneValue has by definition
  quantity dimension 1".

Decision (2026-12-26), by the [policy](#policy) above. Until then all of this was a warning or
silent.

| Case | Example | Decision | Reason |
|---|---|---|---|
| A value of another dimension than its attribute | `velocity : SpeedValue = 0 [m]` | **error**, `incompatible_unit_dimension` | "must have a quantity dimension that is the same". Another unit of the same dimension (`[mm]`, `['in']`) is valid, and `5 [kW] * 3 [h]` is judged by the dimension of the whole product. |
| A value of another dimension with no unit written | `mass : MassValue = length`, `mass : MassValue = count * 2` | **error**, `incompatible_unit_dimension` (decided 2026-12-27) | The same sentence: the unit comes with the quantity that is read. Rules 1 to 4 of p. 628 give the dimension of the result of each operator, and a number has dimension 1. The pilot warns on the direct form only. |
| Operands of different dimensions in `+`, `-` or a comparison | `length > 3 [s]` | **error**, `incompatible_quantity_dimensions` | "must all have the same quantity dimension". |
| A quantity with a number that has no unit | `vehicle.mass <= 2000` | **error**, `incompatible_quantity_dimensions` | The number has dimension 1. A number next to a quantity of dimension 1 is accepted. |
| A quantity compared with a bare `0` | `vehicle.mass > 0` | **warning**, `incompatible_quantity_dimensions` | The normative Geometry library does it (`xoffset > 0`, ShapeItems.sysml, lines 461 and 510), so the specification contradicts itself. |
| A unit of another quantity with the same dimension | `torque : TorqueValue = 3 [J]` | **warning**, `unit_of_another_quantity` | The sentence is about the dimension, which is the same; the unit is probably a mistake. Also when the library does not decide the dimension. |
| A measured value for a number | `hubDiameter : Real = 18 ['in']` | **error**, `attribute_value_type_mismatch` | No value is both a "mathematical (extended) real number" (KerML 1.0 9.3.2.2.9, p. 372), of dimension 1, and a length; "the declared co-domains of the related features of a binding connector must at least overlap" (KerML 1.0 7.4.6.1, p. 47). |
| A measured value of dimension 1 for a number | `ratio : Real = 5 [rad]` | **warning**, `attribute_value_type_mismatch` | The dimensions agree, so the argument above does not hold; the value is still not a number. |

An operand or unit whose dimension the model does not decide is not an error. Seven lines of the OMG
examples break the first four rows, `velocity=0 [m]` in the Annex A model among them. They are
listed in `conformance/spec_rules.json`. Fixtures:
[quantity_dimension_of_value](../tests/snapshots/conformance/quantity_dimension_of_value.md),
[quantity_dimension_without_unit](../tests/snapshots/conformance/quantity_dimension_without_unit.md),
[quantity_compared_with_number](../tests/snapshots/conformance/quantity_compared_with_number.md) and
[quantity_scalar_bindings](../tests/snapshots/resolution/quantity_scalar_bindings.md).

### A redefinition without a kind keyword

`:>> engine { ... }` has no kind keyword, so it is a reference usage (SysML 2.0 7.6.4 and
`DefaultReferenceUsage`, 8.2.2.6.3), "not restricted to be of a particular kind". It may redefine a
part, port, action or attribute in any body, and gets no `incompatible_subset_redefine_kind`.
Fixture: [keywordless_redefinition_body](../tests/snapshots/resolution/keywordless_redefinition_body.md).

## Textual representations

| Id | Rule | Example of a violation | Source | Decision | SysMVP before | Reason |
|---|---|---|---|---|---|---|
| K1-026 | A `rep` with language "kerml" must contain legal KerML for the represented element. | `rep r language "kerml" /* class A { */` | KerML 1.0 7.2.4.3, p. 20: "If the language is "kerml", then the body of the textual representation must be a legal representation of the represented element in the KerML textual notation." | not checked | nothing | Needs a KerML parser inside the body; out of scope. |
| K1-027 | A `rep` with language "ocl" or "alf" must contain legal OCL/Alf. | `rep r language "ocl" /* 1 + */` | KerML 1.0 7.2.4.3, p. 20: "Other standard language names that can be used in a textual representation include "ocl" and "alf", in which case the body of the textual representation must be written in the Object Constraint Language [OCL] or the A..." | not checked | nothing | Needs OCL/Alf parsers; out of scope. |
| S1-017 | A `rep` with language "sysml" must contain legal SysML for the represented element. | `part def C { rep language "sysml" /* part def Y */ }` | SysML 2.0 7.4.3, p. 23: "If the language is "sysml", then the body of the textual representation must be a legal representation of the represented element in the SysML textual notation." | not checked | nothing | Possible later with SysMVP's own parser; no value now. |
