#!/bin/bash
# Score only the frozen SNTL precipitation development split.
set -euo pipefail
umask 077
src=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$src/../../.." && pwd)
packages="$root/docs/work-packages"
fixture="$packages/20261229-snotel-precip/raw/v1"
pkg="$packages/20261229-snotel-baselines"
export PATH="$packages/20261226-ghcn/raw/hourly/national/bin:$PATH"
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-"$root/target/ghcn-rs"}
export POLARS_MAX_THREADS=1 LC_ALL=C
test -s "$fixture/fixture.duckdb" || bash "$src/precip.sh"
cargo build --locked --release --manifest-path "$src/Cargo.toml"
bin="$(cd "$CARGO_TARGET_DIR" && pwd)/release/ghcn-snotel"
mkdir -p "$pkg/raw"
stage=$(mktemp -d "$pkg/raw/build.XXXXXXXX")
trap 'rm -r "$stage"' EXIT
cd "$stage"
mkdir reports
ln -s "$fixture/fixture.duckdb" fixture.duckdb
time duckdb -list -readonly fixture.duckdb < "$src/baseline-input.sql"
time "$bin" baselines
shasum -a256 pred/*.parquet > predictions.sha256
cmp predictions.sha256 "$pkg/artifacts/predictions.sha256"
# Only this process opens the development key.
time cat "$src/baseline-score.sql" "$src/precip-metrics.sql" | duckdb -list -readonly "$fixture/development.duckdb"
for expected in "$pkg/artifacts/"*.csv; do
 cmp "$expected" "reports/${expected##*/}"
done
if [[ -d "$pkg/raw/pred" ]]; then
 (cd "$pkg/raw" && shasum -a256 -c "$pkg/artifacts/predictions.sha256" >/dev/null)
else
 mv pred "$pkg/raw/pred"
fi
echo "Verified development predictions and scores in $pkg"
