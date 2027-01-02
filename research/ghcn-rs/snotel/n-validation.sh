#!/bin/bash
# Rebuild wind forecasts and receipts without joining the held answers.
set -euo pipefail
umask 077
src=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$src/../../.." && pwd)
packages="$root/docs/work-packages"
pkg="$packages/20261229-snotel-wind-validation"
cache="$pkg/raw"
art="$pkg/artifacts"
work="$packages/20261229-snotel/raw"
scr="$packages/20261229-snotel-screen/raw"
sca="$packages/20261229-snotel-screen/artifacts"
fr="$packages/20261229-snotel-precip/raw"
wr="$packages/20261229-snotel-wind/raw"
wa="$packages/20261229-snotel-wind/artifacts"
va8="$packages/20261229-snotel-s8-validation/artifacts"
export PATH="$packages/20261226-ghcn/raw/hourly/national/bin:$PATH" LC_ALL=C
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-"$root/target/ghcn-rs"} CARGO_BUILD_JOBS=3
mkdir -p "$CARGO_TARGET_DIR" "$cache"
CARGO_TARGET_DIR=$(cd "$CARGO_TARGET_DIR" && pwd)
guard() { bash "$src/temperature-guard.sh" "$@"; }
(cd "$root";shasum -a256 -c "$wa/freeze.sha256" >/dev/null;shasum -a256 -c "$art/freeze.sha256" >/dev/null)
stage=$(mktemp -d "$cache/build.XXXXXXXX")
trap 'rm -r "$stage"' EXIT
cd "$stage"
mkdir -p model/examples;cp "$src"/Cargo.{toml,lock} model/;cp "$src/examples/wind.rs" model/examples/
sed -i '' 's/^name = "ghcn-snotel"$/name = "ghcn-n-validation"/' model/Cargo.toml model/Cargo.lock
(cd model
 patch -p1 < "$src/n-validation.patch"
 mv examples/wind.rs examples/n-validate.rs
 cargo fmt --check
 cargo build --release --locked --example n-validate)
exe="$CARGO_TARGET_DIR/release/examples/n-validate"
mkdir reports
ln -s "$work" base
ln -s "$scr/station-screen.duckdb" screening.duckdb
ln -s "$fr/v1/fixture.duckdb" cohort.duckdb
ln -s "$wr/wind.duckdb" dev.duckdb
ln -s "$wr/grid" history
(cd base;shasum -a256 -c catalog.sha256 >/dev/null;cd weather;shasum -a256 -c catalog.sha256 >/dev/null)
guard duckdb -readonly -list dev.duckdb < "$src/wind-signature.sql" | cmp - "$wa/database.csv"
shasum -a256 history/*.json | sed 's|  history/|  grid/|' | shasum -a256 | cmp - "$wa/grid.sha256"
guard duckdb -list preflight.duckdb < "$src/screen-input.sql"
shasum -a256 -c "$sca/source.sha256"
guard duckdb -list preflight.duckdb < "$src/s8-validation-roster.sql"
shasum -a256 -c "$va8/panel.sha256"
guard duckdb -list preflight.duckdb < "$src/n-validation-input.sql"
shasum -a256 -c wind.sha256 >/dev/null
if [[ ! -d "$cache/grid" ]];then
 bash "$src/n-validation-fetch.sh"
 guard "$exe" grid
 shasum -a256 grid/*.json | shasum -a256 | cmp - "$art/grid.sha256"
 mv grid "$cache/"
fi
ln -s "$cache/grid" grid
shasum -a256 grid/*.json | shasum -a256 | cmp - "$art/grid.sha256"
time guard "$exe" mask
shasum -a256 masked/*.parquet blocks/*.parquet | shasum -a256 | cmp - "$art/masks.sha256"
time guard "$exe" predict
shasum -a256 pred/*.parquet | shasum -a256 | cmp - "$art/predictions.sha256"
guard duckdb -list < "$src/n-validation-check.sql"
guard duckdb -list preflight.duckdb < "$src/n-validation-max.sql"
shasum -a256 -c maxima.sha256 >/dev/null
shasum -a256 -c "$art/inputs.sha256"
for file in reports/*.csv;do cmp "$file" "$art/${file##*/}";done
echo "Verified the independent N2 and N4 forecasts without scoring."
