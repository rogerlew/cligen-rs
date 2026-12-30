#!/bin/bash
set -euo pipefail
umask 077
src=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$src/../../../.." && pwd)
pk=$root/docs/work-packages
pkg=$pk/20261230-station-explorer-q2
prior=$pk/20261230-station-explorer-q0
export PATH="$pk/20261226-ghcn/raw/hourly/national/bin:$PATH" LC_ALL=C
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$root/target/ghcn-rs}
mkdir -p "$pkg/raw" "$CARGO_TARGET_DIR"
bin=$(cd "$CARGO_TARGET_DIR" && pwd)/release/station-validation
cargo build --release --locked --manifest-path "$src/Cargo.toml"
work=$(mktemp -d "$pkg/raw/replay.XXXXXXXX")
trap 'rm -rf "$work"' EXIT
cd "$work"
ln -s "$pk/20261229-station-national/raw/database/climate.duckdb" g.duckdb
ln -s "$pk/20261230-snotel-porter/raw/snotel-climate-v3.duckdb" s.duckdb
ln -s "$prior/raw/bundle" q0
ln -s "$pk/20261230-station-explorer-q1/raw/bundle" q1
ln -s "$pk" receipts
echo "ATTACH 'g.duckdb' AS g (READ_ONLY); ATTACH 's.duckdb' AS s (READ_ONLY);" > attach.sql
cat attach.sql "$prior/artifacts/preflight.sql" | duckdb -bail -list :memory:
for file in axis.csv boundaries.csv schema.csv;do cmp "$file" "$prior/artifacts/$file";done
mkdir out
"$bin"
cmp summary.txt "$pkg/artifacts/summary.txt"
if [[ -e "$pkg/raw/bundle" ]]; then
    diff -qr out "$pkg/raw/bundle"
    echo "Byte-identical replay"
else
    mv out "$pkg/raw/bundle"
    echo "Published Q2"
fi
