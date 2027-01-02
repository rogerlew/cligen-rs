#!/bin/sh
# End-to-end verification with existing local fixtures. No external benchmark.
set -eu
test "$#" -eq 3 || { echo 'usage: replay-development.sh BINARY FIXTURE NEW_OUTPUT' >&2; exit 2; }
bin=$1
fx=$2
out=$3
r=research/ghcn-rs
artifacts=docs/work-packages/20261228-ghcnh-imputation/artifacts
mkdir "$out"
cmp "$fx/preflight.json" "$artifacts/preflight.json"
for method in controls neighbors taper; do
    scope="$method:all"
    if test "$method" = controls; then scope=all; fi
    "$r/predict-macos.sh" "$bin" "$fx" "$out/$method" "$scope"
    "$bin" score "$fx" "$out/$method" "$scope" > "$out/$method.csv"
    cmp "$out/$method.csv" "$artifacts/$method.csv"
done
for method in controls neighbors taper era5 joint gauges; do
    scope="$method:USW00004136"
    case "$method" in
        controls) scope=USW00004136;;
        joint) scope=hybrid:USW00004136;;
    esac
    target="$out/spokane-$method"
    "$r/predict-macos.sh" "$bin" "$fx" "$target" "$scope"
    "$bin" score-window "$fx" "$target" "$scope" > "$target.csv"
    cmp "$target.csv" "$artifacts/spokane-$method.csv"
done
echo 'All nine development reports match.'
