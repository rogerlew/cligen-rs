#!/bin/bash
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
old=$src/../rain-grading
cd "$src/../../.."
export CARGO_TARGET_DIR=$PWD/target/ghcn-rs
cd docs/work-packages/20261230-ghcn-rain-fallback/raw
# Bind only the masked gauges, ERA5 reader and fixed storm member. Omit the
# daily-control pool and all production entry points.
sed -n '2,44p;46,50p;52,74p;84,86p;88,/^\/\/ Route 0/p' "$old/model.rs" |sed '/^\/\/ Route 0/d' >code/examples/shared.rs
sed -n '/^{$/,/^} >code\/examples\/draw.rs/p' "$old/fit.sh" |bash -eu
cp "$src/fallback.rs" code/examples/
cargo test --manifest-path code/Cargo.toml --release --locked --example fallback
cargo build --manifest-path code/Cargo.toml --release --locked --example fallback
