# Spec42 Fork

A SysML v2 and KerML editor for VS Code, built on [Spec42](https://github.com/elan8/spec42) by
Elan8. The fork keeps Spec42's language server, validation engine and CLI, and adds its own view
renderer, a traceability Grid View and a conformance suite that checks the engine against the OMG
pilot implementation.

The fork is a personal project. It is not published on the VS Code Marketplace and is not
affiliated with Elan8.

![Interconnection view of a web shop drawn by the fork's renderer](vscode/media/marketplace/interconnection-view.png)

## What the fork adds

- **Its own view renderer.** Views declared in the model are drawn with ELK and SVG in a light or
  dark theme, following the SysML v2 graphical notation: General, Interconnection, Action Flow and
  State Transition views, use cases with actors and subjects, and requirements with their
  compartments. The Views panel has a view picker, can follow the cursor, and exports SVG.
- **A traceability Grid View.** A `GridView` with two `expose` statements becomes a matrix: the
  first expose gives the rows, the second the columns, and `satisfy`, `#derivation` and other
  relationships fill the cells. Elements without a trace stay visible as gaps. Exports CSV and SVG.
- **Conformance against the OMG pilot.** `conformance/` runs the pilot implementation as an oracle
  over the OMG corpus and the Xpect validation tests. CI compares every pull request with a
  versioned baseline and fails on any new divergence. See
  [`conformance/README.md`](conformance/README.md).
- **Stricter validation.** Names that do not resolve are errors, as in the pilot. The parser is
  vendored in `vendor/sysml-v2-parser` so parser fixes and the checks that use them ship together.

What the fork leaves out of upstream: Doc42/ModelApps, the Examples panel, the Zed extension, the
GitHub Action and the documentation site. Upstream's own Views panel is still there behind the
`spec42.views.showOriginal` setting.

## Views

| Interconnection View | State Transition View |
| --- | --- |
| ![Parts, ports and connections of a web shop](vscode/media/marketplace/interconnection-view.png) | ![Order lifecycle state machine](vscode/media/marketplace/state-transition-view.png) |
| **Use cases** | **Grid View (traceability)** |
| ![Drone use cases with pilot and subject](vscode/media/marketplace/use-case-view.png) | ![Requirements-to-design matrix](vscode/media/marketplace/grid-view.png) |

![Checkout action flow](vscode/media/marketplace/action-flow-view.png)

The images come from the `examples/` web shop and drone models and from the fork's own test model
in `vscode/view-renderer/test/models/grid`.

## Install

There is no Marketplace build. Install a `.vsix` from the
[Releases](https://github.com/ChristianCFranca/spec42/releases) page, or build one from source
(see [DEVELOPMENT.md](DEVELOPMENT.md)). In VS Code: **Extensions**, then **...**, then
**Install from VSIX...**. Then open a folder with `.sysml` or `.kerml` files and run
**Spec42: Open Views**.

Settings keep upstream's `spec42.*` names. The fork's own settings are `spec42.views.theme`,
`spec42.views.showOriginal` and `spec42.sidebar.showOriginal`.

## Repository

| Path | What it is |
| --- | --- |
| [`FORK.md`](FORK.md) | How the fork differs from upstream, how to sync with it, rules for pull requests. |
| `crates/` | The Rust language server, CLI and semantic engine (from upstream), plus the `views` crate. |
| `vscode/` | The VS Code extension. `vscode/view-renderer` is the fork's renderer, `vscode/src/forkView` its panel. |
| `conformance/` | The differential suite against the OMG pilot and its baselines. |
| `vendor/sysml-v2-parser` | The vendored parser. |
| `planning/` | Open work for the fork. |
| `docs/` | Upstream's user and reference documentation. It describes upstream behavior; differences are in `FORK.md`. |

## Credits and license

Spec42 is developed by [Elan8](https://github.com/elan8/spec42), and most of this repository is
their work. The fork follows upstream by merge (see `FORK.md`).

MIT, see [LICENSE](LICENSE). The embedded SysML standard library and the bundled third-party
components have their own licenses; see [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
