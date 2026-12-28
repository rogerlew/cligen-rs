#!/bin/bash
# From repo root with a sealed input directory and a fresh output path.
set -euo pipefail
[[ $# == 3 && $1 = /* && $2 = /* && $3 = /* ]] || { echo "replay.sh BINARY STAGE NEW_DIR (absolute paths)" >&2; exit 2; }
r=$PWD/research/ghcn-rs/humidity
a=$PWD/docs/work-packages/20261228-humidity/artifacts
cmp "$2/input.sha256" "$a/input.sha256"
cmp "$2/truth.sha256" "$a/truth.sha256"
"$r/predict.zsh" "$1" "$2" "$3"
cmp "$3/forecasts.sha256" "$a/forecasts.sha256"
"$1" score "$2/fixture" "$3/10-1/C" "$3/10-1/D" > "$3/scores.csv"
cp "$a/sites.csv" "$3/"
(
    cd "$3"
    duckdb -no-agent -batch -bail :memory: < "$r/summary.sql" > paired.log
    cmp scores.csv "$a/scores.csv"
    cmp summary.csv "$a/summary.csv"
    mkdir initial
    grep -v ',H9,' scores.csv > initial/scores.csv
    cd initial
    cp "$a/initial/"* .
    shasum -a 256 -c "$a/initial.sha256"
)
echo 'Humidity replay matched forecasts, scores and summary.'
