#!/usr/bin/env bash
# Local CI for the FoodScope Rust server: format check, clippy (warnings are errors),
# tests, and a release build. Run from any directory:
#   bash server/scripts/ci.sh
# --locked keeps Cargo.lock authoritative, so a stale lock file fails the run.
set -euo pipefail

cd "$(dirname "$0")/.."

echo "==> cargo fmt --check"
cargo fmt --all -- --check

echo "==> cargo clippy --all-targets -- -D warnings"
cargo clippy --locked --all-targets -- -D warnings

echo "==> cargo test"
cargo test --locked

echo "==> cargo build --release"
cargo build --release --locked

echo "ci: all checks passed"
