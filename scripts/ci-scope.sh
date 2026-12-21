#!/usr/bin/env bash
# Decide how much of CI a set of changed files needs.
#
# Reads repository paths from standard input, one per line, and prints `docs-only` when every path
# is prose or an image that no build, test or generator reads. Prints `full` otherwise, including
# for an empty list, so an unknown path always runs everything.
#
# Keep out of the list any document that a check reads: docs/generation (the generator ABI
# contract), docs/reference (generated inventories and their inputs), planning (a syntax guardrail
# test), and everything under crates, tests, conformance, vendor and tools.
set -euo pipefail

scope=full
while IFS= read -r path || [[ -n "$path" ]]; do
  case "$path" in
    "") continue ;;
    README.md | CHANGELOG.md | vscode/README.md) ;;
    brand/* | vscode/media/marketplace/*) ;;
    docs/README.md | docs/ROADMAP.md | docs/spec-interpretations.md) ;;
    docs/architecture/*.md | docs/history/*.md | docs/testing/*.md | docs/user/*.md) ;;
    *)
      echo full
      exit 0
      ;;
  esac
  scope=docs-only
done
echo "$scope"
