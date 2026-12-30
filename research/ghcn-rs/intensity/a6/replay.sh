#!/bin/bash
# Development only. No validation task here. Run from repository root.
set -euo pipefail
root=$PWD
export PATH="$root/docs/work-packages/20261226-ghcn/raw/hourly/national/bin:$PATH"
export POLARS_MAX_THREADS=1
src=$root/research/ghcn-rs/intensity/a6
raw=$root/docs/work-packages/20261230-station-alpha-a6/raw
bash "$src/inputs.sh"
(cd "$src/../a1"
 export CARGO_TARGET_DIR=$root/target
 cargo fmt --check
 cargo clippy --release --locked --all-targets -- -D warnings
 cargo test --release --locked
 cargo build --release --locked)
export CARGO_TARGET_DIR=$root/target/ghcn-rs
rustfmt --edition 2024 --check research/ghcn-rs/src/bin/ghcn-alpha-a2.rs
args=(--locked --release --manifest-path research/ghcn-rs/Cargo.toml --bin ghcn-alpha-a2)
cargo test "${args[@]}"
cargo clippy "${args[@]}" -- -D warnings
cargo build "${args[@]}"
"$root/target/release/station-alpha-a1" forward-early "$raw" "$raw"
(
 cd "$raw"
 duckdb -csv < "$src/prepare.sql" > prepare.log
 shasum -a256 --quiet -c ../artifacts/inputs.sha256
 cmp inventory.csv ../artifacts/inventory.csv
 cmp sites.csv ../artifacts/sites.csv
 time "$CARGO_TARGET_DIR/release/ghcn-alpha-a2" --transfer
 shasum -a256 -c ../artifacts/forecast.sha256
 duckdb -csv < "$src/score.sql" > score.log
 for f in stations.csv metrics.csv wins.csv folds.csv;do cmp "$f" "../artifacts/$f";done
)
bash "$src/support.sh"
cd "$raw"
for f in ghcn.csv snotel.csv precision.csv gauge.csv;do cmp "$f" "../artifacts/$f";done
