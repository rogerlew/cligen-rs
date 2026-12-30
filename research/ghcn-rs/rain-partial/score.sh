#!/bin/bash
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
cd "$src/../../.."
export CARGO_TARGET_DIR=$PWD/target/ghcn-rs
cd docs/work-packages/20261230-ghcn-rain-partial/raw
cp "$src/score.rs" code/examples/score.rs
cargo test --locked --manifest-path code/Cargo.toml --release --example score
cargo build --locked --manifest-path code/Cargo.toml --release --example score
cd "$1"
"$CARGO_TARGET_DIR/release/examples/score"
