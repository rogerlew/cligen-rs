#!/bin/bash
# Replay the frozen pair without opening either answer key. Requires prism.sh inputs.
set -euo pipefail
umask 077
src=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$src/../../.." && pwd)
packages="$root/docs/work-packages"
fixture="$packages/20261229-snotel-precip/raw/v1"
exp="$packages/20261229-snotel-p345"
cache="$packages/20261229-snotel-prism/raw/prism"
pkg="$packages/20261229-snotel-validation"
art="$pkg/artifacts"
raw="$pkg/raw"
export PATH="$packages/20261226-ghcn/raw/hourly/national/bin:$PATH"
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-"$root/target/ghcn-rs"}
export POLARS_MAX_THREADS=1 LC_ALL=C
test -s "$fixture/fixture.duckdb" && test -s "$cache/precip.parquet" && test -d "$exp/raw/grid" || {
 echo "Prepare masked inputs and development grids with prism.sh first" >&2
 exit 1
}
(cd "$root"; shasum -a256 -c "$art/freeze.sha256" >/dev/null)
mkdir -p "$raw"
cargo build --locked --release --manifest-path "$src/Cargo.toml"
bin="$(cd "$CARGO_TARGET_DIR" && pwd)/release/ghcn-snotel"
bash "$src/validation-prism.sh"
cd "$raw"
if [[ ! -d grid ]];then
 (cd "$exp/raw"; shasum -a256 grid/*.json | shasum -a256 | cmp - "$exp/artifacts/grid.sha256")
 bash "$src/validation-era.sh"
 ln -sfn "$exp/raw/grid" development
 "$bin" validation-grid
fi
shasum -a256 grid/*.json | shasum -a256 | cmp - "$art/grid.sha256"
stage=$(mktemp -d "$raw/replay.XXXXXXXX")
trap 'rm -r "$stage"' EXIT
cd "$stage"
ln -s "$raw/grid" grid
ln -s "$raw/prism" prism
ln -s "$fixture/fixture.duckdb" fixture.duckdb
ln -s "$cache/precip.parquet" precip.parquet
mkdir reports
time duckdb -list -readonly fixture.duckdb < "$src/validation-input.sql"
shasum -a256 -c "$art/inputs.sha256"
time "$bin" validate-rain
shasum -a256 pred/*.parquet | cmp - "$art/predictions.sha256"
duckdb -list -readonly fixture.duckdb < "$src/validation-check.sql"
cmp reports/support.csv "$art/support.csv"
if [[ -d "$raw/pred" ]];then
 (cd "$raw"; shasum -a256 pred/*.parquet | cmp - "$art/predictions.sha256")
else
 mv pred "$raw/pred"
fi
echo "Verified reserved predictions and controls. No labels accessed."
