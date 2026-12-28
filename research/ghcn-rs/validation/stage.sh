#!/bin/bash
# Run from the repository root on macOS after publication of the national masks.
set -euo pipefail
r=$PWD/research/ghcn-rs/validation
n=$PWD/docs/work-packages/20261226-ghcn/raw/hourly/national
a=$PWD/docs/work-packages/20261228-temperature-validation/artifacts
out=$1
mkdir -p "$out/inputs"
"$r/select.sh" "$out"
(cd "$out"; sed "s|@MASK@|$n/mask-1397b0e217b4e086|g" "$r/preflight.sql" |duckdb -no-agent -batch -bail :memory:
sed "s|@NATIONAL@|$n|g" "$r/keys.sql" |duckdb -no-agent -batch -bail :memory:
shasum -a 256 -c "$a/keys.sha256")
for x in sites edges preflight membership;do cmp "$out/$x.csv" "$a/$x.csv"; done
"$r/geo.sh" "$out"
for x in offsets terrain;do cmp "$out/$x.csv" "$a/$x.csv"; done
"$r/cache.sh" "$out"
cmp "$out/cache.sha256" "$a/cache.sha256"
mkdir -p "$out/private"
echo probe > "$out/private/manifest.csv"
