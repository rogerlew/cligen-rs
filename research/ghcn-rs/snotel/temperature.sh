#!/bin/bash
# Replay development SNOTEL TOBS. No reserved label or production input is required.
set -euo pipefail
umask 077
src=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$src/../../.." && pwd)
packages="$root/docs/work-packages"
pkg="$packages/20261229-snotel-temperature"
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
if [[ ! -d grid ]];then
 bash "$src/temperature-grid.sh"
 run_limited "$bin" temperature-grid
fi
shasum -a256 grid/*.json | shasum -a256 | cmp - "$art/grid.sha256"
if [[ ! -s prism/thermal.parquet || ! -s prism/thermal.json ]];then
 bash "$src/temperature-prism.sh"
 (cd prism; bash "$src/temperature-pack.sh")
fi
shasum -a256 -c "$art/prism.sha256"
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
run_limited duckdb -list preflight.duckdb < "$src/temperature-input.sql"
shasum -a256 -c "$art/panel.sha256"
time run_limited "$bin" temperature-mask
shasum -a256 masked/*.parquet controls/*.parquet | shasum -a256 | cmp - "$art/mask.sha256"
run_limited duckdb -list < "$src/temperature-audit.sql"
time run_limited "$bin" temperature-predict
shasum -a256 pred/*.parquet | shasum -a256 | cmp - "$art/predictions.sha256"
run_limited duckdb -list < "$src/temperature-check.sql"
time run_limited duckdb -list < "$src/temperature-score.sql"
run_limited "$bin" temperature-restore
time run_limited "$bin" temperature-fill
shasum -a256 filled/*.parquet | shasum -a256 | cmp - "$art/filled.sha256"
run_limited duckdb -list temperature.duckdb < "$src/temperature-db.sql"
for expected in "$art/"*.csv; do
 cmp "$expected" "reports/${expected##*/}"
done
if [[ ! -e "$raw/temperature.duckdb" ]];then
 chmod 400 temperature.duckdb
 mv temperature.duckdb "$raw/"
fi
echo "Verified S7 development reconstruction and all paired results."
