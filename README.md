<img src="brand/readme-banner-light.png" alt="SysMVP: SysML v2 modeling for VS Code. Catch modeling errors as you type, checked against the spec. See your model as diagrams in the standard notation." width="100%">

<p align="center">A SysML v2 and KerML editor for VS Code that checks your model as you type, agrees with the
OMG pilot implementation, and draws the views the model declares.</p>

<p align="center">
  <a href="#install">Install</a> ·
  <a href="#validation-that-agrees-with-the-omg-pilot">Validation</a> ·
  <a href="#views">Views</a> ·
  <a href="#command-line">Command line</a> ·
  <a href="#thanks">Thanks</a>
</p>

## Validation that agrees with the OMG pilot

A diagram is only as good as the model behind it, and a SysML v2 model can look right and still
be wrong. SysMVP's main job is to tell you, as you type, which lines the OMG pilot
implementation would reject, and to stay quiet where it would not.

<p align="center">
  <img src="vscode/media/marketplace/validation-light.png" alt="A pump station model in the editor with seven errors underlined and listed in the Problems panel" width="880">
</p>

<p align="center"><sub>Real output on a small pump station model. The OMG pilot reports an error on every one of
these lines too.</sub></p>

- **Every file, every keystroke.** Syntax and semantic errors for the whole workspace, with the
  standard library (2026-04) loaded.
- **The pilot's rules, at the pilot's severity.** A name that does not resolve, a part typed by
  an attribute def, an interface end that is not a port, a subject out of position, a second
  `entry` in a state: errors, as in the pilot. About 190 diagnostic rules, each with its
  meaning and a typical fix.
- **Few false alarms.** On the pilot's own corpus of valid models, SysMVP reports one false
  error in 255 files.
- **Its own advice, labelled as such.** A handful of extra warnings that the pilot does not look
  for (incompatible unit dimensions, a flow whose ports can only receive, a package that shadows a
  library root) are documented in [`conformance/own_rules.json`](conformance/own_rules.json) and
  never raised as errors.

<p align="center">
  <img src="vscode/media/marketplace/conformance-light.png" alt="Comparison of six free SysML v2 tools against the OMG pilot. Of the pilot's 254 Xpect errors, SysMVP reports 249 as errors, Sysmantic 194, Syside 180, Aliot 157, Spec42 0.65.1 79 and SysML v2.0 Language Support 48. Of 96 new mutants: Syside 95, SysMVP 94, Aliot 92, Sysmantic 50, Spec42 39, SysML v2.0 Language Support 39. Valid files with a false error, of 422: SysMVP 2, Sysmantic 4, Aliot 8, SysML v2.0 Language Support 11, Spec42 22, Syside 35." width="880">
</p>

| Measured against the OMG pilot (2026-10) | SysMVP | Spec42 0.65.0 |
| --- | ---: | ---: |
| Pilot errors in the Xpect validation tests reported as errors on the same line | **249** of 254 | 79 of 254 |
| … reported only as warnings | 2 | 110 |
| … missed | 3 | 65 |
| False errors in 255 valid corpus files | **1** | 13 |
| False warnings in the same files | **14** | 252 |

Spec42 0.65.0 is the release SysMVP started from, measured with the same suite. The numbers
come from [`conformance/`](conformance/README.md): it runs the pilot as the reference, CI
compares every pull request with the versioned baseline, and a pull request that adds a
divergence fails. What is left, and the few cases where the pilot itself is wrong, is in
[`planning/FORK_PHASE_1.md`](planning/FORK_PHASE_1.md).

### Compared with other free SysML v2 tools

The same suite, run on 2026-12-19 against the tools you can install for free in VS Code, with the
OMG pilot (`jupyter-sysml-kernel` 0.64.0) as the judge. A finding counts when it is on the same line
as the pilot's error (±1), at the severity shown.

| Tool | Pilot Xpect errors reported as errors (of 254) | New mutants reported as errors (of 96) | Valid files with a false error (of 422) |
| --- | ---: | ---: | ---: |
| **SysMVP** (main) | **249** | 94 | **2** |
| Spec42 0.65.1 | 79 | 39 | 22 |
| Sysmantic 0.6.0 | 194 | 50 | 4 |
| Syside Editor 0.11.3 ¹ | 180 | **95** | 35 ² |
| Aliot SysML v2 0.60.1 | 157 | 92 | 8 |
| SysML v2.0 Language Support (LSP 0.51.0) | 48 | 39 | 11 |

- SysMVP was fixed against the pilot's Xpect tests and corpus, so it plays at home in the first
  column. The mutants were made for this comparison: copies of valid models with one injected
  defect each (a misspelt type name, a missing `;`, a usage typed by the wrong kind of definition,
  a swapped direction), judged by the pilot. No tool was tuned on them, though SysMVP already knew
  these kinds of error.
- Sysmantic and Spec42 see almost every mutant, but report unresolved names and some typing errors
  as warnings where the pilot reports errors.
- ¹ Syside's language server ran without a licence key. ² Syside applies some rules more strictly
  than the pilot (name shadowing, redefinition direction), so not all of these are mistakes.
- Valid files: the OMG corpus (255), the pilot's Xpect files without errors (83) and 84 private models.

### Blind battery

A separate task wrote 126 pairs of SysML v2 files (one rule violation and a valid twin each)
straight from the specification and the OMG introduction slides, without reading SysMVP's code or
running any tool. The pilot confirms 113 of them. A pair counts when the tool reports an error on
the violation and no error on the twin.

| Tool | Pairs right (of 113) |
| --- | ---: |
| **SysMVP** (main 81b49c2) | **96** |
| Sysmantic 0.6.0 | **96** |
| Syside Editor 0.11.3 | 90 |
| Aliot SysML v2 0.60.1 | 74 |
| SysML v2.0 Language Support (LSP 0.51.0) | 20 |
| Spec42 0.65.1 | 19 |

SysMVP was measured before the fixes this battery prompted. With them (#32, #34) it gets 113 of
113, a number that is no longer blind. In the blind measurement, SysMVP leads on rules from the
normative text (26 of 27) and trails Sysmantic and Syside on the specification's OCL constraints
(51 of 66, against 61 and 62). Method, the rules SysMVP still misses
and a third, spec-written battery: [docs/testing/TOOL-COMPARISON.md](docs/testing/TOOL-COMPARISON.md).

## Views

Declare a view in the model and SysMVP draws it with the SysML v2 graphical notation, in a
light or dark theme. Turn any view to read top to bottom or left to right, click an element to
jump to its declaration, and export the view as SVG.

### Interconnection View

Parts, ports, flows with the items they carry, and interfaces, nested as in the model.

<p align="center">
  <img src="vscode/media/marketplace/interconnection-view-light.png" alt="Interconnection View of a solar pump station, read top to bottom: parts, ports, flows with their items, and an interface" width="760">
</p>

### Requirements

Doc, subject, constraints, `satisfy`, `verify` and derivation.

<p align="center">
  <img src="vscode/media/marketplace/requirements-view-light.png" alt="Requirements of an electric kettle with their constraints and satisfy and verify links" width="880">
</p>

### State Transition View

Nested and parallel states with triggers, guards and effects.

<p align="center">
  <img src="vscode/media/marketplace/state-transition-view-light.png" alt="Order lifecycle state machine" width="565">
</p>

### Action Flow View

Actions with their parameters, successions, control nodes, flows between parameters and bindings to
the owner's parameters, here read top to bottom.

<p align="center">
  <img src="vscode/media/marketplace/action-flow-view-light.png" alt="Action Flow View of an order fulfilment, read top to bottom: an accept action, fork and join, a guarded decision, flows between parameters, bindings to the owner's parameters and a send action" width="886">
</p>

### Use cases

Actors, subjects, objectives and `include`.

<p align="center">
  <img src="vscode/media/marketplace/use-case-view-light.png" alt="Bike rental use cases with riders, docks and a payment provider" width="880">
</p>

### Grid View

A traceability matrix from two `expose` statements, with the gaps left visible.

<p align="center">
  <img src="vscode/media/marketplace/grid-view-light.png" alt="Requirements-to-design matrix of the kettle" width="653">
</p>

The General View covers definitions, usages, specialization and compartments. Press `/` in the
Views panel to search every view by name, package or kind, pin the ones you use, or let the
panel follow the cursor.

## Install

1. Download the `.vsix` for your system from the
   [latest release](https://github.com/ChristianCFranca/sysmvp/releases/latest): `win32-x64`
   for Windows, `linux-x64` for Linux, `darwin-arm64` for a Mac with Apple silicon, `darwin-x64`
   for an Intel Mac.
2. In VS Code open **Extensions**, click **···** at the top, choose **Install from VSIX...** and
   pick the file. Or in a terminal: `code --install-extension sysmvp-<version>-<platform>.vsix`.
3. Open a folder with `.sysml` or `.kerml` files. Errors show as you type. Click the **V** in the
   activity bar, or run **SysMVP: Open Views**, to see the views; **Get Started** in the same
   side bar walks you through the rest.

Nothing to configure: the language server and the SysML standard library come inside the
package, and nothing leaves your machine.

## Command line

The same engine runs outside the editor, for CI or scripts. The binary keeps upstream's name,
`spec42`:

```sh
spec42 check path/to/model        # diagnostics for a folder, exit code 1 on errors
spec42 diagram path/to/model --view Package::structureView -o structure.svg
```

Each release also ships the binary on its own for every platform.

## Repository

| Path | What it is |
| --- | --- |
| [`FORK.md`](FORK.md) | How SysMVP differs from upstream Spec42, how it syncs, rules for pull requests. |
| `crates/` | The Rust language server, CLI and semantic engine, plus the `views` crate. |
| `vscode/` | The VS Code extension. `vscode/view-renderer` draws the views, `vscode/src/forkView` hosts them. |
| `conformance/` | The differential suite against the OMG pilot and its baselines. |
| `vendor/sysml-v2-parser` | The parser, vendored so parser fixes ship with the checks that need them. |
| [`brand/`](brand/README.md) | Logo, icon, colours and how to use them. |
| `planning/` | Open work. |
| `docs/` | Upstream's user and reference documentation; differences are in `FORK.md`. |

To build from source, see [DEVELOPMENT.md](DEVELOPMENT.md).

## Thanks

SysMVP stands on [Spec42](https://github.com/elan8/spec42) by Elan8. Its language server,
semantic engine and command line are the foundation everything here is built on, and most of
the code in this repository is theirs. Thank you for building it in the open and under a licence
that made this project possible. SysMVP follows upstream by merge (see `FORK.md`), is a personal
project, and is not affiliated with Elan8.

The OMG [SysML v2 pilot implementation](https://github.com/Systems-Modeling/SysML-v2-Pilot-Implementation)
is the reference every check here is measured against. It is downloaded and run only as a test
oracle; none of its code is in this repository.

## Licence

MIT, see [LICENSE](LICENSE). The embedded SysML standard library and the bundled third-party
components keep their own licences; see [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
