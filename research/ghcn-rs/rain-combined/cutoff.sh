#!/bin/bash
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
cd "$src/../../.."
export CARGO_TARGET_DIR=$PWD/target/ghcn-rs
cd docs/work-packages/20261230-ghcn-rain-combined/raw
mkdir -p shifted
sed '/^fn sum(/,$d' code/examples/shared.rs > code/examples/reader.rs
sed -n '/^fn constrain(/,/^}/p' "$src/../rain-grading/model.rs" > code/examples/constraint.rs
cp "$src/cutoff.rs" code/examples/
cargo test --manifest-path code/Cargo.toml --locked --release --example cutoff
cargo run --manifest-path code/Cargo.toml --locked --release --example cutoff > cutoff.csv
