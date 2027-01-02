#!/bin/bash
# Replay the development panel against frozen forecast and archive receipts.
set -euo pipefail
umask 077
src=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$src/../../.." && pwd)
packages="$root/docs/work-packages"
pkg="$packages/20261229-snotel-solar"
cache="$pkg/raw"
art="$pkg/artifacts"
export PATH="$packages/20261226-ghcn/raw/hourly/national/bin:$PATH" LC_ALL=C
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-"$root/target/ghcn-rs"} CARGO_BUILD_JOBS=3
guard() { bash "$src/temperature-guard.sh" "$@"; }
(cd "$root";shasum -a256 -c "$art/freeze.sha256" >/dev/null)
cargo build --locked --release --manifest-path "$src/Cargo.toml" --example solar
exe="$(cd "$CARGO_TARGET_DIR" && pwd)/release/examples/solar"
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
guard duckdb -list preflight.duckdb < "$src/solar-input.sql"
shasum -a256 -c solar.sha256 >/dev/null
shasum -a256 -c "$art/inputs.sha256"
if [[ ! -d "$cache/grid" ]];then
 if [[ ! -e "$cache/air.duckdb" ]];then ln -s "$er/temperature.duckdb" "$cache/air.duckdb";fi
 guard duckdb -readonly -list "$cache/air.duckdb" < "$src/s8-signature.sql" | cmp - "$ea/database.csv"
 bash "$src/solar-era.sh"
 ln -s "$cache/era" era
 guard "$exe" grid
 shasum -a256 grid/*.json | shasum -a256 | cmp - "$art/grid.sha256"
 mv grid "$cache/"
fi
ln -s "$cache/grid" grid
shasum -a256 grid/*.json | shasum -a256 | cmp - "$art/grid.sha256"
time guard "$exe" mask
shasum -a256 key/*.parquet | shasum -a256 | cmp - "$art/key.sha256"
shasum -a256 blocks/*.parquet masked/*.parquet | shasum -a256 | cmp - "$art/masks.sha256"
guard duckdb -list < "$src/solar-audit.sql"
time guard "$exe" predict
shasum -a256 pred/*.parquet external/*.parquet | shasum -a256 | cmp - "$art/predictions.sha256"
guard duckdb -list < "$src/solar-check.sql"
guard duckdb -list < "$src/solar-score.sql"
cmp reports/policy.txt "$art/policy.txt"
mkdir shift
(cd shift
 ln -s ../grid ../stations.parquet .
 guard duckdb -list < "$src/solar-clock.sql"
 mkdir masked blocks
 for dir in visible/sid=*;do
  sid=${dir#*=}
  mv "$dir/data_0.parquet" "masked/$sid.parquet"
  mv "targets/sid=$sid/data_0.parquet" "blocks/$sid.parquet"
 done
 guard "$exe" predict
 guard duckdb -list < "$src/solar-check.sql")
shasum -a256 shift/pred/*.parquet shift/external/*.parquet | shasum -a256 | cmp - "$art/shift.sha256"
guard duckdb -list < "$src/solar-clock-score.sql"
time guard "$exe" fill
shasum -a256 filled/*.parquet | shasum -a256 | cmp - "$art/filled.sha256"
time guard duckdb -list solar.duckdb < "$src/solar-db.sql"
guard duckdb -readonly -list solar.duckdb < "$src/solar-diagnostics.sql"
guard duckdb -readonly -list solar.duckdb < "$src/solar-signature.sql" > reports/database.csv
for file in "$art/"*.csv;do cmp "$file" "reports/${file##*/}";done
if [[ -e "$cache/solar.duckdb" ]];then
 guard duckdb -readonly -list "$cache/solar.duckdb" < "$src/solar-signature.sql" > existing.csv
 cmp reports/database.csv existing.csv
else
 chmod 400 solar.duckdb
 mv solar.duckdb "$cache/"
fi
echo "Solar observations, forecasts, scores, station support and database verified."
