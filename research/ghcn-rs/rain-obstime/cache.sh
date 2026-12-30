#!/bin/bash
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
cd "$src/../../.."
export CARGO_TARGET_DIR=$PWD/target/ghcn-rs
cd docs/work-packages/20261230-ghcn-rain-obstime/raw
cp prior/code/Cargo.{toml,lock} code/
cp "$src/cache.rs" code/examples/
cargo run --release --locked --manifest-path code/Cargo.toml --example cache
