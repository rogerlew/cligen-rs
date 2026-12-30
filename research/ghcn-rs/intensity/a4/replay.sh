#!/bin/bash
# Run from the repository root after A3.
set -euo pipefail
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target/ghcn-rs}"
export POLARS_MAX_THREADS=1
export PATH="$PWD/docs/work-packages/20261226-ghcn/raw/hourly/national/bin:$PATH"
src=$PWD/research/ghcn-rs/intensity/a4
pkg=$PWD/docs/work-packages/20261230-station-alpha-a4
meta=$PWD/docs/work-packages/20261229-hourly-peaks-i2/artifacts/us.csv
bash "$src/preflight.sh"
rustfmt --edition 2024 --check research/ghcn-rs/src/bin/ghcn-alpha-a2.rs
args=(--locked --release --manifest-path research/ghcn-rs/Cargo.toml --bin ghcn-alpha-a2)
cargo test "${args[@]}"
cargo clippy "${args[@]}" -- -D warnings
cargo build "${args[@]}"
bin=$CARGO_TARGET_DIR/release/ghcn-alpha-a2
cd "$pkg/raw"
(cd nested && time "$bin" "$meta" --depth-models)
duckdb -csv < "$src/prepare.sql" > prepare.log
cmp support.csv ../artifacts/support.csv
time "$bin" "$meta" --dispersion
duckdb -csv < "$src/score.sql" > score.log
for name in metrics.csv spread.csv stations.csv; do
    cmp "$name" "../artifacts/$name"
done
