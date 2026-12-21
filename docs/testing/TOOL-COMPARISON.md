# Comparison with other free SysML v2 tools

## Final round (2026-12-20): judged by the specification

Seven validators, the OMG pilot implementation among them, on four sources. The judge is the
specification, not any tool. Tools: SysMVP (main a589feb), the OMG pilot (`jupyter-sysml-kernel`
0.64.0), Syside Editor 0.11.3 (language server, no licence key), Sysmantic 0.6.0, Aliot SysML v2
0.60.1 (`sysml-validate`), Spec42 0.65.1 and SysML v2.0 Language Support (`sysml-v2-lsp` 0.51.0).
Every file runs in its own process, except the OMG corpus, which runs as one workspace. Information
and hint diagnostics are dropped for every tool. An error counts when it is within one line of an
expected line.

| Tool | New battery (of 134) | Specification rules (of 365) | … the pilot checks (of 311) | … decided by our interpretation (of 54) | OMG Xpect tests (of 254) | Valid files with a false error (of 334) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| **SysMVP** | **126** | **365** | **311** | **54** | 251 | 1 |
| OMG pilot 0.64.0 | 113 | 309 | 308 | 1 | **254** | **0** |
| Sysmantic 0.6.0 | 102 | 264 | 250 | 14 | 194 | 3 |
| Syside Editor 0.11.3 | 101 | 271 | 266 | 5 | 180 | 27 |
| Aliot SysML v2 0.60.1 | 86 | 225 | 215 | 10 | 157 | 5 |
| SysML v2.0 Language Support 0.51.0 | 28 | 156 | 152 | 4 | 48 | 8 |
| Spec42 0.65.1 | 26 | 144 | 143 | 1 | 79 | 9 |

### New battery (134 pairs)

The cleanest measure. An isolated session wrote 134 pairs, each an invalid file with one rule
violation and a minimal valid twin. It worked only from the SysML 2.0 and KerML specifications,
without reading this repository and without running any tool. Each pair records its clause, page,
constraint and the lines where the error may be reported. The battery was frozen by hash before
any run.

A pair counts when the invalid file gets an error on an accepted line and the twin gets no error.
Warnings do not count.

| Tool | Pairs right | Only a warning there | Twins with a false error |
| --- | ---: | ---: | ---: |
| **SysMVP** | **126** | 1 | 1 |
| OMG pilot 0.64.0 | 113 | 10 | 0 |
| Sysmantic 0.6.0 | 102 | 8 | 0 |
| Syside Editor 0.11.3 | 101 | 4 | 1 |
| Aliot SysML v2 0.60.1 | 86 | 3 | 0 |
| SysML v2.0 Language Support 0.51.0 | 28 | 31 | 0 |
| Spec42 0.65.1 | 26 | 73 | 0 |

One pair was corrected after the first run. In v1.0, the valid twin of ACT-03 declared
`join done;` inside an action definition, but `done` is inherited from `Actions::Action`, so the
twin broke KerML 7.3.2.1 (`validateNamespaceDistinguishability`). On that line the pilot and
Spec42 warned, and Sysmantic and SysMVP reported an error. The battery's author checked the text
and published v1.1, which renames the join `joined`, and every tool ran again. The correction gave
SysMVP and Sysmantic one pair each: on v1.0 they had 125 and 101.

SysMVP's 8 misses:
- An owned feature that reuses an inherited name without redefining it: no diagnostic.
- Two general action definitions whose parameters are all redefined: a false error on the twin.
  The positional parameter check does not handle several generals. No tool got this pair right.
- An end whose own multiplicity is not 1..1: only a warning.
- A succession between attributes (no tool got it), a binding with a definition as one end, and a
  message between an attribute and a part.
- A conditional succession target written as a full declaration (syntax).
- A constraint definition with a `Real` result: the error is two lines off.

Interconnection is SysMVP's weakest area: 9 of 13, against 11 for Syside and 10 for the pilot.

The pilot misses 21 pairs. It only warns on 10, mostly name distinguishability. The other 11 are
rules it does not check:
- at most one incoming or outgoing succession at decision, fork, join and merge nodes;
- a composite part or item inside an attribute;
- a non-Boolean guard or constraint result;
- a literal tab in a name;
- an infinite lower bound.

Those are the families the specification mapping had already found unchecked by the pilot.

### Specification rules (365 pairs)

These are the pairs in [`tests/snapshots/validation/spec_rules/`](../../tests/snapshots/validation/spec_rules/),
one per mapped rule. SysMVP was fixed against all of them, so its 365 measures coverage, not
generalization. Four of them (B1-041, K3-026, S7-012, S7-033) still wait on the parser, but
another error already marks the line.

The pilot checks nothing in 54 of these rules. For those, the decision comes from the text and is
written down in [`docs/spec-interpretations.md`](../spec-interpretations.md): 50 errors and 4
warnings. In those 54 we wrote the test, the expected answer and the tool, so the other tools lose
those points by construction. The chart hatches them.

The 7 rules decided as "not checked" have no pair and are not scored. The pilot crashed on one pair
(`port def Q :> ~P`, "Qualified name cannot be empty"), which counts as a miss.

### OMG Xpect tests (254 errors)

These are the errors in the OMG's own validation tests, which make up the pilot's test suite. The
pilot passes them by construction, and SysMVP was tuned against them.

### Valid files (334)

The files are:
- the OMG SysML corpus, without the 5 files that break a rule of the specification (each listed
  with a conforming rewrite in [`conformance/spec_rules.json`](../../conformance/spec_rules.json));
- 84 private models.

The count is of files with at least one error. Syside applies some rules more strictly than the
specification, so not all of its errors are mistakes.

## Earlier rounds (2026-12-19): the OMG pilot as the judge

These three batteries used the OMG pilot implementation as the judge. Tool versions are the same as
above.

### 1. Pilot suites and mutants

The first table of the README: the pilot's Xpect tests, the OMG corpus, private models and 96
mutants (valid models with one injected defect each). SysMVP was fixed against the Xpect tests and
the corpus, so that column favours it.

### 2. Blind battery (126 pairs)

The fairest of the three. A separate task wrote 126 pairs (an invalid file with one rule violation
and a minimal valid twin) from the SysML v2.0 specification, the two public "Intro to the SysML v2
Language" presentations and KerML, without reading SysMVP code or tests and without running any
tool. Each pair records its rule, its source page and the lines where the error may be reported.

The pilot reports an error on an accepted line of the invalid file and none on the twin in 113
pairs. In the other 13 it accepts the invalid file (at most one succession at decision, fork, join
and merge nodes; non-Boolean guards and constraint results; features of attribute definitions and
usages; successions between non-occurrences; item and allocation usages typed by the wrong kind; a
member name clash, which the pilot only warns about) or rejects the twin too. Those 13 are not
scored.

A pair counts when the tool reports an error on an accepted line of the invalid file and no error
on the twin. Warnings do not count.

| Tool | Pairs right (of 113) | Error on an accepted line | Only a warning there | Twins with a false error |
| --- | ---: | ---: | ---: | ---: |
| **SysMVP** (main 81b49c2) | **96** | 98 | 6 | 2 |
| Sysmantic 0.6.0 | **96** | 96 | 8 | 0 |
| Syside Editor 0.11.3 | 90 | 93 | 0 | 3 |
| Aliot SysML v2 0.60.1 | 74 | 74 | 2 | 0 |
| SysML v2.0 Language Support 0.51.0 | 20 | 20 | 8 | 0 |
| Spec42 0.65.1 | 19 | 22 | 73 | 3 |

By the kind of rule:

| Rule basis | Pairs | SysMVP | Sysmantic | Syside | Aliot | Language Support | Spec42 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| OCL constraint of the specification | 66 | 51 | 61 | 62 | 39 | 5 | 3 |
| Normative text or abstract syntax | 27 | 26 | 23 | 8 | 18 | 0 | 2 |
| Grammar or lexical rule | 16 | 15 | 12 | 16 | 13 | 15 | 14 |
| Name resolution | 4 | 4 | 0 | 4 | 4 | 0 | 0 |

SysMVP was measured before the fixes of #32. With them it gets 102 of 113, but that number is not
blind: while writing the battery, the separate task saw a summary of the second battery below,
which named SysMVP's misses, and six pairs (kind-incompatible specialization and import filter
conditions) test exactly what #32 fixed. The task declared this in the battery's README.

The misses SysMVP still had after #32 (a concrete connection definition with fewer than two ends,
a flow definition with more than two flow ends, a binary connection definition specialized into a
non-binary one, `constant` on a feature that is not variable, an enumeration value with another
definition, a metadata body value that is not model-level evaluable, `snapshot`/`timeslice` outside
an occurrence, a `satisfy ... by` whose subject is not a feature, a variant that does not
specialize its variation) and its two false errors (an `include` of a use case, an `if ... then`
action with a body) are fixed by #34, which brings it to 113 of 113. Those fixes were written
against these pairs, so that number is not blind either.

### 3. Spec-written battery (60 cases)

Written before the blind battery by the same session that had worked on SysMVP: 73 cases from the
`validate*` constraints that the earlier suites did not exercise, each with a valid twin, frozen by
hash before any tool ran. The pilot rejects 60 of them. Because the author knew SysMVP's history,
read it as a second opinion, not as a blind test.

| Tool | Cases right (of 60) | Rules never seen in the earlier suites (of 11) |
| --- | ---: | ---: |
| **SysMVP** (main 81b49c2) | **54** | 7 |
| Syside Editor 0.11.3 | 47 | 9 |
| Sysmantic 0.6.0 | 45 | **10** |
| Aliot SysML v2 0.60.1 | 38 | 5 |
| SysML v2.0 Language Support 0.51.0 | 15 | 0 |
| Spec42 0.65.1 | 14 | 0 |

Its six SysMVP misses (kind-incompatible specialization reported as a warning, a concern typed by
a requirement definition, filtered imports) are fixed by #32, after which the battery serves only
as a regression check.

## Limits

- The batteries were written by instances of the same model, from the same sources: independent
  of SysMVP's code, not of shared readings of the specification.
- Scoring is by line, within one line of an accepted line. A tool that reports a defect on another
  declaration counts as a miss.
- The final round's judge for 54 rules is our own documented interpretation; for the Xpect tests it
  is the pilot's own suite. Each column of the table says which tool plays at home.
- Syside ran without a licence key, so features behind the licence were not exercised.
- The batteries' sources, the harness and the raw outputs of every tool are kept with the project,
  not in this repository.
