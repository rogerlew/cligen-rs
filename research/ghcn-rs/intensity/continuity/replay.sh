#!/bin/bash
# Run from the repository root with the pinned development caches.
set -euo pipefail
export LC_ALL=C POLARS_MAX_THREADS=1
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target/ghcn-rs}"
if [[ $CARGO_TARGET_DIR != /* ]]; then export CARGO_TARGET_DIR="$PWD/$CARGO_TARGET_DIR"; fi
packages=$PWD/docs/work-packages
hourly=$packages/20261226-ghcn/raw/hourly
export PATH="$hourly/national/bin:$PATH"
i2=$packages/20261229-hourly-peaks-i2/artifacts
i3=$packages/20261229-hourly-peaks-i3
i4r=$packages/20261229-hourly-peaks-i4r
base=${I3_RUN:-$i3/raw/run}
weather=${I4R_RUN:-$i4r/raw/run}/parallel
dev=${GHCNH_DEV:-$hourly/national/mask-1397b0e217b4e086/dev}
pkg=$packages/20261229-storm-continuity
art=$pkg/artifacts
src=$PWD/research/ghcn-rs
sql=$src/intensity/continuity
bin=$CARGO_TARGET_DIR/release/ghcn-storm-continuity
mkdir -p "$pkg/raw"
run=${1:-"$pkg/raw/run-$(date -u +%Y%m%dT%H%M%SZ)-$$"}
mkdir "$run"
run=$(cd "$run" && pwd)
(
  cd "$base/stage"
  cmp us.csv "$i2/us.csv"
  cmp events.csv "$i2/events.csv"
  sed -E -n 's@  (hourly|reference)/dev/@  \1/@p' "$i2/paired.sha256" > "$run/stage.sha256"
  test "$(wc -l < "$run/stage.sha256")" -eq 236
  shasum -a 256 -c "$run/stage.sha256" > "$run/stage.log"
)
(cd "$base/parallel" && shasum -a 256 -c "$i3/artifacts/outputs.sha256")
(cd "$weather" && shasum -a 256 -c "$i4r/artifacts/weather.sha256")
cargo build --locked --release --manifest-path "$src/Cargo.toml" --bin ghcn-storm-continuity
sidecars() {
  while read -r digest file; do
    printf '{"dataset":"%s","sha256":"%s","split":"dev","epoch_utc":"2019-01-01","hours":35016,"experiment":"continuity","seed":20261229,"members":256,"pairs":2761,"peak_unit":"mm/h"}\n' "$file" "$digest" > "${file%.parquet}.json"
  done < "$1"
}
cd "$run"
ln -s "$base/stage" stage
ln -s "$base/parallel/"{draws,neighbors,scores}.parquet .
ln -s "$weather/weather.parquet" .
ln -s "$dev" dev
awk '{print substr($0,1,11),$2,$3}' "$hourly/ghcnh-station-list.txt" >coords.txt
duckdb -csv -bail < "$sql/stage.sql"
duckdb -csv -bail < "$sql/features.sql"
shasum -a 256 -c "$art/cache.sha256"
sidecars "$art/cache.sha256"
cmp inventory.csv "$art/inventory.csv"
for mode in parallel serial; do
  if [[ $mode = serial ]]; then export RAYON_NUM_THREADS=1; fi
  "$bin" "$run" "$run/$mode"
  (
    cd "$mode"
    shasum -a 256 -c "$art/output.sha256"
    sidecars "$art/output.sha256"
    duckdb -csv -bail < "$sql/report.sql"
    for receipt in "$art"/*.csv; do
      if [[ $(basename "$receipt") != inventory.csv ]]; then cmp "$receipt" "$(basename "$receipt")"; fi
    done
  )
done
diff -qr parallel serial
echo "Verified $run"
