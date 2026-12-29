#!/bin/bash
# Repository root. Give a new run path, optionally followed by an I2 fixture directory.
set -euo pipefail
export LC_ALL=C POLARS_MAX_THREADS=1
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target/ghcn-rs}"
if [[ $CARGO_TARGET_DIR != /* ]]; then export CARGO_TARGET_DIR="$PWD/$CARGO_TARGET_DIR"; fi
export PATH="$PWD/docs/work-packages/20261226-ghcn/raw/hourly/national/bin:$PATH"
base=$PWD/docs/work-packages/20261229-hourly-peaks-i2
pkg=$PWD/docs/work-packages/20261229-hourly-peaks-i3
src=$PWD/research/ghcn-rs
scripts=$src/intensity/i3
bin=$CARGO_TARGET_DIR/release/ghcn-storm-rain
mkdir -p "$pkg/raw"
run=${1:-"$pkg/raw/run-$(date -u +%Y%m%dT%H%M%SZ)-$$"}
fixture=${2:-"$base/raw/fixture"}
mkdir "$run"
run=$(cd "$run" && pwd)
stage=$run/stage
mkdir "$stage"
cp "$base/artifacts/"{us,events}.csv "$stage/"
for role in hourly reference;do
  mkdir "$stage/$role"
  cp "$fixture/$role/dev/"*.parquet "$stage/$role/"
done
(
  cd "$stage"
  sed -E -n 's@  (hourly|reference)/dev/@  \1/@p' "$base/artifacts/paired.sha256" >inputs.sha256
  test "$(wc -l <inputs.sha256)" -eq 236
  shasum -a 256 -c inputs.sha256 >inputs.log
  duckdb -csv -bail -c "SELECT IF(count(*)=31818 AND quantile_disc(p30,0.95)=1400
    AND countif(p30>1400)=1588,'pass',error('threshold drift')) AS threshold FROM 'reference/*.parquet'"
)
cargo test --locked --manifest-path "$src/Cargo.toml" --bin ghcn-storm-rain
cargo build --locked --release --manifest-path "$src/Cargo.toml" --bin ghcn-storm-rain
for mode in parallel serial; do
  if [[ $mode = serial ]]; then export RAYON_NUM_THREADS=1; fi
  mkdir "$run/$mode"
  (
    cd "$run/$mode"
    "$bin" index "$stage" .
    "$bin" predict "$stage" .
    grep -v scores.parquet "$pkg/artifacts/outputs.sha256" | shasum -a 256 -c -
    "$bin" score "$stage" .
    shasum -a 256 -c "$pkg/artifacts/outputs.sha256"
    duckdb -csv -bail <"$scripts/report.sql"
    for file in "$pkg"/artifacts/*.csv;do cmp "$file" "$(basename "$file")";done
    while read -r digest file; do
      printf '{"dataset":"%s","sha256":"%s","split":"dev","fixture":"I2","model":"I3-v1","seed":20261229,"members":256,"ticks_per_mm":360000,"bin_minutes":5,"events":31818}\n' "$file" "$digest" > "${file%.parquet}.json"
    done < "$pkg/artifacts/outputs.sha256"
  )
done
diff -qr "$run/parallel" "$run/serial"
bash "$scripts/isolation.sh" "$bin" "$run"
echo "Verified $run"
