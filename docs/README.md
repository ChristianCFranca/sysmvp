# Spec42 Documentation

Reference docs inherited from upstream [Spec42](https://github.com/elan8/spec42). They describe
upstream's behavior; what the fork changes (its own Views panel, Grid View, stricter validation,
removed features) is in [`FORK.md`](../FORK.md) and the [README](../README.md).

## User docs

| Topic | Document |
| --- | --- |
| Getting started | [user/GETTING-STARTED.md](user/GETTING-STARTED.md) |
| Supported product workflows | [user/SUPPORTED-WORKFLOWS.md](user/SUPPORTED-WORKFLOWS.md) |
| Diagram view | [user/DIAGRAM-VIEW.md](user/DIAGRAM-VIEW.md) |
| Model tree | [user/MODEL-TREE.md](user/MODEL-TREE.md) |
| Traceability Tree | [user/TRACEABILITY-TREE.md](user/TRACEABILITY-TREE.md) |
| Libraries & dependencies | [user/LIBRARIES.md](user/LIBRARIES.md) |
| Examples | [user/EXAMPLES.md](user/EXAMPLES.md) |
| Calculation expressions and evaluation limits | [user/CALCULATION-EXPRESSIONS.md](user/CALCULATION-EXPRESSIONS.md) |
| Validation and diagnostics | [user/VALIDATION.md](user/VALIDATION.md) |
| Troubleshooting | [user/TROUBLESHOOTING.md](user/TROUBLESHOOTING.md) |
| AI assistants, MCP, and VS Code LM Tools | [user/AI-ASSISTANTS.md](user/AI-ASSISTANTS.md) |

## Contributor docs

| Topic | Document |
| --- | --- |
| Development workflow and tests | [../DEVELOPMENT.md](../DEVELOPMENT.md) |
| 1.0 product definition | [ROADMAP.md](ROADMAP.md) |
| Specification rules the OMG pilot does not check, and how SysMVP decides them | [spec-interpretations.md](spec-interpretations.md) |
| Normative statements (prose and grammar rules) | [../specifications/README.md](../specifications/README.md#normative-statements) |

## Architecture and API

| Topic | Document |
| --- | --- |
| System architecture (authorities, services, crate map) | [../design.md](../design.md) |
| Semantic core contracts | [architecture/SEMANTIC_CORE_ARCHITECTURE.md](architecture/SEMANTIC_CORE_ARCHITECTURE.md) |
| Read-only HTTP API | [api/README.md](api/README.md) |

## Generated reference

| Topic | Document |
| --- | --- |
| Conformance matrix | [reference/CONFORMANCE-MATRIX.md](reference/CONFORMANCE-MATRIX.md) (from [conformance-metadata.json](reference/conformance-metadata.json)) |
| SysML/KerML textual syntax inventory | [reference/TEXTUAL-SYNTAX-INVENTORY.md](reference/TEXTUAL-SYNTAX-INVENTORY.md) (`scripts/generate-textual-syntax-inventory.mjs`) |
| SysML notation inventory | [reference/SYSML-NOTATION-INVENTORY.md](reference/SYSML-NOTATION-INVENTORY.md) (`scripts/generate-notation-inventory.mjs`) |
| What's included (Spec42 + bundled library versions) | [reference/WHATS-INCLUDED.md](reference/WHATS-INCLUDED.md) (`scripts/sync-docs-meta.mjs`) |
| Domain libraries (KPAR package/file tree) | [reference/DOMAIN-LIBRARIES.md](reference/DOMAIN-LIBRARIES.md) (`scripts/sync-docs-meta.mjs`) |
