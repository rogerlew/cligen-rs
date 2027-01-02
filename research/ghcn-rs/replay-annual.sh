#!/bin/sh
# Compare only frozen prediction identities and aggregate development reports.
set -eu
test "$#" -eq 2 || { echo 'usage: replay-annual.sh FIXTURE NEW_DIRECTORY' >&2; exit 2; }
r=research/ghcn-rs
rain=${CARGO_TARGET_DIR:-target/ghcn-rs}/release/ghcn-rain
art=docs/work-packages/20261228-ghcnh-imputation/artifacts
sql="$PWD/$r/sql"
mkdir "$2"
for scope in all fifty prior; do
    "$r/predict-macos.sh" "$rain" "$1" "$2/$scope" "$scope"
    "$rain" score "$1" "$2/$scope" "$scope" > "$2/window-$scope.csv"
    cmp "$2/window-$scope.csv" "$art/window-$scope.csv"
done
(cd "$2" && duckdb -no-agent -batch -bail -list :memory: < "$sql/rain-paired.sql")
cmp "$2/window-paired.csv" "$art/window-paired.csv"
(cd "$2" && shasum -a 256 -c -) < "$art/window-forecasts.sha256"
