#!/bin/bash
# Run from repository root with optional new run path and I3 run.
set -euo pipefail
export LC_ALL=C POLARS_MAX_THREADS=1
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target/ghcn-rs}"
if [[ $CARGO_TARGET_DIR != /* ]]; then export CARGO_TARGET_DIR="$PWD/$CARGO_TARGET_DIR"; fi
packages=$PWD/docs/work-packages
i2=$packages/20261229-hourly-peaks-i2
i3=$packages/20261229-hourly-peaks-i3
pkg=$packages/20261229-hourly-peaks-i5
art=$pkg/artifacts
src=$PWD/research/ghcn-rs
scripts=$src/intensity/i5
export PATH="$packages/20261226-ghcn/raw/hourly/national/bin:$PATH"
bin=$CARGO_TARGET_DIR/release/ghcn-storm-rain
mkdir -p "$pkg/raw"
run=${1:-"$pkg/raw/run-$(date -u +%Y%m%dT%H%M%SZ)-$$"}
mkdir "$run"
run=$(cd "$run" && pwd)
i3run=${2:-"$i3/raw/run"}
if [[ $# -lt 2 && ! -d $i3run ]];then bash "$src/intensity/i3/replay.sh" "$i3run";fi
STAGE=$(cd "$i3run/stage" && pwd)
export STAGE
base=$(cd "$i3run/parallel" && pwd)
(
  cd "$STAGE"
  cmp us.csv "$i2/artifacts/us.csv"
  cmp events.csv "$i2/artifacts/events.csv"
  sed -E -n 's@  (hourly|reference)/dev/@  \1/@p' "$i2/artifacts/paired.sha256" >"$run/inputs.sha256"
  test "$(wc -l < "$run/inputs.sha256")" -eq 236
  shasum -a 256 -c "$run/inputs.sha256" >"$run/inputs.log"
)
(cd "$base" && shasum -a 256 -c "$i3/artifacts/outputs.sha256")
cache=${I5_CACHE:-"$pkg/raw"}
bash "$scripts/fetch.sh" "$cache"
I5_CACHE=$(cd "$cache" && pwd)
export I5_CACHE
cargo test --locked --manifest-path "$src/Cargo.toml" --bin ghcn-storm-rain
cargo build --locked --release --manifest-path "$src/Cargo.toml" --bin ghcn-storm-rain
for mode in parallel serial;do
  mkdir "$run/$mode"
  (
  cd "$run/$mode"
  if [[ $mode = serial ]];then export RAYON_NUM_THREADS=1;fi
  ln -s "$STAGE/hourly" hourly
  ln -s "$base/scores.parquet" baseline.parquet
  "$bin" era5 "$STAGE" .
  cmp cells.csv "$art/cells.csv"
  cmp strips.sha256 "$art/strips.sha256"
  shasum -a 256 -c "$art/cache.sha256"
  duckdb -csv -bail <"$scripts/preflight.sql"
  cmp inventory.csv "$art/inventory.csv"
  for g in thermo flow joint early terrain; do
    mkdir "$g"
    if [[ $g = terrain ]];then
      bash "$scripts/terrain.sh" "$packages/20261226-ghcn/raw/ned1/2024/ned1-2024.vrt"
      duckdb -csv -bail <"$scripts/terrain.sql"
      shasum -a 256 -c "$art/terrain.sha256"
    else
      ln -s ../features.parquet "$g/"
    fi
    ln -s "$base/neighbors.parquet" "$g/"
    ln -s "$base/draws.parquet" "$g/rain.parquet"
    "$bin" "i5-predict-$g" "$STAGE" "$g"
  done
  shasum -a 256 */draws.parquet >draws.sha256
  cmp draws.sha256 "$art/draws.sha256"
  for g in thermo flow joint early terrain; do
    "$bin" "i5-score-$g" "$STAGE" "$g"
  done
  shasum -a 256 */scores.parquet >scores.sha256
  { head -1 thermo/bootstrap.csv
    for g in thermo flow joint early terrain;do tail -n+2 "$g/bootstrap.csv";done
  } > bootstrap.csv
  cmp scores.sha256 "$art/scores.sha256"
  cmp bootstrap.csv "$art/bootstrap.csv"
  { cat "$art/cache.sha256" draws.sha256 scores.sha256
    grep 'parquet' "$art/terrain.sha256"
  } | while read -r digest file;do
    printf '{"dataset":"%s","sha256":"%s","split":"dev","fixture":"I2","baseline":"I3-v1","model":"I5-v1","seed":20261229,"members":256,"events":31818,"source":"NOAA USCRN, USGS 3DEP and modified Copernicus ERA5 via WeatherBench 2","epoch":"2019-01-01T00:00:00Z","hours":35016,"grid_step_degrees":1.5,"step_hours":6}\n' "$file" "$digest" >"${file%.parquet}.json"
  done
  )
done
diff -qr "$run/parallel" "$run/serial"
cd "$run/parallel"
duckdb -csv -bail <"$scripts/report.sql"
for f in "$art/"*.csv;do cmp "$f" "$(basename "$f")";done
if "$bin" i5-score-thermo "$STAGE" joint >../mismatch.log 2>&1;then exit 1;fi
grep -q 'use_instability' ../mismatch.log
mkdir withdraw
ln -s "$base/neighbors.parquet" withdraw/
duckdb -csv -bail -c "COPY (SELECT key,peak_hour,early_hour,NULL::DOUBLE AS peak_tt,NULL::DOUBLE AS peak_water,NULL::DOUBLE AS peak_omega700,NULL::DOUBLE AS peak_omega500,NULL::DOUBLE AS peak_steering,NULL::DOUBLE AS peak_shear
  FROM 'features.parquet') TO 'withdraw/features.parquet' (FORMAT PARQUET)"
"$bin" i5-predict-joint "$STAGE" withdraw
duckdb -csv -bail <"$scripts/withdraw.sql"
echo "Verified $run/parallel"
