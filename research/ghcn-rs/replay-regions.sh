#!/bin/sh
# Run from the repository root against a staged development fixture on macOS.
set -eu
test "$#" -eq 1 || { echo 'usage: research/ghcn-rs/replay-regions.sh NEW_RUN_NAME' >&2; exit 2; }
case "$1" in ''|*[!A-Za-z0-9_-]*|era) exit 2;; esac
case "$PWD" in *"'"*) echo "SQL paths require a checkout without apostrophes" >&2; exit 2;; esac
r="$PWD/research/ghcn-rs"
p="$PWD/docs/work-packages/20261228-ghcnh-imputation"
raw="$PWD/docs/work-packages/20261226-ghcn/raw"
h="$raw/hourly"
n="$h/national"
fx="$p/raw/final"
a="$p/artifacts"
cache="$p/raw/regions"
trial="$cache/$1"
duck="$n/bin/duckdb"
export CARGO_TARGET_DIR="$PWD/target/ghcn-rs" POLARS_MAX_THREADS=1
reg="$CARGO_TARGET_DIR/release/ghcn-regions"
mkdir -p "$cache"
mkdir "$trial"
cargo build --release --locked --manifest-path "$r/Cargo.toml" --bin ghcn-hourly --bin ghcn-regions

query() {
    printf "SET VARIABLE roster='%s'; SET VARIABLE edges='%s'; SET VARIABLE sites='%s'; SET VARIABLE scores='%s';\n" \
        "$fx/inputs/roster.csv" "$fx/inputs/graph.csv" "$a/regional-sites.csv" "$trial/scores.csv" |
        cat - "$r/sql/regional-$1.sql" | "$duck" -no-agent -batch -bail "$2" :memory:
}
(cd "$n" && query preflight -list) > "$trial/preflight.txt"
cmp "$trial/preflight.txt" "$a/regional-preflight.txt"
(cd "$n" && query network -csv) > "$trial/network.csv"
"$r/region-terrain.sh" "$trial/network.csv" "$raw/ned1/2024/ned1-2024.vrt" "$trial/dem"
cmp "$trial/dem/edges.csv" "$a/regional-edges.csv"
"$r/fetch-region.sh"
(cd "$cache/era" && query era -csv) > "$trial/era.csv"
"$CARGO_TARGET_DIR/release/ghcn-hourly" "$h" "$trial/observations.bin" --regional-gauges
"$reg" pack "$fx/inputs" "$trial"
"$r/predict-macos.sh" "$reg" "$fx" "$trial/pred" regions
test "$(shasum -a 256 "$trial/pred/frozen.csv" | cut -d' ' -f1)" = 5253a415bef58dccccffa7e962ad86dccafbf6c69f5bf07f17d6a9a29671c808
"$reg" score "$fx/private" "$trial/pred" > "$trial/scores.csv"
cmp "$trial/scores.csv" "$a/regional-scores.csv"
"$reg" events "$fx/private" "$trial/pred" > "$trial/events.csv"
cmp "$trial/events.csv" "$a/regional-events.csv"
"$reg" thresholds "$fx/private" "$trial/pred" > "$trial/thresholds.csv"
cmp "$trial/thresholds.csv" "$a/regional-thresholds.csv"
for part in summary pairs; do
    query "$part" -csv > "$trial/$part.csv"
    cmp "$trial/$part.csv" "$a/regional-$part.csv"
done
echo "Verified regional development replay in $trial"
