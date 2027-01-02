#!/bin/bash
# Reconstruct the S8 development panel from screened AWDB and cached weather.
set -euo pipefail
umask 077
src=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$src/../../.." && pwd)
packages="$root/docs/work-packages"
raw="$packages/20261229-snotel-humidity/raw"
art="$packages/20261229-snotel-humidity/artifacts"
work="$packages/20261229-snotel/raw"
scr="$packages/20261229-snotel-screen/raw"
sca="$packages/20261229-snotel-screen/artifacts"
er="$packages/20261229-snotel-s8/raw"
ea="$packages/20261229-snotel-s8/artifacts"
hr="$packages/20261229-snotel-temperature/raw"
export PATH="$packages/20261226-ghcn/raw/hourly/national/bin:$PATH" LC_ALL=C
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-"$root/target/ghcn-rs"} CARGO_BUILD_JOBS=3
run_limited() { bash "$src/temperature-guard.sh" "$@"; }
cargo build --locked --release --manifest-path "$src/Cargo.toml" --example humidity
exe="$(cd "$CARGO_TARGET_DIR" && pwd)/release/examples/humidity"
mkdir -p "$raw"
stage=$(mktemp -d "$raw/build.XXXXXXXX")
trap 'rm -r "$stage"' EXIT
cd "$stage"
mkdir reports
ln -s "$work" base
ln -s "$scr/station-screen.duckdb" screen.duckdb
ln -s "$er/temperature.duckdb" air.duckdb
ln -s "$hr/grid" airgrid
(cd base;shasum -a256 -c catalog.sha256 >/dev/null;cd weather;shasum -a256 -c catalog.sha256 >/dev/null)
run_limited duckdb -readonly -list air.duckdb < "$src/s8-signature.sql" > air.csv
cmp air.csv "$ea/database.csv"
run_limited duckdb -list preflight.duckdb < "$src/screen-input.sql"
shasum -a256 -c "$sca/source.sha256"
run_limited duckdb -list preflight.duckdb < "$src/humidity-input.sql"
shasum -a256 -c moisture.sha256 >/dev/null
if [[ ! -d "$raw/grid" ]];then
 bash "$src/humidity-era.sh"
 ln -s "$raw/era" era
 run_limited "$exe" grid
 shasum -a256 grid/*.json | shasum -a256 | cmp - "$art/grid.sha256"
 mv grid "$raw/"
fi
if [[ ! -s "$raw/prism/dew.parquet" || ! -s "$raw/prism/dew.json" ]];then
 bash "$src/humidity-prism.sh"
 (cd "$raw/prism";bash "$src/humidity-pack.sh")
fi
ln -s "$raw/grid" grid
ln -s "$raw/prism" prism
shasum -a256 grid/*.json | shasum -a256 | cmp - "$art/grid.sha256"
shasum -a256 -c "$art/inputs.sha256"
time run_limited "$exe" mask
shasum -a256 masked/*.parquet blocks/*.parquet | shasum -a256 | cmp - "$art/masks.sha256"
run_limited duckdb -list < "$src/humidity-audit.sql"
time run_limited "$exe" predict
shasum -a256 pred/*.parquet | shasum -a256 | cmp - "$art/predictions.sha256"
run_limited duckdb -list < "$src/humidity-score.sql"
time run_limited "$exe" fill
shasum -a256 filled/*.parquet | shasum -a256 | cmp - "$art/filled.sha256"
time run_limited duckdb -list humidity.duckdb < "$src/humidity-db.sql"
run_limited duckdb -readonly -list humidity.duckdb < "$src/humidity-diagnostics.sql"
run_limited duckdb -readonly -list humidity.duckdb < "$src/humidity-signature.sql" > reports/database.csv
for file in "$art/"*.csv;do cmp "$file" "reports/${file##*/}";done
if [[ -e "$raw/humidity.duckdb" ]];then
 run_limited duckdb -readonly -list "$raw/humidity.duckdb" < "$src/humidity-signature.sql" > existing.csv
 cmp reports/database.csv existing.csv
else
 chmod 400 humidity.duckdb
 mv humidity.duckdb "$raw/"
fi
echo "SNOTEL humidity forecasts, paired scores, preserved observations and archived series verified."
