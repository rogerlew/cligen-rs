#!/bin/bash
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
cd "$src/../../.."
export CARGO_TARGET_DIR=$PWD/target/ghcn-rs PATH=$PWD/docs/work-packages/20261226-ghcn/raw/hourly/national/bin:$PATH POLARS_MAX_THREADS=1 RAYON_NUM_THREADS=8
cd docs/work-packages/20261230-ghcn-rain-rebuild/raw
cp "$src/prepare.rs" code/src/bin/prepare.rs
for p in daily.parquet excluded.csv donors.parquet;do ln -sfn "baseline/$p" .;done
for p in clusters.csv extremes.csv;do cp "baseline/../artifacts/$p" ../artifacts/;done
duckdb -list -bail < "$src/budgets.sql"
cargo run --manifest-path code/Cargo.toml --locked --release --bin prepare
