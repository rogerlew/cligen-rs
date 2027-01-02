#!/bin/zsh
# Run from the repository root. All six scopes must match their frozen shards.
set -eu
zmodload zsh/datetime
(( $# == 2 )) || { echo 'usage: replay-epistat.zsh FIXTURE NEW_DIRECTORY' >&2; exit 2; }
r=research/ghcn-rs
art=docs/work-packages/20261228-ghcnh-imputation/artifacts
rain="${CARGO_TARGET_DIR:-target/ghcn-rs}/release/ghcn-rain"
export POLARS_MAX_THREADS=1
dest=$2
mkdir "$dest"
arms=(station weather prism station-no-anchors weather-no-anchors prism-no-anchors)
echo 'scope,workers,trial,predict_s,score_s,total_s' > "$dest/timing.csv"
for trial in 0 1 2 3; do
    export RAYON_NUM_THREADS=10
    if (( trial == 0 )); then export RAYON_NUM_THREADS=1; fi
    mkdir "$dest/$trial"
    for arm in $arms; do
        run="$dest/$trial/$arm"
        start=$EPOCHREALTIME
        "$r/predict-macos.sh" "$rain" "$1" "$run" "mice-$arm"
        split=$EPOCHREALTIME
        "$rain" score "$1" "$run" "mice-$arm" > "$run-score.csv"
        finish=$EPOCHREALTIME
        printf '%s,%d,%d,%.6f,%.6f,%.6f\n' "mice-$arm" "$RAYON_NUM_THREADS" "$trial" \
            "$((split-start))" "$((finish-split))" "$((finish-start))" >> "$dest/timing.csv"
        if (( trial > 0 )); then
            cmp "$run-score.csv" "$dest/0/$arm-score.csv"
        fi
    done
    (cd "$dest/$trial" && shasum -a 256 -c -) < "$art/epistat-forecasts.sha256"
done
for action in score blocks events; do
    files=()
    for arm in $arms; do
        run="$dest/0/$arm"
        if [[ $action != score ]]; then
            "$rain" "$action" "$1" "$run" "mice-$arm" > "$run-$action.csv"
        fi
        files+=("$run-$action.csv")
    done
    awk 'FNR>1||NR==1' $files > "$dest/$action.csv"
    cmp "$dest/$action.csv" "$art/epistat-$action.csv"
done
cp "$art/prism-score.csv" "$dest/"
(cd "$dest" && duckdb -no-agent -batch -bail -list :memory:) < "$r/sql/epistat-pairs.sql"
cmp "$dest/pairs.csv" "$art/epistat-pairs.csv"
