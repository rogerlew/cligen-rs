#!/bin/zsh
set -eu
zmodload zsh/datetime
r=research/ghcn-rs
root=$PWD/docs/work-packages/20261228-solar-forcing/raw
exe=$PWD/target/ghcn-rs/release/ghcn-solar-forcing
out=$(mktemp -d "$root/timing-XXXXXX")
export POLARS_MAX_THREADS=1 RAYON_NUM_THREADS=10
for i in {0..5};do
  t=$EPOCHREALTIME
  "$r/predict-macos.sh" "$exe" "$root/transfer/apply" "$out/t$i" transfer
  printf "%d %.6f\n" "$i" $((EPOCHREALTIME-t))
  diff -qr "$root/outputs/apply" "$out/t$i"
done
