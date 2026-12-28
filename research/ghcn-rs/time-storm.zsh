#!/bin/zsh
set -eu
zmodload zsh/datetime
(( $# == 2 )) || { echo 'usage: time-storm.zsh FIXTURE NEW_DIRECTORY' >&2; exit 2; }
r=research/ghcn-rs
rain=${CARGO_TARGET_DIR:-target/ghcn-rs}/release/ghcn-rain
art=docs/work-packages/20261228-ghcnh-imputation/artifacts
mkdir "$2"
echo 'scope,trial,predict_s,score_s,total_s'
for scope in storm draws; do
    prefix=storm
    if [[ $scope == draws ]]; then prefix=storm-draws; fi
    for trial in 0 1 2 3 4 5; do
        dest="$2/$scope-$trial"
        start=$EPOCHREALTIME
        "$r/predict-macos.sh" "$rain" "$1" "$dest" "$scope"
        split=$EPOCHREALTIME
        "$rain" score "$1" "$dest" "$scope" > "$dest.csv"
        finish=$EPOCHREALTIME
        (cd "$dest" && shasum -a 256 -c - >&2) < "$art/$prefix-forecasts.sha256"
        cmp "$dest.csv" "$art/$prefix-score.csv"
        printf '%s,%d,%.6f,%.6f,%.6f\n' "$scope" "$trial" "$((split-start))" "$((finish-split))" "$((finish-start))"
    done
done
