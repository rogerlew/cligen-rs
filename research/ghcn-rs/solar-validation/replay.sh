#!/bin/bash
set -euo pipefail
r=research/ghcn-rs
v=$r/solar-validation
p=$PWD/docs/work-packages/20261228-solar-validation
a=$p/artifacts
raw=$p/raw
national=$PWD/docs/work-packages/20261226-ghcn/raw/hourly/national
export PATH="$national/bin:$PATH" POLARS_MAX_THREADS=1
export CARGO_TARGET_DIR="$PWD/target/ghcn-rs"
cargo build --locked --manifest-path "$r/Cargo.toml" --release --bin ghcn-solar
exe=$CARGO_TARGET_DIR/release/ghcn-solar
if [[ ! -d "$raw/fixture" || "${1:-}" == --restage ]]; then
  bash "$v/select.sh"
  cmp "$v/targets" "$raw/targets"
  (cd "$raw"; shasum -a256 -c "$a/source.sha256" >/dev/null)
  stage="$raw"
  if [[ -d "$raw/fixture" ]]; then
    stage=$(mktemp -d "$raw/check-XXXXXX")
    ln -s "$raw/noaa" "$stage/noaa"
    ln -s "$raw/era" "$stage/era"
  fi
  "$exe" stage-validation "$stage" "$national/mask-1397b0e217b4e086" > "$stage/preflight.csv"
  cmp "$a/preflight.csv" "$stage/preflight.csv"
  (cd "$stage/fixture"; shasum -a256 -c "$a/inputs.sha256" "$a/reference.sha256" >/dev/null)
fi
(cd "$raw/fixture"; shasum -a256 -c "$a/inputs.sha256" >/dev/null)
for workers in 10 1;do
  run=$(mktemp -d "$raw/replay-XXXXXX")
  RAYON_NUM_THREADS=$workers "$r/predict-macos.sh" "$exe" "$raw/fixture" "$run/forecasts" validation
  (cd "$run/forecasts"; shasum -a256 -c "$a/forecasts.sha256" >/dev/null)
done
bash "$v/score.sh" "$run/forecasts"
for name in paired summary sites; do cmp "$run/forecasts/$name.csv" "$a/$name.csv"; done
