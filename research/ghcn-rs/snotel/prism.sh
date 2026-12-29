#!/bin/bash
# P8–P10 compared with P7, with continental and Alaska scores kept separate.
set -euo pipefail
umask 077
src=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$src/../../.." && pwd)
packages="$root/docs/work-packages"
fixture="$packages/20261229-snotel-precip/raw/v1"
base="$packages/20261229-snotel-baselines"
exp="$packages/20261229-snotel-p345"
ref="$packages/20261229-snotel-p7"
pkg="$packages/20261229-snotel-prism"
cache="$pkg/raw/prism"
export PATH="$packages/20261226-ghcn/raw/hourly/national/bin:$PATH"
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-"$root/target/ghcn-rs"}
export POLARS_MAX_THREADS=1 LC_ALL=C
if [[ ! -d "$base/raw/pred" || ! -d "$exp/raw/grid" || ! -d "$ref/raw/pred" || ! -s "$fixture/fixture.duckdb" ]];then
 bash "$src/p7.sh"
fi
for input in "$base" "$ref"; do
 (cd "$input/raw" && shasum -a256 -c "$input/artifacts/predictions.sha256" >/dev/null)
done
if [[ ! -s "$cache/precip.parquet" || ! -s "$cache/precip.json" ]];then
 bash "$src/prism-fetch.sh"
 (cd "$cache" && bash "$src/prism-pack.sh")
fi
(cd "$cache" && shasum -a256 -c "$pkg/artifacts/cache.sha256")
jq -e --arg sha "$(cut -d' ' -f1 "$pkg/artifacts/cache.sha256")" '
 .sha256==$sha and .units=="mm" and .product=="AN91d" and .end_utc==12 and
 .resolution_m==800 and .stations==508 and .days==9498 and (.batches|length)==11' "$cache/precip.json" >/dev/null
cargo build --locked --release --manifest-path "$src/Cargo.toml"
bin="$(cd "$CARGO_TARGET_DIR" && pwd)/release/ghcn-snotel"
stage=$(mktemp -d "$pkg/raw/build.XXXXXXXX")
trap 'rm -r "$stage"' EXIT
cd "$stage"
mkdir reports
ln -s "$fixture/fixture.duckdb" fixture.duckdb
ln -s "$base/raw/pred" p2
ln -s "$ref/raw/pred" p7
ln -s "$exp/raw/grid" grid
ln -s "$cache/precip.parquet" precip.parquet
shasum -a256 grid/*.json | shasum -a256 | cmp - "$exp/artifacts/grid.sha256"
time cat "$src/"{baseline,experiment,prism}-input.sql | duckdb -list -readonly fixture.duckdb
time "$bin" prism
shasum -a256 pred/*.parquet >predictions.sha256
cmp predictions.sha256 "$pkg/artifacts/predictions.sha256"
time cat "$src/prism-score.sql" "$src/experiment-reports.sql" "$src/precip-metrics.sql" | duckdb -list -readonly "$fixture/development.duckdb"
for expected in "$pkg/artifacts/"*.csv; do
 cmp "$expected" "reports/${expected##*/}"
done
if [[ -d "$pkg/raw/pred" ]];then
 (cd "$pkg/raw" && shasum -a256 -c "$pkg/artifacts/predictions.sha256" >/dev/null)
else
 mv pred "$pkg/raw/pred"
fi
echo "Verified PRISM development predictions and paired reports in $pkg"
