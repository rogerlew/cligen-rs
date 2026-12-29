#!/bin/bash
# Rebuild both forecasts without opening the held answers for scoring.
set -euo pipefail
umask 077
src=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$src/../../.." && pwd)
packages="$root/docs/work-packages"
pkg="$packages/20261229-snotel-solar-validation"
cache="$pkg/raw"
art="$pkg/artifacts"
work="$packages/20261229-snotel/raw"
scr="$packages/20261229-snotel-screen/raw"
sca="$packages/20261229-snotel-screen/artifacts"
fr="$packages/20261229-snotel-precip/raw"
sraw="$packages/20261229-snotel-solar/raw"
sart="$packages/20261229-snotel-solar/artifacts"
va8="$packages/20261229-snotel-s8-validation/artifacts"
export PATH="$packages/20261226-ghcn/raw/hourly/national/bin:$PATH" LC_ALL=C
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-"$root/target/ghcn-rs"} CARGO_BUILD_JOBS=3
mkdir -p "$CARGO_TARGET_DIR" "$cache"
CARGO_TARGET_DIR=$(cd "$CARGO_TARGET_DIR" && pwd)
guard() { bash "$src/temperature-guard.sh" "$@"; }
(cd "$root";shasum -a256 -c "$sart/freeze.sha256" >/dev/null;shasum -a256 -c "$art/freeze.sha256" >/dev/null)
stage=$(mktemp -d "$cache/build.XXXXXXXX")
trap 'rm -r "$stage"' EXIT
cd "$stage"
mkdir -p model/examples
cp "$src"/Cargo.{toml,lock} model/
cp "$src/examples/solar.rs" model/examples/
sed -i '' 's/^name = "ghcn-snotel"$/name = "ghcn-l-validation"/' model/Cargo.toml model/Cargo.lock
(cd model
 patch -p1 < "$src/l-validation.patch"
 mv examples/solar.rs examples/l-validate.rs
 cargo fmt --check
 cargo test --locked --example l-validate
 cargo build --release --locked --example l-validate)
exe="$CARGO_TARGET_DIR/release/examples/l-validate"
mkdir reports
ln -s "$work" base
ln -s "$scr/station-screen.duckdb" screening.duckdb
ln -s "$fr/v1/fixture.duckdb" cohort.duckdb
ln -s "$sraw/solar.duckdb" dev.duckdb
ln -s "$sraw/grid" history
(cd base;shasum -a256 -c catalog.sha256 >/dev/null;cd weather;shasum -a256 -c catalog.sha256 >/dev/null)
guard duckdb -readonly -list dev.duckdb < "$src/solar-signature.sql" | cmp - "$sart/database.csv"
shasum -a256 history/*.json | sed 's|  history/|  grid/|' | shasum -a256 | cmp - "$sart/grid.sha256"
guard duckdb -list preflight.duckdb < "$src/screen-input.sql"
shasum -a256 -c "$sca/source.sha256"
guard duckdb -list preflight.duckdb < "$src/s8-validation-roster.sql"
shasum -a256 -c "$va8/panel.sha256"
guard duckdb -list preflight.duckdb < "$src/l-validation-input.sql"
shasum -a256 -c solar.sha256 >/dev/null
shasum -a256 -c "$art/inputs.sha256"
if [[ ! -d "$cache/grid" ]];then
 bash "$src/l-validation-fetch.sh"
 guard "$exe" grid
 shasum -a256 grid/*.json | shasum -a256 | cmp - "$art/grid.sha256"
 mv grid "$cache/"
fi
ln -s "$cache/grid" grid
shasum -a256 grid/*.json | shasum -a256 | cmp - "$art/grid.sha256"
time guard "$exe" mask
shasum -a256 masked/*.parquet blocks/*.parquet | shasum -a256 | cmp - "$art/masks.sha256"
shasum -a256 key/*.parquet | shasum -a256 | cmp - "$art/key.sha256"
guard duckdb -list < "$src/l-validation-audit.sql"
time guard "$exe" predict
guard duckdb -list < "$src/l-validation-check.sql"
mkdir shift
(cd shift
 ln -s ../grid ../panel.parquet .
 guard duckdb -list < "$src/l-validation-shift.sql"
 mkdir masked blocks
 for dir in visible/sid=*;do
  sid=${dir#*=}
  mv "$dir/data_0.parquet" "masked/$sid.parquet"
  if [[ -s "targets/sid=$sid/data_0.parquet" ]];then
   mv "targets/sid=$sid/data_0.parquet" "blocks/$sid.parquet"
  else
   # Empty window files have no partition after COPY.
   cp "../blocks/$sid.parquet" "blocks/$sid.parquet"
  fi
 done
 time guard "$exe" predict
 guard duckdb -list < "$src/l-validation-check.sql")
shasum -a256 pred/*.parquet external/*.parquet shift/pred/*.parquet shift/external/*.parquet | shasum -a256 | cmp - "$art/predictions.sha256"
for file in reports/*.csv;do cmp "$file" "$art/${file##*/}";done
echo "Verified both solar clock forecasts without scoring."
