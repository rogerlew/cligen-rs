#!/bin/bash
# Replay the development panel against frozen forecast and archive receipts.
set -euo pipefail
umask 077
src=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$src/../../.." && pwd)
packages="$root/docs/work-packages"
pkg="$packages/20261229-snotel-wind"
cache="$pkg/raw"
art="$pkg/artifacts"
export PATH="$packages/20261226-ghcn/raw/hourly/national/bin:$PATH" LC_ALL=C
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-"$root/target/ghcn-rs"} CARGO_BUILD_JOBS=3
guard() { bash "$src/temperature-guard.sh" "$@"; }
(cd "$root";shasum -a256 -c "$art/freeze.sha256" >/dev/null)
cargo build --locked --release --manifest-path "$src/Cargo.toml" --example wind
exe="$(cd "$CARGO_TARGET_DIR" && pwd)/release/examples/wind"
mkdir -p "$cache"
stage=$(mktemp -d "$cache/build.XXXXXXXX")
trap 'rm -r "$stage"' EXIT
cd "$stage"
work="$packages/20261229-snotel/raw"
scr="$packages/20261229-snotel-screen/raw"
sca="$packages/20261229-snotel-screen/artifacts"
er="$packages/20261229-snotel-s8/raw"
ea="$packages/20261229-snotel-s8/artifacts"
mkdir reports
ln -s "$work" base
ln -s "$er/temperature.duckdb" air.duckdb
ln -s "$scr/station-screen.duckdb" screen.duckdb
(cd base;shasum -a256 -c catalog.sha256 >/dev/null;cd weather;shasum -a256 -c catalog.sha256 >/dev/null)
guard duckdb -readonly -list air.duckdb < "$src/s8-signature.sql" > air.csv
cmp air.csv "$ea/database.csv"
guard duckdb -list preflight.duckdb < "$src/screen-input.sql"
shasum -a256 -c "$sca/source.sha256"
guard duckdb -list preflight.duckdb < "$src/wind-input.sql"
shasum -a256 -c wind.sha256 >/dev/null
shasum -a256 -c "$art/inputs.sha256"
if [[ ! -d "$cache/grid" ]];then
 bash "$src/wind-era.sh"
 ln -s "$cache/era" era
 guard "$exe" grid
 shasum -a256 grid/*.json | shasum -a256 | cmp - "$art/grid.sha256"
 mv grid "$cache/"
fi
ln -s "$cache/grid" grid
shasum -a256 grid/*.json | shasum -a256 | cmp - "$art/grid.sha256"
time guard "$exe" mask
shasum -a256 masked/*.parquet blocks/*.parquet | shasum -a256 | cmp - "$art/masks.sha256"
guard duckdb -list < "$src/wind-audit.sql"
time guard "$exe" predict
shasum -a256 pred/*.parquet | shasum -a256 | cmp - "$art/predictions.sha256"
guard duckdb -list < "$src/wind-check.sql"
guard duckdb -list < "$src/wind-score.sql"
cmp reports/policy.txt "$art/policy.txt"
time guard "$exe" fill
shasum -a256 filled/*.parquet | shasum -a256 | cmp - "$art/filled.sha256"
time guard duckdb -list wind.duckdb < "$src/wind-db.sql"
guard duckdb -readonly -list wind.duckdb < "$src/wind-signature.sql" > reports/database.csv
for file in "$art/"*.csv;do cmp "$file" "reports/${file##*/}";done
if [[ -e "$cache/wind.duckdb" ]];then
 guard duckdb -readonly -list "$cache/wind.duckdb" < "$src/wind-signature.sql" > existing.csv
 cmp reports/database.csv existing.csv
else
 chmod 400 wind.duckdb
 mv wind.duckdb "$cache/"
fi
echo "Wind observations, forecasts, scores, station support and database verified."
