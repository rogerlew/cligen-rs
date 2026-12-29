#!/bin/bash
# Score P6 against frozen P2 and P5 predictions, development only.
set -euo pipefail
umask 077
src=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$src/../../.." && pwd)
packages="$root/docs/work-packages"
fixture="$packages/20261229-snotel-precip/raw/v1"
base="$packages/20261229-snotel-baselines"
exp="$packages/20261229-snotel-p345"
pkg="$packages/20261229-snotel-p6"
export PATH="$packages/20261226-ghcn/raw/hourly/national/bin:$PATH"
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-"$root/target/ghcn-rs"}
export POLARS_MAX_THREADS=1 LC_ALL=C
if [[ ! -d "$base/raw/pred" || ! -d "$exp/raw/pred" || ! -d "$exp/raw/grid" || ! -s "$fixture/fixture.duckdb" ]];then
 bash "$src/experiments.sh"
fi
for ref in "$base" "$exp"; do
 (cd "$ref/raw" && shasum -a256 -c "$ref/artifacts/predictions.sha256" >/dev/null)
done
cargo build --locked --release --manifest-path "$src/Cargo.toml"
bin="$(cd "$CARGO_TARGET_DIR" && pwd)/release/ghcn-snotel"
mkdir -p "$pkg/raw"
stage=$(mktemp -d "$pkg/raw/build.XXXXXXXX")
trap 'rm -r "$stage"' EXIT
cd "$stage"
mkdir reports
ln -s "$fixture/fixture.duckdb" fixture.duckdb
ln -s "$base/raw/pred" p2
ln -s "$exp/raw/pred" p5
ln -s "$exp/raw/grid" grid
shasum -a256 grid/*.json | shasum -a256 | cmp - "$exp/artifacts/grid.sha256"
time cat "$src/baseline-input.sql" "$src/experiment-input.sql" | duckdb -list -readonly fixture.duckdb
time "$bin" p6
shasum -a256 pred/*.parquet >predictions.sha256
cmp predictions.sha256 "$pkg/artifacts/predictions.sha256"
time cat "$src/p6-score.sql" "$src/experiment-reports.sql" "$src/precip-metrics.sql" | duckdb -list -readonly "$fixture/development.duckdb"
for expected in "$pkg/artifacts/"*.csv; do
 cmp "$expected" "reports/${expected##*/}"
done
if [[ -d "$pkg/raw/pred" ]];then
 (cd "$pkg/raw" && shasum -a256 -c "$pkg/artifacts/predictions.sha256" >/dev/null)
else
 mv pred "$pkg/raw/pred"
fi
echo "Verified P6 development predictions and paired reports in $pkg"
