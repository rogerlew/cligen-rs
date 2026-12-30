#!/bin/bash
# Run with the Q0 input archives and verified bundle. Publish only after parity.
set -euo pipefail
umask 077
src=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$src/../../../.." && pwd)
pk=$root/docs/work-packages
prior=$pk/20261230-station-explorer-q0
pkg=$pk/20261230-station-explorer-q1
export PATH="$pk/20261226-ghcn/raw/hourly/national/bin:$PATH" POLARS_MAX_THREADS=1 LC_ALL=C
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$root/target/ghcn-rs}
mkdir -p "$pkg/raw" "$CARGO_TARGET_DIR"
bin=$(cd "$CARGO_TARGET_DIR" && pwd)/release/station-evidence
cargo build --release --locked --manifest-path "$src/Cargo.toml"
work=$(mktemp -d "$pkg/raw/replay.XXXXXXXX")
trap 'rm -rf "$work"' EXIT
cd "$work"
ln -s "$pk/20261229-station-national/raw/database/climate.duckdb" g.duckdb
ln -s "$pk/20261230-snotel-porter/raw/snotel-climate-v3.duckdb" s.duckdb
ln -s "$prior/raw/bundle" q0
echo "ATTACH 'g.duckdb' AS g (READ_ONLY); ATTACH 's.duckdb' AS s (READ_ONLY);" > attach.sql
cat attach.sql "$prior/artifacts/preflight.sql" | duckdb -bail -list :memory:
for f in axis.csv schema.csv boundaries.csv;do cmp "$f" "$prior/artifacts/$f";done
"$bin" verify
mkdir out
cp "$src/dictionary.json" out/
cat attach.sql "$src/../views.sql" > views.sql
cat views.sql "$src/stage.sql" | duckdb -bail -list :memory:
"$bin"
cat views.sql "$src/assemble.sql" "$src/export.sql" "$src/check.sql" | duckdb -bail -list :memory:
cmp summary.txt "$pkg/artifacts/summary.txt"
"$bin" manifest
dest=$pkg/raw/bundle
if [[ -e $dest ]];then
 diff -qr "$dest" out
 echo "Byte-identical replay"
else
 mv out "$dest"
 echo "Published Q1 bundle"
fi
