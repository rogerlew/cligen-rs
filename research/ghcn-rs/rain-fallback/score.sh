#!/bin/bash
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
cd "$src/../../.."
export CARGO_TARGET_DIR="$PWD/target/ghcn-rs"
cd docs/work-packages/20261230-ghcn-rain-fallback/raw
cp "$src/evaluate.rs" code/examples/
cargo build --release --manifest-path code/Cargo.toml --locked --example evaluate
cd "$1"
"$CARGO_TARGET_DIR/release/examples/evaluate" "$1"
