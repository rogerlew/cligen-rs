#!/bin/bash
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
cd "$src/../../.."
export CARGO_TARGET_DIR=$PWD/target/ghcn-rs
cd docs/work-packages/20261230-ghcn-rain-combined/raw
cp "$src"/{model,score,bootstrap}.rs code/examples/
cp "$src/../src/rng.rs" code/src/
cp ../../20261230-ghcn-rain-partial/raw/code/examples/shared.rs code/examples/
# Reuse controls, grid alignment and C5 unchanged.
sed -n '/^fn chunk(/,/^fn run(/{ /^fn run(/!p; }' "$src/../rain-grading/model.rs" > code/examples/controls.rs
sed -n '1,/^fn run(/{ /^fn run(/!p; }' "$src/../rain-local/model.rs" |sed '/^const MODELS:/d;/^const WIDTHS:/d' > code/examples/base.rs
cargo test --release --locked --manifest-path code/Cargo.toml --example model
cargo build --release --locked --manifest-path code/Cargo.toml --example model
