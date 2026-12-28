#!/bin/sh
# Run from the repository root. Never replace an installed fixture.
set -eu
test "$#" -eq 1 || { echo 'usage: stage-prism-window.sh FIXTURE' >&2; exit 2; }
r=research/ghcn-rs
p=docs/work-packages/20261228-ghcnh-imputation
cache="$PWD/$p/raw/prism-window"
rain=${CARGO_TARGET_DIR:-target/ghcn-rs}/release/ghcn-rain
fx=$(realpath "$1")
test ! -L "$fx/inputs" && test ! -L "$fx/inputs/prism" || exit 2
"$r/stage-weather.sh" "$fx" prism
mkdir -p "$cache"
trial=$(mktemp -d "$cache/stage-XXXXXX")
"$r/predict-macos.sh" "$rain" "$fx" "$trial/prism" storm
(cd "$trial/prism" && shasum -a 256 -c -) < "$p/artifacts/storm-forecasts.sha256"
if test -e "$fx/inputs/prism"; then
    diff -qr "$trial/prism" "$fx/inputs/prism"
    rm "$trial/prism"/US* "$trial/prism/frozen.csv" "$trial/prism/scope"
    rmdir "$trial/prism"
else
    mv "$trial/prism" "$fx/inputs/prism"
fi
rmdir "$trial"
