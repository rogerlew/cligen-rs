#!/bin/bash
# Run from repository root after I2 (normalized US), A1 and A3.
set -euo pipefail
export PATH="$PWD/docs/work-packages/20261226-ghcn/raw/hourly/national/bin:$PATH"
export POLARS_MAX_THREADS=1
root=$PWD
src=$root/research/ghcn-rs/intensity/a5
pk=$root/docs/work-packages
i2=$pk/20261229-hourly-peaks-i2
pkg=$pk/20261230-station-alpha-a5
raw=$pkg/raw
mkdir -p "$raw/noaa"
bash "$src/inventory.sh"
bash "$src/fetch.sh" "$raw" "$i2/raw"
ln -sf "$pk/20261230-station-alpha-a3/raw/functions.parquet" "$raw/development.parquet"
ln -sf "$pk/20261230-station-alpha-a1/raw/days.parquet" "$raw/old.parquet"
ln -sf "$i2/artifacts/events.csv" "$raw/roles.csv"
ln -sf "$i2/artifacts/us.csv" "$raw/us.csv"
ln -sf "$i2/raw/noaa/stations.tsv" "$raw/names.tsv"
ln -sfn "$i2/raw/preflight/us" "$raw/native"
(cd "$src/../a1";export CARGO_TARGET_DIR=$root/target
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
cd "$raw"
a1=$root/target/release/station-alpha-a1
"$a1" forward-fixture "$i2/raw/preflight/us" "$raw" >fixture.log 2>&1
duckdb -csv < "$src/prepare.sql" >prepare.log
shasum -a256 -c ../artifacts/inputs.sha256
cmp inventory.csv ../artifacts/inventory.csv
"$a1" forward-mx "$i2/raw/preflight/us" "$raw" >mx.log 2>&1
duckdb -c "COPY (FROM read_csv('mx.tmp',header=true)) TO 'mx.parquet' (FORMAT PARQUET)"
rm mx.tmp
"$CARGO_TARGET_DIR/release/ghcn-alpha-a2" us.csv --forward
duckdb -csv < "$src/score.sql" >score.log
for f in stations.csv metrics.csv wins.csv sensitivity.csv;do cmp "$f" "../artifacts/$f";done
duckdb -csv < "$src/events.sql" >events.log
node "$src/report.cjs" > report.html
cmp report.html ../report.html
