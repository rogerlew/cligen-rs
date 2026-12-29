#!/bin/bash
# Rebuild the experiment through the forecasts. Neither answer set is scored here.
set -euo pipefail
umask 077
src=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$src/../../.." && pwd)
packages="$root/docs/work-packages"
pkg="$packages/20261229-snotel-wind-hybrid"
cache="$pkg/raw"
art="$pkg/artifacts"
work="$packages/20261229-snotel/raw"
scr="$packages/20261229-snotel-screen/raw"
sca="$packages/20261229-snotel-screen/artifacts"
er="$packages/20261229-snotel-s8/raw"
ea="$packages/20261229-snotel-s8/artifacts"
wr="$packages/20261229-snotel-wind/raw"
wa="$packages/20261229-snotel-wind/artifacts"
export PATH="$packages/20261226-ghcn/raw/hourly/national/bin:$PATH" LC_ALL=C
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-"$root/target/ghcn-rs"} CARGO_BUILD_JOBS=3
mkdir -p "$CARGO_TARGET_DIR" "$cache"
CARGO_TARGET_DIR=$(cd "$CARGO_TARGET_DIR" && pwd)
guard() { bash "$src/temperature-guard.sh" "$@"; }
(cd "$root";shasum -a256 -c "$wa/freeze.sha256" >/dev/null;shasum -a256 -c "$art/freeze.sha256" >/dev/null)
cargo build --release --locked --example wind --manifest-path "$src/Cargo.toml"
stage=$(mktemp -d "$cache/build.XXXXXXXX")
trap 'rm -r "$stage"' EXIT
cd "$stage"
mkdir -p model/examples
cp "$src"/Cargo.{toml,lock} model/
sed -i '' 's/^name = "ghcn-snotel"$/name = "ghcn-wind-hybrid"/' model/Cargo.toml model/Cargo.lock
cp "$src/examples/wind.rs" model/examples/wind-hybrid.rs
cp "$src/wind-hybrid.rs" model/hybrid.rs
(cd model
 patch -p1 < "$src/wind-hybrid.patch"
 cargo fmt --check
 cargo build --release --locked --example wind-hybrid)
exe="$CARGO_TARGET_DIR/release/examples/wind-hybrid"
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
shasum -a256 -c "$wa/inputs.sha256"
ln -s "$wr/grid" grid
shasum -a256 grid/*.json | shasum -a256 | cmp - "$wa/grid.sha256"
mkdir prior
(cd prior
 ln -s ../stations.parquet ../source .
 guard "$CARGO_TARGET_DIR/release/examples/wind" mask
 shasum -a256 masked/*.parquet blocks/*.parquet | shasum -a256 | cmp - "$wa/masks.sha256"
 rm -r key)
time guard "$exe" hybrid-mask
for group in select check;do
 shasum -a256 "$group"/key/*.parquet | shasum -a256 | cmp - "$art/$group-key.sha256"
done
shasum -a256 masked/*.parquet blocks/*.parquet | shasum -a256 | cmp - "$art/masks.sha256"
time guard "$exe" hybrid-predict
shasum -a256 pred/*.parquet | shasum -a256 | cmp - "$art/predictions.sha256"
guard duckdb -list < "$src/wind-hybrid-audit.sql"
for report in history support;do cmp "reports/$report.csv" "$art/$report.csv";done
echo "Verified matched wind histories, both cohorts and all hybrid forecasts."
