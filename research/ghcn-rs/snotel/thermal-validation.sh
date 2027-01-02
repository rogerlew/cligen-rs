#!/bin/bash
# Rebuild masked inputs and predictions. Never open the answer key or rerun scoring.
set -euo pipefail
umask 077
src=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$src/../../.." && pwd)
packages="$root/docs/work-packages"
dev="$packages/20261229-snotel-temperature"
pkg="$packages/20261229-snotel-temperature-validation"
raw="$pkg/raw"
art="$pkg/artifacts"
screen="$packages/20261229-snotel-screen"
cohort="$packages/20261229-snotel-precip/raw/v1/fixture.duckdb"
export PATH="$packages/20261226-ghcn/raw/hourly/national/bin:$PATH" LC_ALL=C
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-"$root/target/ghcn-rs"} CARGO_BUILD_JOBS=3
run_limited() { bash "$src/temperature-guard.sh" "$@"; }
test -s "$cohort" && test -s "$screen/raw/station-screen.duckdb" || {
 echo "Prepare screen.sh and precip.sh first." >&2
 exit 1
}
cargo build --locked --release --manifest-path "$src/Cargo.toml"
bin="$(cd "$CARGO_TARGET_DIR" && pwd)/release/ghcn-snotel"
mkdir -p "$raw"
cd "$raw"
(cd "$root"; shasum -a256 -c "$art/freeze.sha256" >/dev/null)
(cd "$dev/raw"
 shasum -a256 -c "$dev/artifacts/prism.sha256"
 shasum -a256 grid/*.json | shasum -a256 | cmp - "$dev/artifacts/grid.sha256")
if [[ ! -d grid ]];then
 bash "$src/thermal-validation-era.sh"
 ln -sfn "$dev/raw/grid" history
 run_limited "$bin" thermal-validation-grid
fi
shasum -a256 grid/*.json | shasum -a256 | cmp - "$art/grid.sha256"
mkdir -p extensions prism
stage=$(mktemp -d "$raw/build.XXXXXXXX")
trap 'rm -r "$stage"' EXIT
cd "$stage"
mkdir reports
ln -s "$packages/20261229-snotel/raw" base
ln -s "$screen/raw/station-screen.duckdb" screening.duckdb
ln -s "$cohort" cohort.duckdb
ln -s "$raw/grid" grid
ln -s "$raw/prism" prism
for dir in base base/weather;do
 (cd "$dir"; shasum -a256 -c catalog.sha256 >/dev/null)
done
run_limited duckdb -list preflight.duckdb < "$src/screen-input.sql"
shasum -a256 -c "$screen/artifacts/source.sha256"
ln -s "$raw/extensions" extensions
ln -s "$dev/raw/prism/thermal.parquet" history.parquet
run_limited duckdb -list preflight.duckdb < "$src/thermal-validation-input.sql"
shasum -a256 -c "$art/panel.sha256"
if [[ ! -s prism/thermal.parquet || ! -s prism/thermal.json ]];then
 bash "$src/thermal-validation-prism.sh"
fi
shasum -a256 -c "$art/prism.sha256"
time run_limited "$bin" thermal-validation-mask
shasum -a256 masked/*.parquet controls/*.parquet targets/*.parquet | shasum -a256 | cmp - "$art/masks.sha256"
run_limited duckdb -list < "$src/thermal-validation-mask.sql"
cmp reports/support.csv "$art/support.csv"
time run_limited "$bin" thermal-validation-predict
shasum -a256 pred/*.parquet | shasum -a256 | cmp - "$art/predictions.sha256"
run_limited duckdb -list < "$src/thermal-validation-check.sql"
echo "S7 validation predictions reproduced. No answer key opened."
