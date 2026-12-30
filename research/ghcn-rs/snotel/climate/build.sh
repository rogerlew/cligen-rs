#!/bin/bash
# Reconstruct using the screened AWDB snapshot and the validation predictor
# caches. Only the site roster is read from the precipitation fixture.
set -euo pipefail
umask 077
src=$(cd "$(dirname "$0")" && pwd)
sn=$(dirname "$src")
root=$(cd "$sn/../../.." && pwd)
pk=$root/docs/work-packages
pa=$pk/20261229-snotel
pkg=$pk/20261230-snotel-climate
art=$pkg/artifacts
raw=$pkg/raw
export PATH="$pk/20261226-ghcn/raw/hourly/national/bin:$PATH" LC_ALL=C
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$root/target/ghcn-rs}"
export POLARS_MAX_THREADS=1 RAYON_NUM_THREADS=${RAYON_NUM_THREADS:-10}
mkdir -p "$raw/cache" "$CARGO_TARGET_DIR"
CARGO_TARGET_DIR=$(cd "$CARGO_TARGET_DIR" && pwd)
stage=$(mktemp -d "$raw/build.XXXXXXXX")
trap 'rm -rf "$stage"' EXIT
cd "$stage"
mkdir wind solar humidity rain reports
ln -s "$pa/raw" base
ln -s "$pa-screen/raw/station-screen.duckdb" screening.duckdb
ln -s "$pa-precip/raw/v1/fixture.duckdb" cohort.duckdb
ln -s "$pa-temperature-validation/raw/grid" grid
ln -s "$pa-temperature-validation/raw/prism" prism
ln -s "$pk/20261229-hourly-peaks/raw/kg.bin" .
ln -s "$sn/../intensity/factors.csv" .
ln -s "$sn/../src" src
ln -s "$raw/cache" cache
ln -s "$raw/dew" dew
ln -s observed masked
duckdb -list preflight.duckdb < "$sn/screen-input.sql"
shasum -a256 -c "$pa-screen/artifacts/source.sha256"
duckdb -list < "$sn/thermal-validation-input.sql"
duckdb -list < "$src/pre.sql"
shasum -a256 -c "$art/panel.sha256"
cmp counts.csv "$art/counts.csv"
echo 'bce9911d911b2e9ab27e554543cdf9469bf51120ac49c022dceba17b27883929  kg.bin' |shasum -a256 -c -
for dir in "$pa-prism/raw/prism" "$pa-validation/raw/prism/"{time,station};do
 (cd "$dir";jq -er '.sha256+"  precip.parquet"' precip.json | shasum -a256 -c -)
done
bash "$src/stage.sh"
if [[ ! -s dew/dew.json ]];then
 cp dew-sites.csv "$raw/"
 (cd "$raw"; bash "$src/dew.sh")
fi
if [[ ! -d cache/humidity || ! -d cache/wind || ! -d cache/solar ]];then
 bash "$src/fetch.sh"
fi
exe="$CARGO_TARGET_DIR/release/snotel-climate"
time "$exe" project
time "$exe" temperature-fill
time "$exe" temperature-predict
time "$CARGO_TARGET_DIR/release/examples/s8" predict
time duckdb -list < "$src/inputs.sql"
duckdb -list < "$src/factors.sql"
duckdb -list < "$src/constraints.sql"
bash "$src/rain.sh"
for v in solar wind humidity;do bash "$src/pack.sh" "$v";done
bash "$src/receipts.sh"
shasum -a256 -c "$art/predictors.sha256"
duckdb -list < "$src/warnings.sql"
shasum -a256 -c maxima.sha256 >/dev/null
time bash "$src/publish.sh"
time duckdb -readonly -list candidate.duckdb < "$src/check.sql" |tee checks.txt
cmp checks.txt "$art/checks.txt"
duckdb -readonly -list candidate.duckdb < "$src/reports.sql"
for name in hourly coverage origins summary controls;do cmp "$art/$name.csv" "reports/$name.csv";done
dest=$raw/snotel-climate.duckdb
if [[ -e $dest ]];then
 duckdb -readonly -list "$dest" < "$src/check.sql" |cmp - checks.txt
 echo "Replay matches the frozen archive reports. Preserved $dest."
else
 chmod 400 candidate.duckdb
 ln candidate.duckdb "$dest"
 echo "Verified $dest"
fi
