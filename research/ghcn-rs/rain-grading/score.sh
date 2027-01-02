#!/bin/bash
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
cd "$src/../../.."
export CARGO_TARGET_DIR="$PWD/target/ghcn-rs"
cd docs/work-packages/20261230-ghcn-rain-grading/raw
mkdir -p scores
cp "$src/score.rs" code/examples/
cargo run --locked --manifest-path code/Cargo.toml --release --example score
duckdb -bail :memory: < "$src/report.sql"
