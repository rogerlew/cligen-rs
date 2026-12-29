#!/bin/bash
# Reproduce the completed 2018 test from the repository root.
set -euo pipefail
export LC_ALL=C POLARS_MAX_THREADS=1
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target/ghcn-rs}"
if [[ $CARGO_TARGET_DIR != /* ]]; then export CARGO_TARGET_DIR="$PWD/$CARGO_TARGET_DIR"; fi
packages=$PWD/docs/work-packages
export PATH="$packages/20261226-ghcn/raw/hourly/national/bin:$PATH"
i2=$packages/20261229-hourly-peaks-i2/artifacts
i3=$packages/20261229-hourly-peaks-i3/artifacts
continuity=$packages/20261229-storm-continuity
pkg=$packages/20261229-rate-validation
src=$PWD/research/ghcn-rs
sql=$src/intensity/validation
bin=$CARGO_TARGET_DIR/release/ghcn-storm-continuity
input=${CONTINUITY_RUN:-$continuity/raw/verified}
input=$(cd "$input" && pwd)
mkdir -p "$pkg/raw"
run=${1:-"$pkg/raw/run-$(date -u +%Y%m%dT%H%M%SZ)-$$"}
mkdir "$run"
run=$(cd "$run" && pwd)
(
  cd "$input/stage"
  cmp us.csv "$i2/us.csv"
  cmp events.csv "$i2/events.csv"
  sed -E -n 's@  (hourly|reference)/dev/@  \1/@p' "$i2/paired.sha256" > "$run/stage.sha256"
  test "$(wc -l < "$run/stage.sha256")" -eq 236
  shasum -a 256 -c "$run/stage.sha256" > "$run/stage.log"
)
(
  cd "$input"
  shasum -a 256 -c "$i3/outputs.sha256"
  shasum -a 256 -c "$continuity/artifacts/cache.sha256"
  cd parallel
  shasum -a 256 -c "$continuity/artifacts/output.sha256"
)
art=$pkg/artifacts
shasum -a 256 -c "$pkg/freeze.sha256" > "$run/freeze.log"
bash "$sql/fetch.sh"
cargo build --locked --release --manifest-path "$src/Cargo.toml" --bin ghcn-storm-continuity
"$bin" "$input" "$run/control" --rate
(cd "$run/control"
  prior=$packages/20261229-burst-rate/artifacts
  shasum -a 256 -c "$prior/output.sha256"
  cmp intervals.csv "$prior/intervals.csv"
)
"$bin" --2018-stage "$pkg/raw/noaa" "$i2/us.csv" "$run/stage"
sidecars() {
  while read -r digest file; do
    printf '{"dataset":"%s","sha256":"%s","epoch_utc":"2018-01-01","hours":8760,"stop_exclusive":8592,"key_offset":70000,"events":815,"role":"validation","freeze":"0d02b61"}\n' "$file" "$digest" > "${file%.parquet}.json"
  done < "$1"
}
(cd "$run/stage"
  cmp inventory.csv "$art/inventory.csv"
  shasum -a 256 -c "$art/stage.sha256"
  sidecars "$art/stage.sha256"
)
for mode in parallel serial; do
  if [[ $mode = serial ]]; then export RAYON_NUM_THREADS=1; fi
  "$bin" --2018-predict "$input" "$run/stage/input.parquet" "$run/$mode"
  (cd "$run/$mode"
    shasum -a 256 -c "$art/forecast.sha256"
    sidecars "$art/forecast.sha256"
  )
done
diff -qr "$run/parallel" "$run/serial"
shasum -a 256 -c "$pkg/freeze.sha256" >> "$run/freeze.log"
"$bin" --2018-score "$run/parallel/forecast.parquet" "$run/stage/reference.parquet" "$run/results"
cd "$run/results"
shasum -a 256 -c "$art/observed.sha256"
duckdb -csv -bail < "$sql/report.sql"
for file in metrics.csv errors.csv intervals.csv omissions.csv; do cmp "$file" "$art/$file"; done
duckdb -bail -c "COPY (FROM read_csv('observed.csv',types={'key':'UBIGINT'})) TO 'observed.parquet' (FORMAT PARQUET)"
shasum -a 256 observed.parquet > observed.sha256
sidecars observed.sha256
rm observed.csv
echo "Verified $run"
