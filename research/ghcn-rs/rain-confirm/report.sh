#!/bin/bash
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
cd "$src/../../.."
export CARGO_TARGET_DIR=$PWD/target/ghcn-rs PATH=$PWD/docs/work-packages/20261226-ghcn/raw/hourly/national/bin:$PATH
cd docs/work-packages/20261230-ghcn-rain-confirm/raw
duckdb -bail :memory: < "$src/report.sql"
cp "$src/bootstrap.rs" code/examples/; cp "$src/../src/rng.rs" code/src/
cargo test --release --manifest-path code/Cargo.toml --locked --example bootstrap
cargo run --release --manifest-path code/Cargo.toml --locked --example bootstrap > ../artifacts/stations.csv
