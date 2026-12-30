#!/bin/bash
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
fb=$src/../rain-fallback
old=$src/../rain-grading
cd "$src/../../.."
export CARGO_TARGET_DIR=$PWD/target/ghcn-rs
cd docs/work-packages/20261230-ghcn-rain-confirm/raw
# Reuse the exact source binding and replace only the cohort-size guard.
sed -n '/^sed -n /p' "$fb/build.sh" | bash -eu -c 'old=$1; source /dev/stdin' _ "$old"
sed 's/rows.len() == 1077/rows.len() == 698/' "$fb/fallback.rs" > code/examples/fallback.rs
cargo test --release --manifest-path code/Cargo.toml --locked --example fallback
cargo run --release --manifest-path code/Cargo.toml --locked --example fallback > fit.csv
