#!/bin/zsh
# Run from the checkout root after replay-regions.sh.
set -eu
zmodload zsh/datetime
r=research/ghcn-rs
p="$PWD/docs/work-packages/20261228-ghcnh-imputation"
fx="$p/raw/final"
reg="$PWD/target/ghcn-rs/release/ghcn-regions"
trial=$(mktemp -d "$p/raw/regions/timing.XXXXXX")
echo "Fresh predictions in $trial" >&2
echo iteration,predict_s,score_s,total_s
for j in 0 1 2 3 4 5; do
    dest="$trial/r$j"
    before=$EPOCHREALTIME
    "$r/predict-macos.sh" "$reg" "$fx" "$dest" regions
    split=$EPOCHREALTIME
    "$reg" score "$fx/private" "$dest" > "$dest.csv"
    end=$EPOCHREALTIME
    cmp "$dest.csv" "$p/artifacts/regional-scores.csv"
    printf '%d,%.5f,%.5f,%.5f\n' "$j" "$((split-before))" "$((end-split))" "$((end-before))"
done
