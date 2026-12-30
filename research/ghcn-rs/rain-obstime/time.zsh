#!/bin/zsh
# Measure the full native comparison batch, including the D5 fit on masked observations.
set -euo pipefail
zmodload zsh/datetime
src=${0:A:h}
cd "$src/../../.."
export CARGO_TARGET_DIR=$PWD/target/ghcn-rs RAYON_NUM_THREADS=8 POLARS_MAX_THREADS=8
cd docs/work-packages/20261230-ghcn-rain-obstime/raw
mkdir -p trials/{out,grid,timed,soft}
cp prior/code/examples/{shared,base,controls}.rs code/examples/
sed 's/rows.len() == 1496/rows.len() == 48/' "$src/../rain-combined/model.rs" >code/examples/clock_base.rs
sed 's|prior/out/|out/|;s|prior/grid/|grid/|' "$src/obstime.rs" >code/examples/clock_adjust.rs
cargo build --manifest-path code/Cargo.toml --release --locked --example clock_base --example clock_adjust
cd trials
for f in donors.parquet control.parquet edges.csv inputs era;do ln -sfn "../prior/$f" "$f";done
ln -sfn ../prior prior
ln -sfn ../reported.parquet reported.parquet
ln -sfn ../panel.csv sites.csv
print 'workers,trial,seconds'
for trial in 1 2 3;do
 t=$EPOCHREALTIME
 "$CARGO_TARGET_DIR/release/examples/clock_base" > fits.csv
 "$CARGO_TARGET_DIR/release/examples/clock_adjust" > uptake.csv
 printf '8,%d,%.6f\n' "$trial" "$(( EPOCHREALTIME-t ))"
 files=(timed/*.parquet)
 (( ${#files} == 48 ))
 for f in $files;do
  cmp "$f" "../$f"
  cmp "soft/${f:t}" "../soft/${f:t}"
  cmp "out/${f:t}" "../prior/out/${f:t}"
 done
done
