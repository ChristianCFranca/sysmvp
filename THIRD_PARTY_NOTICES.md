# Third-party notices

## SysML v2 standard library (`sysml.library`)

SysMVP embeds the textual normative SysML/KerML standard library from the
[SysML v2 Release](https://github.com/Systems-Modeling/SysML-v2-Release) repository
(pinned release tag in `config/standard-library.json`), under the terms described in that repository’s
`LICENSE` (GNU Lesser General Public License v3.0 / related notices).

The embedded artifact contains only the `sysml.library/` tree from that release, repacked at build time.

## elkrs (native diagram layout)

The `crates/diagram_layout` native layout boundary, headless export through
`crates/diagram_draw`, and `crates/lsp_server`'s `sysmvp/layout` and `sysmvp/draw`
requests (#119, #176)
depend on the public `elan8/elkrs` repository at revision
`84f95ae55688fe1e0d269d3a5080edf61b218c87`.

As of #119, `diagram_layout` is a plain (non-feature-gated) `lsp_server` dependency. `crates/server`
(the single `sysmvp` binary that is both the CLI/MCP host and, via its own plain, non-optional
dependency on `lsp_server`, the language server the VS Code extension bundles) normally depends on
`lsp_server` to launch it, so `elkrs` is linked into every default build of `sysmvp` -- confirmed
via `cargo tree -p server -i elkrs`, which shows `elkrs -> diagram_layout -> lsp_server -> server`
with no feature gate or dev-dependency edge on that path.

`elkrs` 0.1.1 is distributed under the Apache License 2.0. The public repository records that its
history was recovered from the crates.io package with SHA-256
`a0aa6d17007599c4bb42b342b55148832289bc8c7e41d83f01b19af1ef363de4`; its ELK 0.11.0 oracle,
tools, and golden corpus were subsequently rebuilt independently. Apache-2.0 is suitable for use by
this MIT-licensed project provided its license and attribution notices accompany any distributed
binary that incorporates it. This notice is that attribution for the repository/source
distribution; no automated check yet verifies a packaged VSIX itself carries it -- that is a
follow-up, not something #119 adds speculatively.

## SysML v2 parser (`vendor/sysml-v2-parser`)

The fork vendors [elan8/sysml-v2-parser](https://github.com/elan8/sysml-v2-parser) (MIT, Copyright
(c) 2026 elan8) at the revision recorded in `vendor/upstream.toml`, plus the fork's own commits. Its
license is `vendor/sysml-v2-parser/LICENSE`.

## Example models (`examples`)

The example models come from [elan8/sysml-examples](https://github.com/elan8/sysml-examples) (MIT,
Copyright (c) 2026 Elan8) at revision `708d1398bad1cf8afee7df77b2159f4704fd62a0`, with changes made here. Their license is
`examples/LICENSE`.

## The fork's view renderer (`vscode/view-renderer`)

The fork's Views panel bundles these packages into `media/fork-view/` of the VS Code extension.
`vscode/scripts/build-fork-view-webview.js` copies each license into `media/fork-view/licenses/`.

| Component | License | Source |
| --- | --- | --- |
| elkjs 0.12.2 (graph layout) | EPL-2.0 OR GPL-3.0-or-later | [kieler/elkjs](https://github.com/kieler/elkjs) |
| opentype.js 1.3.4 (text measurement) | MIT | [opentypejs/opentype.js](https://github.com/opentypejs/opentype.js) |
| IBM Plex Sans and IBM Plex Mono fonts, via @fontsource | SIL Open Font License 1.1 | [IBM/plex](https://github.com/IBM/plex) |
