#!/bin/bash
# Refit the S8 solar panel on interval starts. No holdout labels or v1 writes.
set -euo pipefail
umask 077
src=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$src/../../.." && pwd)
packages="$root/docs/work-packages"
pkg="$packages/20261229-snotel-solar-v2"
cache="$pkg/raw"
art="$pkg/artifacts"
work="$packages/20261229-snotel/raw"
scr="$packages/20261229-snotel-screen/raw"
sca="$packages/20261229-snotel-screen/artifacts"
er="$packages/20261229-snotel-s8/raw"
ea="$packages/20261229-snotel-s8/artifacts"
sraw="$packages/20261229-snotel-solar/raw"
sart="$packages/20261229-snotel-solar/artifacts"
export PATH="$packages/20261226-ghcn/raw/hourly/national/bin:$PATH" LC_ALL=C
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-"$root/target/ghcn-rs"} CARGO_BUILD_JOBS=3
guard() { bash "$src/temperature-guard.sh" "$@"; }
(cd "$root"
 shasum -a256 -c "$sart/freeze.sha256" >/dev/null
 shasum -a256 -c "$art/build.sha256" >/dev/null)
cargo test --locked --manifest-path "$src/Cargo.toml" --example solar
cargo build --locked --release --manifest-path "$src/Cargo.toml" --example solar
exe="$(cd "$CARGO_TARGET_DIR" && pwd)/release/examples/solar"
mkdir -p "$cache" "$sraw"
stage=$(mktemp -d "$cache/build.XXXXXXXX")
trap 'rm -r "$stage"' EXIT
cd "$stage"
# Only the SQL clock mapping, metadata and expected row counts differ from v1.
cp "$src"/solar-{input,db}.sql .
patch -p1 < "$src/solar-v2.patch"
mkdir reports
ln -s "$work" base
ln -s "$er/temperature.duckdb" air.duckdb
ln -s "$scr/station-screen.duckdb" screen.duckdb
(cd base;shasum -a256 -c catalog.sha256 >/dev/null;cd weather;shasum -a256 -c catalog.sha256 >/dev/null)
guard duckdb -readonly -list air.duckdb < "$src/s8-signature.sql" > air.csv
cmp air.csv "$ea/database.csv"
guard duckdb -list preflight.duckdb < "$src/screen-input.sql"
shasum -a256 -c "$sca/source.sha256"
guard duckdb -list preflight.duckdb < solar-input.sql
shasum -a256 -c solar.sha256 >/dev/null
shasum -a256 -c "$art/inputs.sha256"
if [[ ! -d "$sraw/grid" ]];then
 if [[ ! -e "$sraw/air.duckdb" ]];then ln -s "$er/temperature.duckdb" "$sraw/air.duckdb";fi
 guard duckdb -readonly -list "$sraw/air.duckdb" < "$src/s8-signature.sql" | cmp - "$ea/database.csv"
 bash "$src/solar-era.sh"
 ln -s "$sraw/era" era
 guard "$exe" grid
 shasum -a256 grid/*.json | shasum -a256 | cmp - "$sart/grid.sha256"
 mv grid "$sraw/"
fi
ln -s "$sraw/grid" grid
shasum -a256 grid/*.json | shasum -a256 | cmp - "$sart/grid.sha256"
printf '3 5\n' > reports/policy.txt
cmp reports/policy.txt "$sart/policy.txt"
time guard "$exe" fill
shasum -a256 filled/*.parquet | shasum -a256 | cmp - "$art/filled.sha256"
time guard duckdb -list solar.duckdb < solar-db.sql
guard duckdb -readonly -list solar.duckdb < "$src/solar-v2-check.sql"
guard duckdb -readonly -list solar.duckdb < "$src/solar-signature.sql" > reports/database.csv
# v1 is optional for a fresh rebuild. When available, audit the clock migration.
if [[ -f "$sraw/solar.duckdb" ]];then
 ln -s "$sraw/solar.duckdb" original.duckdb
 guard duckdb -readonly -list original.duckdb < "$src/solar-signature.sql" | cmp - "$sart/database.csv"
 guard duckdb -readonly -list solar.duckdb < "$src/solar-v2-compare.sql"
 cmp reports/boundaries.csv "$art/boundaries.csv"
fi
for name in panel grades archive energy review warnings database;do
 cmp "reports/$name.csv" "$art/$name.csv"
done
if [[ -e "$cache/solar.duckdb" ]];then
 guard duckdb -readonly -list "$cache/solar.duckdb" < "$src/solar-signature.sql" | cmp - reports/database.csv
else
 chmod 400 solar.duckdb
 ln solar.duckdb "$cache/solar.duckdb"
fi
echo "Verified SNOTEL solar v2 at $cache/solar.duckdb"
