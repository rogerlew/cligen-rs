#!/bin/sh
# Run from the repository root. Never replace an installed fixture.
set -eu
test "$#" -eq 1 || { echo 'usage: stage-prism-window.sh FIXTURE' >&2; exit 2; }
r=research/ghcn-rs
p=docs/work-packages/20261228-ghcnh-imputation
cache="$PWD/$p/raw/prism-window"
rain=${CARGO_TARGET_DIR:-target/ghcn-rs}/release/ghcn-rain
sql="$PWD/$r/sql"
fx=$(realpath "$1")
test ! -L "$fx/inputs" && test ! -L "$fx/inputs/prism" || exit 2
"$r/fetch-prism-window.sh"
for year in 2019 2020 2021 2022; do
    end="$year-12-31"
    if test "$year" = 2022; then end=2022-01-01; fi
    head -n 11 "$cache/$year.csv" | tr -d '\r' | sed '9,10d' > "$cache/$year.meta"
    diff - "$cache/$year.meta" <<META
PRISM Time Series Data
Locations: 41
Climate variable: ppt
Spatial resolution: 800m
Period: $year-01-01 - $end
Dataset: AN91d
PRISM day definition: 24 hours ending at 1200 UTC on the day shown
Grid Cell Interpolation: Off
Name,Longitude,Latitude,Elevation (m),Date,ppt (mm)
META
done
(cd "$cache" && duckdb -no-agent -batch -bail -list :memory: < "$sql/prism-window.sql")
(cd "$cache" && shasum -a 256 -c <<'HASH'
f3ada1e86eb7230a4247a113265d54fae90b912cc9aca05cee01ba405e324825  normalized.csv
HASH
)
trial=$(mktemp -d "$cache/stage-XXXXXX")
"$r/predict-macos.sh" "$rain" "$fx" "$trial/prism" storm
(cd "$trial/prism" && shasum -a 256 -c -) < "$p/artifacts/storm-forecasts.sha256"
cp "$cache/normalized.csv" "$trial/prism/"
if test -e "$fx/inputs/prism"; then
    diff -qr "$trial/prism" "$fx/inputs/prism"
    rm "$trial/prism"/US* "$trial/prism/frozen.csv" "$trial/prism/scope" "$trial/prism/normalized.csv"
    rmdir "$trial/prism"
else
    mv "$trial/prism" "$fx/inputs/prism"
fi
rmdir "$trial"
