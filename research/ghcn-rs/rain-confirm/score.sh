#!/bin/bash
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
cd "$src/../../.."
export CARGO_TARGET_DIR=$PWD/target/ghcn-rs
cd docs/work-packages/20261230-ghcn-rain-confirm/raw
cp "$src/score.rs" code/examples/score.rs
cargo run --release --manifest-path code/Cargo.toml --locked --example score
