#!/bin/sh
# Rebuild sparse estimates, verify identities, then score and compare paired reports.
set -eu
test "$#" -eq 2 || { echo 'usage: replay-prism-window.sh FIXTURE NEW_DIRECTORY' >&2; exit 2; }
r=research/ghcn-rs
art=docs/work-packages/20261228-ghcnh-imputation/artifacts
sql="$PWD/$r/sql"
rain=${CARGO_TARGET_DIR:-target/ghcn-rs}/release/ghcn-rain
mkdir "$2"
"$r/predict-macos.sh" "$rain" "$1" "$2/prism" prism
(cd "$2/prism" && shasum -a 256 -c -) < "$art/prism-forecasts.sha256"
for action in audit score blocks events daily; do
    file="prism-$action.csv"
    "$rain" "$action" "$1" "$2/prism" prism > "$2/$file"
    cmp "$2/$file" "$art/$file"
done
cp "$art/storm-score.csv" "$2/"
(cd "$2" && duckdb -no-agent -batch -bail -list :memory: < "$sql/prism-pairs.sql")
cmp "$2/prism-pairs.csv" "$art/prism-pairs.csv"
