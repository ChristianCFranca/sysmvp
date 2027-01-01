#!/usr/bin/env bash
# Run the high-signal, platform-independent portion of required CI locally.
#
# With no argument this runs the core suites sequentially (the local pre-push path). CI splits the
# same suites across parallel jobs by passing one of: lint, tests-workspace, tests-lsp,
# tests-server, snapshots, docs. Rustdoc runs only with the explicit docs suite; CI requires it
# in a separate job. Keep the cargo invocations here so local and hosted checks cannot
# silently drift apart.
#
# This script deliberately performs no downloads. Prepare the pinned library bundles with the
# repository fetch scripts before running it. CI-only packaging and cross-platform jobs remain in
# .github/workflows/ci.yml.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

SUITE="${1:-all}"
case "$SUITE" in
  all|lint|tests-workspace|tests-lsp|tests-server|snapshots|docs) ;;
  *)
    echo "usage: scripts/minici.sh [all|lint|tests-workspace|tests-lsp|tests-server|snapshots|docs]" >&2
    exit 2
    ;;
esac

step() {
  echo
  echo "==> $*"
}

require_command() {
  if ! command -v "$1" >/dev/null 2>&1; then
    echo "error: required command '$1' is not installed" >&2
    exit 2
  fi
}

require_path() {
  local path="$1"
  local preparation="$2"
  if [[ ! -e "$path" ]]; then
    echo "error: missing local CI prerequisite: $path" >&2
    echo "prepare it explicitly with: $preparation" >&2
    exit 2
  fi
}

# Build the binaries a suite runs in one cargo command. Cargo picks dependency features from the
# packages named together, so one `cargo run -p` per package compiles the resolver again for each
# feature set.
bin_dir="${CARGO_TARGET_DIR:-$root/target}/debug"

wants() {
  local name="$1"
  [[ "$SUITE" == "all" || "$SUITE" == "$name" ]]
}

needs_wasm() {
  wants lint || wants tests-workspace || wants tests-lsp || wants tests-server || wants snapshots
}

for command in cargo git node python3 rustc rustup; do
  require_command "$command"
done

if needs_wasm && ! rustup target list --installed | grep -q '^wasm32-unknown-unknown$'; then
  echo "error: the wasm32-unknown-unknown Rust target is not installed" >&2
  echo "install it explicitly with: rustup target add wasm32-unknown-unknown" >&2
  exit 2
fi

if git submodule status --recursive | grep -q '^-'; then
  echo "error: repository submodules are not initialized" >&2
  echo "initialize them explicitly with: git submodule update --init --recursive" >&2
  exit 2
fi

stdlib_version="$(node -p "require('./config/standard-library.json').version")"
domain_version="$(node -p "require('./config/libraries/domain.json').version")"

export SYSMVP_STDLIB_VERSION="$stdlib_version"
export SYSMVP_STDLIB_KPAR_DIR="${SYSMVP_STDLIB_KPAR_DIR:-$root/.cache/sysml-stdlib-kpar-$stdlib_version}"
export SYSMVP_DOMAIN_LIBRARIES_VERSION="$domain_version"
export SYSMVP_KPAR_LIBRARY_BUNDLE_DOMAIN="${SYSMVP_KPAR_LIBRARY_BUNDLE_DOMAIN:-$root/.cache/elan8-domain-libraries-$domain_version.kpar}"

require_path "$SYSMVP_STDLIB_KPAR_DIR" "bash scripts/fetch-stdlib-bundle.sh"
require_path "$SYSMVP_KPAR_LIBRARY_BUNDLE_DOMAIN" "bash scripts/fetch-kpar-libraries-bundle.sh"

build_repository_plugins() {
  step "Repository generator guests"
  # Generator tests execute the repository example guest; build it before those tests.
  scripts/build-repository-generator-plugins.sh
}

if wants lint; then
  step "Formatting"
  cargo fmt --all -- --check

  step "Workspace Clippy (all targets and features)"
  cargo clippy --workspace --all-targets --all-features -- -D warnings

  step "Dependency policy"
  require_command cargo-deny
  cargo deny check bans

  # The library_catalog build script and the product share one build of the resolver, the slowest
  # crate, only while the crates below it have the same features in both.
  shared="$(cargo tree -p kpar -e normal --prefix none -f '{p}' | awk 'NF {print $1" "$2}' | sort -u)"
  twice="$(cargo tree -p server -e normal,build -d --depth 0 --prefix none -f '{p}' \
    | awk 'NF {print $1" "$2}' | sort | uniq -d)"
  if split="$(comm -12 <(echo "$shared") <(echo "$twice"))" && [[ -n "$split" ]]; then
    echo "error: these crates are built twice, with different features, and the resolver with them:" >&2
    echo "$split" >&2
    echo "align the feature list in crates/library_catalog/Cargo.toml [build-dependencies]" >&2
    exit 1
  fi

  step "Generated configuration and contract checks"
  node scripts/sync-standard-library-config.mjs --check
  node scripts/sync-kpar-libraries-config.mjs --check
  node scripts/sync-workspace-version.mjs --check
  node scripts/generate-conformance-matrix.mjs --check
  node scripts/generate-textual-syntax-inventory.mjs --check
  node scripts/sync-generator-abi.mjs --check
  node scripts/sync-docs-meta.mjs --check
  node scripts/check-product-name.mjs
  cargo build -p diagram_product -p views -p lsp_server -p sysmvp-generator-protocol --bins --examples
  "$bin_dir/diagram_bindings" --check
  "$bin_dir/view_bindings" --check
  "$bin_dir/examples/editor_status_bindings" --check
  "$bin_dir/examples/diagram_presentation_bindings" --check

  abi_manifest="$(mktemp "${TMPDIR:-/tmp}/sysmvp-generator-abi.XXXXXX")"
  trap 'rm -f "$abi_manifest"' EXIT
  "$bin_dir/examples/abi-manifest" >"$abi_manifest"
  if ! cmp -s "$abi_manifest" docs/generation/generator-abi.json; then
    echo "error: docs/generation/generator-abi.json is stale" >&2
    diff -u docs/generation/generator-abi.json "$abi_manifest" || true
    exit 1
  fi

  step "Reference tooling"
  python3 -m unittest tools/sysml_reference/test_tools.py scripts/test_stress_publication.py scripts/test_benchmark_editor.py scripts/test_ci_scope.py scripts/test_changelog_draft.py
  python3 conformance/test_conformance.py
fi

if wants tests-workspace || wants tests-lsp || wants tests-server; then
  build_repository_plugins
fi

if wants tests-workspace; then
  step "Core workspace tests"
  export RUST_MIN_STACK=16777216
  cargo test --workspace --exclude server --exclude lsp_server

  # Fork: the vendored parser sits outside the workspace (FORK.md, "Parser vendorizado"). Its
  # grammar tests read the pinned OMG release BNF, which is fetched explicitly, never here.
  step "Vendored parser tests and snapshots"
  require_path vendor/sysml-v2-parser/sysml-v2-release/bnf \
    "bash vendor/sysml-v2-parser/scripts/fetch-sysml-v2-release.sh"
  (cd vendor/sysml-v2-parser && cargo test && cargo snapshot check)
fi

if wants tests-lsp; then
  step "Language-server tests"
  export RUST_MIN_STACK=16777216
  cargo test -p lsp_server --lib --test debt_guardrails --test parse_validation
  # Each integration test starts a server and awaits asynchronous indexing.
  # Run this suite serially so CPU contention cannot exhaust its retry budget.
  cargo test -p lsp_server --test lsp_integration -- --test-threads=1
fi

if wants tests-server; then
  step "Server library and fuzz corpus"
  export RUST_MIN_STACK=16777216
  cargo test -p server --lib
  # Cargo also builds the libfuzzer no_main binaries for this integration test. Those fail
  # to link with Windows MSVC (LNK1561); keep the seed corpus covered on Linux CI.
  rust_host="$(rustc -vV | sed -n 's/^host: //p')"
  if [[ "$rust_host" == *-windows-* ]]; then
    step "SKIP libfuzzer seed corpus on Windows ($rust_host); covered by Linux CI"
  else
    cargo test --manifest-path fuzz/Cargo.toml --test sysml_seed_corpus
  fi

  step "Generator conformance"
  scripts/build-generator-plugins.sh
  cargo build -p server -p generator_conformance -p sysmvp-snapshot --bins
  "$bin_dir/generator-conformance"
  if [[ "${CI:-false}" == "true" ]]; then
    git diff --exit-code generator-tests/golden
  fi

  # The whole integration binary, not a list of modules: it covers the generator CLI, the agent
  # CLI surfaces, the diagram smoke tests and the shipped-artifact ratchet (issue #135: the pinned
  # KPAR bundle unpacks completely and publishes with its reviewed diagnostic inventory).
  # SYSMVP_STDLIB_KPAR_DIR is already required above.
  # Most of these tests set SYSMVP_DATA_DIR and load a cold standard library behind one process-wide
  # lock; one process per test lets them run side by side.
  step "Server integration tests"
  cargo test --config "target.'cfg(all())'.runner=['python3', '$root/scripts/test-isolated.py']" \
    -p server --test integration

  step "Generator smoke test"
  "$bin_dir/sysmvp" --no-stdlib generate \
    generator-plugins/target/wasm32-unknown-unknown/release/sysmvp_example_generator.wasm \
    vscode/testFixture/workspaces/multi-file/def.sysml --output target/generator-smoke -- target=rust
  "$bin_dir/sysmvp" --no-stdlib generate \
    generator-plugins/target/wasm32-unknown-unknown/release/sysmvp_example_generator.wasm \
    vscode/testFixture/workspaces/multi-file/def.sysml --output target/generator-smoke --check -- target=rust

  # Release snapshots retain an explicit unsupported result for argument execution. Exercise
  # the same authored fixtures in debug too, where operand-scope drift is an assertion failure.
  step "Debug expression operand scopes"
  "$bin_dir/sysmvp-snapshot" check --fixture resolution/indexed_member_access.md
  "$bin_dir/sysmvp-snapshot" check --fixture resolution/indexed_geometry_expressions.md
fi

if wants snapshots; then
  # Every fixture, the curated-corpus admission (standard_library_admission.md) included. The
  # coverage report comes from the same evaluation, so the corpus runs once. The generation
  # fixtures run the conformance plugins.
  step "Semantic snapshot corpus"
  scripts/build-generator-plugins.sh
  mkdir -p target
  cargo snapshot check --report target/snapshot-report.json
fi

if [[ "$SUITE" == "docs" ]]; then
  step "Workspace documentation"
  RUSTDOCFLAGS="-D warnings" cargo doc --jobs 1 --no-deps --workspace
fi

echo
if [[ "$SUITE" == "all" ]]; then
  echo "mini CI passed"
else
  echo "mini CI suite '$SUITE' passed"
fi
