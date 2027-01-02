#!/bin/sh
# Replay the masked development experiments with a cached annual gauge fixture.
set -eu
test "$#" -eq 2 || { echo 'usage: replay-storm.sh FIXTURE NEW_DIRECTORY' >&2; exit 2; }
r=research/ghcn-rs
rain=${CARGO_TARGET_DIR:-target/ghcn-rs}/release/ghcn-rain
art=docs/work-packages/20261228-ghcnh-imputation/artifacts
sql="$PWD/$r/sql"
mkdir "$2"
for scope in storm draws; do
    prefix=storm
    actions='score events blocks thresholds'
    if test "$scope" = draws; then
        prefix=storm-draws
        actions='score events'
    fi
    "$r/predict-macos.sh" "$rain" "$1" "$2/$scope" "$scope"
    (cd "$2/$scope" && shasum -a 256 -c -) < "$art/$prefix-forecasts.sha256"
    for action in $actions; do
        file="$prefix-$action.csv"
        "$rain" "$action" "$1" "$2/$scope" "$scope" > "$2/$file"
        cmp "$2/$file" "$art/$file"
    done
done
compare_era5() {
    grep ',era5,' "$1/$2.csv" > "$1/$2-era5.csv"
    grep ',era5,' "$art/$3.csv" > "$1/$3-era5.csv"
    cmp "$1/$2-era5.csv" "$1/$3-era5.csv"
}
compare_era5 "$2" storm-score window-fifty
compare_era5 "$2" storm-events regional-events
cp "$art/window-fifty.csv" "$2/"
(cd "$2" && duckdb -no-agent -batch -bail -list :memory: < "$sql/storm-summary.sql")
for file in storm-pairs.csv storm-spread.csv; do
    cmp "$2/$file" "$art/$file"
done
