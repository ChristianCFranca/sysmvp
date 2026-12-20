# Comparison with other free SysML v2 tools (2026-12-19)

Three batteries compare SysMVP's textual validation with the free SysML v2 tools that install in
VS Code. The OMG pilot implementation (`jupyter-sysml-kernel` 0.64.0) is the judge in all three.

Tools: SysMVP, Spec42 0.65.1 (built from its tag), Sysmantic 0.6.0 (CLI from its Open VSX
package), Syside Editor 0.11.3 (language server, no licence key), Aliot SysML v2 0.60.1
(`sysml-validate`) and SysML v2.0 Language Support (`sysml-v2-lsp` 0.51.0). Information and hint
diagnostics are dropped for every tool.

## 1. Pilot suites and mutants

The first table of the README: the pilot's Xpect tests, the OMG corpus, private models and 96
mutants (valid models with one injected defect each). SysMVP was fixed against the Xpect tests and
the corpus, so that column favours it.

## 2. Blind battery (126 pairs)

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

## 3. Spec-written battery (60 cases)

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
- Scoring is by line. A tool that reports a defect on a neighbouring declaration counts as a miss.
- Syside ran without a licence key, so features behind the licence were not exercised.
- The batteries' sources, the harness and the raw outputs of every tool are kept with the project,
  not in this repository.
