#!/bin/bash
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
cd "$src/../../.."
export CARGO_TARGET_DIR=$PWD/target/ghcn-rs POLARS_MAX_THREADS=1 RAYON_NUM_THREADS=8
cd docs/work-packages/20261230-ghcn-rain-rebuild/raw
cp "$src/extract.rs" code/src/bin/recover.rs
cargo run --manifest-path code/Cargo.toml --locked --release --bin recover
