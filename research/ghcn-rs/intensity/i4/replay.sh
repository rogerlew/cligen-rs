#!/bin/bash
# From repository root. Optional new run directory and a verified I3 run.
set -euo pipefail
export LC_ALL=C POLARS_MAX_THREADS=1
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target/ghcn-rs}"
if [[ $CARGO_TARGET_DIR != /* ]]; then export CARGO_TARGET_DIR="$PWD/$CARGO_TARGET_DIR"; fi
packages=$PWD/docs/work-packages
i2=$packages/20261229-hourly-peaks-i2
i3=$packages/20261229-hourly-peaks-i3
i4=$packages/20261229-hourly-peaks-i4
pkg=$i4
prepare=surface
sample=condition
model=I4-v1
if [[ ${1:-} = --retrospective ]];then
  shift
  pkg=${i4}r
  prepare=response
  sample=retrospect
  model=I4R-v1
fi
art=$pkg/artifacts
src=$PWD/research/ghcn-rs
scripts=$src/intensity/i4
export USCRN=$i2/raw/noaa
export GHCNH=$packages/20261226-ghcn/raw/hourly
export GHCNH_DEV=$GHCNH/national/mask-1397b0e217b4e086/dev
export PATH="$GHCNH/national/bin:$PATH"
bin=$CARGO_TARGET_DIR/release/ghcn-storm-rain
mkdir -p "$pkg/raw"
run=${1:-"$pkg/raw/run-$(date -u +%Y%m%dT%H%M%SZ)-$$"}
mkdir "$run"
run=$(cd "$run" && pwd)
base=${2:-"$i3/raw/run"}
if [[ $# -lt 2 && ! -d $base ]];then bash "$src/intensity/i3/replay.sh" "$base";fi
base=$(cd "$base" && pwd)
stage=$base/stage
if [[ $prepare = response ]];then
  pre=${3:-"$i4/raw/run"}
  if [[ $# -lt 3 && ! -d $pre ]];then bash "$scripts/replay.sh" "$pre" "$base";fi
  pre=$(cd "$pre/parallel" && pwd)
  (cd "$pre" && shasum -a 256 -c "$i4/artifacts/"*.sha256)
fi
(
  cd "$stage"
  cmp us.csv "$i2/artifacts/us.csv"
  cmp events.csv "$i2/artifacts/events.csv"
  sed -E -n 's@  (hourly|reference)/dev/@  \1/@p' "$i2/artifacts/paired.sha256" >"$run/inputs.sha256"
  test "$(wc -l < "$run/inputs.sha256")" -eq 236
  shasum -a 256 -c "$run/inputs.sha256" >"$run/inputs.log"
)
(cd "$base/parallel" && shasum -a 256 -c "$i3/artifacts/outputs.sha256")
(cd "$i2/raw" && grep ' noaa/manifest' "$i2/artifacts/sources.sha256" |shasum -a 256 -c -)
cargo test --locked --manifest-path "$src/Cargo.toml" --bin ghcn-storm-rain
cargo build --locked --release --manifest-path "$src/Cargo.toml" --bin ghcn-storm-rain
for mode in parallel serial;do
  mkdir "$run/$mode"
  (
    cd "$run/$mode"
    if [[ $mode = serial ]];then export RAYON_NUM_THREADS=1;fi
    ln -s "$base/parallel/draws.parquet" rain.parquet
    ln -s "$base/parallel/scores.parquet" baseline.parquet
    ln -s "$base/parallel/neighbors.parquet" .
    "$bin" "$prepare" "$stage" .
    cmp inventory.csv "$art/inventory.csv"
    cmp pressure.csv "$i4/artifacts/pressure.csv"
    shasum -a 256 -c "$art/weather.sha256"
    if [[ $prepare = response ]];then
      ln -s "$pre/weather.parquet" pre.parquet
      ln -s "$pre/scores.parquet" pre_scores.parquet
      ln -s "$stage/hourly" .
      duckdb -bail -csv < "${scripts}r/check.sql"
    fi
    "$bin" "$sample" "$stage" .
    shasum -a 256 -c "$art/draws.sha256"
    "$bin" compare "$stage" .
    shasum -a 256 -c "$art/scores.sha256"
    for name in weather draws scores;do
      digest=$(cut -d' ' -f1 "$art/$name.sha256")
      printf '{"dataset":"%s","sha256":"%s","split":"dev","fixture":"I2","baseline":"I3-v1","model":"%s","seed":20261229,"members":256,"events":31818,"source":"NOAA USCRN and GHCNh","epoch":"2019-01-01T00:00:00Z","hours":35016}\n' "$name" "$digest" "$model" >"$name.json"
    done
    cmp bootstrap.csv "$art/bootstrap.csv"
  )
done
diff -qr "$run/parallel" "$run/serial"
(cd "$run/parallel" && duckdb -bail -csv <"$scripts/report.sql")
if [[ $prepare = response ]];then
  bash "${scripts}r/controls.sh" "$bin" "$stage" "$run/parallel"
  "$bin" contrasts "$stage" "$run/parallel"
  (cd "$run/parallel" && duckdb -bail -csv < "${scripts}r/contrast.sql")
else
  bash "$scripts/controls.sh" "$bin" "$stage" "$run/parallel"
fi
for f in "$art/"*.csv;do cmp "$f" "$run/parallel/$(basename "$f")";done
echo "Verified $run/parallel"
