#!/bin/zsh
set -euo pipefail
zmodload zsh/datetime
src=${0:A:h}
cd "$src/../../../.."
export CARGO_TARGET_DIR=$PWD/target/ghcn-rs RAYON_NUM_THREADS=${1:-8} POLARS_MAX_THREADS=${1:-8}
cd docs/work-packages/20261230-ghcn-rain-combined/raw
mkdir -p timed/{out,grid}
sed 's/rows.len() == 1496/rows.len() == 48/' "$src/../model.rs" >code/examples/timed.rs
cargo build --manifest-path code/Cargo.toml --release --locked --example timed
cd timed
for f in donors.parquet control.parquet edges.csv inputs era;do ln -sfn "../$f" "$f";done
ln -sfn ../panel.csv sites.csv
print 'trial,seconds'
for trial in 1 2 3;do
 t=$EPOCHREALTIME
 "$CARGO_TARGET_DIR/release/examples/timed" > fits.csv
 printf '%d,%.6f\n' "$trial" "$(( EPOCHREALTIME-t ))"
 for f in out/*.parquet; do cmp "$f" "../$f"; done
done
