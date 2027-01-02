#!/bin/bash
# Offline from the project root with pinned NOAA and Open-Meteo sources.
set -euo pipefail
r=research/ghcn-rs
v=$r/solar-forcing
d=$PWD/docs/work-packages
p=$d/20261228-solar-forcing
a=$p/artifacts
export PATH="$d/20261226-ghcn/raw/hourly/national/bin:$PATH"
export CARGO_TARGET_DIR=$PWD/target/ghcn-rs POLARS_MAX_THREADS=1 RAYON_NUM_THREADS=10
cargo build --release --locked --manifest-path "$r/Cargo.toml" --bin ghcn-solar --bin ghcn-solar-forcing
work=$p/raw
if [[ -d "$work/source" || -e "$work/archive.duckdb" ]];then
  work=$(mktemp -d "$p/raw/replay-XXXXXX")
  for source in noaa era;do ln -s "$p/raw/$source" "$work/$source";done
fi
(cd "$work";shasum -a256 -c "$a/source.sha256" >/dev/null)
"$CARGO_TARGET_DIR/release/ghcn-solar" pack-forcing "$work" > "$work/inventory.csv"
bash "$v/stage.sh" "$work"
cmp "$a/preflight.csv" "$work/preflight.csv"
cmp "$a/inputs.sha256" "$work/inputs.sha256"
for phase in dev confirm;do
  bash "$v/predict.sh" "$work" "$phase"
  cmp "$a/$phase.sha256" "$work/$phase.sha256"
  bash "$v/score.sh" "$work" "$phase"
  for part in ci summary sites support;do cmp "$a/$phase-$part.csv" "$work/$phase-$part.csv";done
done
bash "$v/transfer.sh" "$work"
for f in application.csv application.sha256 sensitivity.csv dark-audit.csv;do cmp "$work/$f" "$a/$f";done
RAYON_NUM_THREADS=1 "$r/predict-macos.sh" "$CARGO_TARGET_DIR/release/ghcn-solar-forcing" "$work/transfer/apply" "$work/single" transfer
diff -qr "$work/single" "$work/outputs/apply"
echo "Verified whole-station replay in $work"
