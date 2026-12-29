#!/bin/bash
# Paired SNOTEL development replay. Acquire missing ERA5 data only on a cold build.
set -euo pipefail
umask 077
src=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$src/../../.." && pwd)
packages="$root/docs/work-packages"
fixture="$packages/20261229-snotel-precip/raw/v1"
base="$packages/20261229-snotel-baselines"
pkg="$packages/20261229-snotel-p345"
raw="$pkg/raw"
export PATH="$packages/20261226-ghcn/raw/hourly/national/bin:$PATH"
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-"$root/target/ghcn-rs"}
export POLARS_MAX_THREADS=1 LC_ALL=C
if [[ ! -d "$base/raw/pred" || ! -s "$fixture/fixture.duckdb" ]];then
 bash "$src/baselines.sh"
fi
(cd "$base/raw" && shasum -a256 -c "$base/artifacts/predictions.sha256" >/dev/null)
cargo build --locked --release --manifest-path "$src/Cargo.toml"
bin="$(cd "$CARGO_TARGET_DIR" && pwd)/release/ghcn-snotel"
mkdir -p "$raw"
stage=$(mktemp -d "$raw/build.XXXXXXXX")
trap 'rm -r "$stage"' EXIT
cd "$stage"
mkdir reports
ln -s "$fixture/fixture.duckdb" fixture.duckdb
ln -s "$base/raw/pred" p2
time cat "$src/baseline-input.sql" "$src/experiment-input.sql" | duckdb -list -readonly fixture.duckdb
if [[ ! -d "$raw/grid" ]];then
 bash "$src/experiment-grid.sh"
 ln -s "$raw/era" era
 "$bin" rain-grid
 shasum -a256 grid/*.json | shasum -a256 | cmp - "$pkg/artifacts/grid.sha256"
 mv grid "$raw/grid"
fi
ln -s "$raw/grid" grid
shasum -a256 grid/*.json | shasum -a256 | cmp - "$pkg/artifacts/grid.sha256"
time "$bin" experiments
shasum -a256 pred/*.parquet >predictions.sha256
cmp predictions.sha256 "$pkg/artifacts/predictions.sha256"
time cat "$src/experiment-score.sql" "$src/experiment-reports.sql" "$src/precip-metrics.sql" | duckdb -list -readonly "$fixture/development.duckdb"
for expected in "$pkg/artifacts/"*.csv; do
 cmp "$expected" "reports/${expected##*/}"
done
if [[ -d "$raw/pred" ]];then
 (cd "$raw" && shasum -a256 -c "$pkg/artifacts/predictions.sha256" >/dev/null)
else
 mv pred "$raw/pred"
fi
echo "Verified P2–P5 predictions and development scores in $pkg"
