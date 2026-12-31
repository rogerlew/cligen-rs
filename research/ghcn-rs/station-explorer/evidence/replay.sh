#!/bin/bash
# Run with the Q0 input archives and verified bundle. Publish only after parity.
set -euo pipefail
umask 077
src=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$src/../../../.." && pwd)
pk=$root/docs/work-packages
source "$src/../release.sh"
export PATH="$pk/20261226-ghcn/raw/hourly/national/bin:$PATH" POLARS_MAX_THREADS=1 LC_ALL=C
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$root/target/ghcn-rs}
mkdir -p "$pkg/raw" "$CARGO_TARGET_DIR"
bin=$(cd "$CARGO_TARGET_DIR" && pwd)/release/station-evidence
cargo build --release --locked --manifest-path "$src/Cargo.toml"
work=$(mktemp -d "$pkg/raw/replay.XXXXXXXX")
trap 'rm -rf "$work"' EXIT
cd "$work"
ln -s "$g" g.duckdb
ln -s "$s" s.duckdb
ln -s "$pkg/raw/q0" q0
echo "ATTACH 'g.duckdb' AS g (READ_ONLY); ATTACH 's.duckdb' AS s (READ_ONLY);" > attach.sql
cat attach.sql "$pkg/artifacts/preflight.sql" | duckdb -bail -list :memory:
for f in axis.csv schema.csv boundaries.csv;do cmp "$f" "$pkg/artifacts/$f";done
"$bin" verify
mkdir out
cp "$src/dictionary.json" out/
cat attach.sql "$src/../views.sql" > views.sql
cat views.sql "$src/stage.sql" | duckdb -bail -list :memory:
"$bin"
cat views.sql "$src/assemble.sql" "$src/export.sql" "$src/check.sql" | duckdb -bail -list :memory:
cmp summary.txt "$pkg/artifacts/q1.txt"
"$bin" manifest
dest=$pkg/raw/q1
if [[ -e $dest ]];then
 diff -qr "$dest" out
 echo "Byte-identical replay"
else
 mv out "$dest"
 echo "Published Q1 bundle"
fi
