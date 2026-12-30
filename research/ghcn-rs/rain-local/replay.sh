#!/bin/bash
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
cd "$src/../../.."
export PATH=$PWD/docs/work-packages/20261226-ghcn/raw/hourly/national/bin:$PATH CARGO_TARGET_DIR=$PWD/target/ghcn-rs
bash "$src/init.sh"
cd docs/work-packages/20261230-ghcn-rain-local/raw
for example in model score bootstrap;do
 cargo test --locked --release --manifest-path code/Cargo.toml --example "$example"
done
cargo build --locked --release --manifest-path code/Cargo.toml --example model --example score --example bootstrap
time "$CARGO_TARGET_DIR/release/examples/model" > fits.csv
time "$CARGO_TARGET_DIR/release/examples/score"
time duckdb -list -bail :memory: < "$src/report.sql"
time "$CARGO_TARGET_DIR/release/examples/bootstrap" > ../artifacts/paired.csv
