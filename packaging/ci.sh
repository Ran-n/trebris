#!/usr/bin/env bash
# ------------------------------------------------------------------------------
#+ Authors: 	Ran# <ran.hash@proton.me>
#+ Created: 	2026/12/26 20:59:25.662833
#+ Revised: 	2026/12/27 04:47:12.100257
# ------------------------------------------------------------------------------


# Every check, runnable on this PC: `bash packaging/ci.sh` for all, or one part: scripts, rust, web.
set -euo pipefail
cd "$(dirname "$0")/.."

rust() {
  cargo fmt --check
  cargo clippy --workspace --all-targets -- -D warnings
  cargo clippy -p trebris --features desktop -- -D warnings
  cargo clippy -p trebris --features web --target wasm32-unknown-unknown -- -D warnings
  cargo test --workspace
  cargo audit  # known vulnerabilities in Cargo.lock; cargo install cargo-audit --version 0.22.2 --locked
}

scripts() {
  uvx ruff@0.14.9 check packaging tests
  uvx ruff@0.14.9 format --check packaging tests
  # it freezes the Android app on its first screen, and nowhere else (crates/ui/shared/src/parts/language.rs)
  if git grep -nE 'onmounted *:' -- 'crates/*.rs'; then
    echo "no onmounted: it stops the Android app" >&2
    return 1
  fi
}

web() {
  local samples=target/samples
  mkdir -p "$samples"
  cargo run -q -p trebris-sample -- "$samples/sample.txt"
  cargo run -q -p trebris-sample -- "$samples/sample-gl.txt" gl
  (cd crates/app/trebris && dx build --platform web)
  # Playwright's own browser: starting the installed Edge from a script crashes Windows 10
  uv run --no-project --with playwright playwright install --only-shell chromium
  uv run --no-project --with playwright python tests/web/flow.py target/dx/trebris/debug/web/public "$samples" "$@"
}

case "${1:-all}" in
  all) scripts; rust; web ;;
  scripts) scripts ;;
  rust) rust ;;
  web) shift; web "$@" ;;
  *) echo "unknown part: $1 (scripts, rust, web)" >&2; exit 2 ;;
esac
