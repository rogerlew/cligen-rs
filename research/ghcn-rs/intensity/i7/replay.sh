#!/bin/bash
# Repository root. Optional fresh output directory, then an existing I6 run.
set -euo pipefail
export LC_ALL=C POLARS_MAX_THREADS=1
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target/ghcn-rs}"
if [[ $CARGO_TARGET_DIR != /* ]];then export CARGO_TARGET_DIR="$PWD/$CARGO_TARGET_DIR";fi
packages=$PWD/docs/work-packages
export PATH="$packages/20261226-ghcn/raw/hourly/national/bin:$PATH"
src=$PWD/research/ghcn-rs
scripts=$src/intensity/i7
pkg=$packages/20261229-hourly-peaks-i7
art=$pkg/artifacts
i2=$packages/20261229-hourly-peaks-i2
i6=$packages/20261229-hourly-peaks-i6
mkdir -p "$pkg/raw"
run=${1:-"$pkg/raw/run-$(date -u +%Y%m%dT%H%M%S)-$$"}
mkdir "$run"
run=$(cd "$run" && pwd)
native=${I2_NATIVE:-"$i2/raw/preflight"}
(native=$(cd "$native" && pwd); cd "$native";shasum -a 256 -c "$i2/artifacts/native.sha256") >"$run/native.log"
shasum -a 256 -c "$i6/artifacts/freeze.sha256" >"$run/freeze.log"
base=${2:-"$i6/raw/locked"}
if [[ $# -lt 2 && ! -d $base ]];then
  base=$run/i6
  bash "$src/intensity/i6/predict.sh" "$base"
fi
base=$(cd "$base" && pwd)
(cd "$base/stage"
 for f in us.csv de.csv events.csv;do cmp "$f" "$i2/artifacts/$f";done
 sed -E -n -e 's@  (hourly|reference)/dev/@  \1/@p' \
  -e 's@  hourly/(spatial|temporal|external)/@  \1/@p' "$i2/artifacts/paired.sha256" > "$run/inputs.sha256"
 test "$(wc -l < "$run/inputs.sha256")" -eq 400
 shasum -a 256 -c "$run/inputs.sha256" > "$run/inputs.log")
(cd "$base/parallel" && shasum -a 256 -c "$i6/artifacts/forecasts.sha256")
grid=$packages/20261229-hourly-peaks/raw/kg.bin
if [[ ! -f $grid ]];then
  grid=$run/kg.bin
  curl -fLsS --retry 3 https://ndownloader.figshare.com/files/12407516 -o "$run/maps.zip"
  echo "a33f861200e32e80d5615bba1350ceeb8b0f5e6a6ffdc18b2d1715a3293d7b4b  $run/maps.zip" |shasum -a 256 -c -
  gdal_translate -q -of ENVI "/vsizip/$run/maps.zip/Beck_KG_V1_present_0p083.tif" "$grid"
fi
echo "bce9911d911b2e9ab27e554543cdf9469bf51120ac49c022dceba17b27883929  $grid" |shasum -a 256 -c -
cargo test --locked --manifest-path "$src/Cargo.toml" --bin ghcn-storm-station --bin ghcn-intensity
cargo build --release --locked --manifest-path "$src/Cargo.toml" --bin ghcn-storm-station
bin=$CARGO_TARGET_DIR/release/ghcn-storm-station
"$bin" inventory "$base" "$native" "$grid" "$run"
cmp "$run/inventory.csv" "$art/inventory.csv"
for mode in parallel serial;do
  dest=$run/$mode
  mkdir "$dest"
  if [[ $mode = serial ]];then export RAYON_NUM_THREADS=1;fi
  "$bin" compare "$base" "$native" "$grid" "$dest"
  (cd "$dest"
   shasum -a 256 -c "$art/output.sha256"
   digest=$(cut -d' ' -f1 "$art/output.sha256")
   printf '{"sha256":"%s","data":"parameters.parquet","source":"I2 native, I6 multiple pulses, I0 factors","window":[1996,2025],"sample":[2019,2025],"seed":20261229,"members":256,"units":"mm/h for mx and matched, probabilities for timepk and ties, in/h for mx_in_h","omit_zero":"all eligible years","status":"development"}\n' "$digest" > parameters.json
   duckdb -csv -bail < "$scripts/report.sql"
   for f in "$art/"*.csv;do cmp "$f" "$(basename "$f")";done)
done
diff -qr "$run/parallel" "$run/serial"
echo "Verified $run/parallel"
