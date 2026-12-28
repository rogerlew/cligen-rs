#!/bin/bash
set -euo pipefail
d=$PWD/docs/work-packages/20261228-solar-forcing
v=$PWD/research/ghcn-rs
exe=$PWD/target/ghcn-rs/release/ghcn-solar-forcing
raw=$1
phase=$2
case $phase in
  dev) folds=(0 1 2 3 4);;
  confirm|apply) folds=("$phase");;
  *) exit 1;;
esac
(cd "$raw"; shasum -a256 -c "$d/artifacts/inputs.sha256" >/dev/null)
export POLARS_MAX_THREADS=1
for workers in 10 1;do
  for fold in "${folds[@]}";do
    parent="$raw/runs/$workers/$phase"
    mkdir -p "$parent"
    RAYON_NUM_THREADS=$workers "$v/predict-macos.sh" "$exe" "$raw/folds/$fold" "$parent/$fold" forcing
  done
done
diff -qr "$raw/runs/1/$phase" "$raw/runs/10/$phase"
(cd "$raw/runs/10";LC_ALL=C shasum -a256 "$phase"/*/*) >"$raw/$phase.sha256"
