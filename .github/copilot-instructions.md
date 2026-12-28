# SysMVP / SysML v2 modeling (Copilot)

This repository uses **SysMVP** for SysML v2 and KerML. Follow these rules when editing or generating models.

## Language and structure

- Prefer **packages** at the root of `.sysml` files; nest `part def` / `part usage` inside packages unless the file is intentionally a single-package document.
- Use **SysML v2 textual notation** only; do not invent KerML/SysML v1 syntax.
- After substantive edits, validate with CLI `sysmvp check` on the file or directory (or the VS Code `#sysmvpCheck` tool).

## Diagnostics and fixes

- Use diagnostic **`code`** fields from the validation report; do not guess fixes from message text alone.
- For code meaning and typical fixes, run `sysmvp explain-diagnostic --code <code>` (and optional `--path` / `--line`), or the VS Code `#sysmvpExplainDiagnostic` tool.
- If many diagnostics are `unresolved_type_reference`, `unresolved_import_target`, or `missing_library_context`, run `sysmvp doctor` (or `#sysmvpDoctor`) before changing model text.

## Libraries and workspace

- Models that import `ScalarValues`, `ISQ`, or other standard packages need the SysMVP **bundled standard library** or explicit `--stdlib-path`.
- Multi-file workspaces: pass **`--workspace-root`** to `sysmvp check` when validating a single file.
- Configure extra libraries via `sysmvp.libraryPaths` (VS Code) or CLI `--library-path`.

## What not to do

- Do not assume Copilot’s `@workspace` index understands SysML semantics.
- Do not “fix” parse errors by deleting valid spec-aligned structure without re-running validation.
- Do not commit secrets or local absolute paths into shared models.

See [docs/user/AI-ASSISTANTS.md](../docs/user/AI-ASSISTANTS.md) for CLI and VS Code tool details.
