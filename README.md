<picture>
  <source media="(prefers-color-scheme: dark)" srcset="brand/readme-banner-dark.png">
  <img src="brand/readme-banner-light.png" alt="SysMVP: SysML v2 Models, Views and Pilot-checked. Validation that agrees with the OMG pilot, as you type; views drawn with the SysML v2 graphical notation." width="100%">
</picture>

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
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="vscode/media/marketplace/validation-dark.png">
    <img src="vscode/media/marketplace/validation-light.png" alt="A pump station model in the editor with seven errors underlined and listed in the Problems panel">
  </picture>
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
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="vscode/media/marketplace/conformance-dark.png">
    <img src="vscode/media/marketplace/conformance-light.png" alt="Of 254 errors the OMG pilot reports in its validation tests, SysMVP reports 249 as errors on the same line, 2 as warnings and misses 3. On 255 valid corpus files it gives 1 false error and 14 false warnings." width="880">
  </picture>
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

## Views

Declare a view in the model and SysMVP draws it with the SysML v2 graphical notation, in a
light or dark theme. Click an element to jump to its declaration; export any view as SVG.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="vscode/media/marketplace/interconnection-view-dark.png">
    <img src="vscode/media/marketplace/interconnection-view-light.png" alt="Interconnection View of a solar pump station: parts, ports, flows with their items, and an interface">
  </picture>
</p>

<table>
<tr>
<td width="50%"><b>Requirements</b>: doc, subject, constraints, <code>satisfy</code>, <code>verify</code> and derivation.<br><br>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="vscode/media/marketplace/requirements-view-dark.png">
  <img src="vscode/media/marketplace/requirements-view-light.png" alt="Requirements of an electric kettle with their constraints and satisfy and verify links">
</picture></td>
<td width="50%"><b>State Transition View</b>: nested and parallel states, triggers, guards and effects.<br><br>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="vscode/media/marketplace/state-transition-view-dark.png">
  <img src="vscode/media/marketplace/state-transition-view-light.png" alt="Order lifecycle state machine">
</picture></td>
</tr>
<tr>
<td><b>Use cases</b>: actors, subjects, objectives and <code>include</code>.<br><br>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="vscode/media/marketplace/use-case-view-dark.png">
  <img src="vscode/media/marketplace/use-case-view-light.png" alt="Bike rental use cases with riders, docks and a payment provider">
</picture></td>
<td><b>Grid View</b>: a traceability matrix from two <code>expose</code> statements, gaps left visible.<br><br>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="vscode/media/marketplace/grid-view-dark.png">
  <img src="vscode/media/marketplace/grid-view-light.png" alt="Requirements-to-design matrix of the kettle">
</picture></td>
</tr>
</table>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="vscode/media/marketplace/action-flow-view-dark.png">
    <img src="vscode/media/marketplace/action-flow-view-light.png" alt="Action Flow View of a checkout pipeline with its parameters and successions">
  </picture>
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
