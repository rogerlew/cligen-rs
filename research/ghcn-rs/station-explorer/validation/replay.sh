#!/bin/bash
set -euo pipefail
umask 077
src=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$src/../../../.." && pwd)
pk=$root/docs/work-packages
source "$src/../release.sh"
export PATH="$pk/20261226-ghcn/raw/hourly/national/bin:$PATH" LC_ALL=C
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$root/target/ghcn-rs}
mkdir -p "$pkg/raw" "$CARGO_TARGET_DIR"
bin=$(cd "$CARGO_TARGET_DIR" && pwd)/release/station-validation
cargo build --release --locked --manifest-path "$src/Cargo.toml"
work=$(mktemp -d "$pkg/raw/replay.XXXXXXXX")
trap 'rm -rf "$work"' EXIT
cd "$work"
ln -s "$g" g.duckdb
ln -s "$s" s.duckdb
ln -s "$pkg/raw/q0" q0
ln -s "$pkg/raw/q1" q1
ln -s "$pk" receipts
echo "ATTACH 'g.duckdb' AS g (READ_ONLY); ATTACH 's.duckdb' AS s (READ_ONLY);" > attach.sql
cat attach.sql "$pkg/artifacts/preflight.sql" | duckdb -bail -list :memory:
for file in axis.csv boundaries.csv schema.csv;do cmp "$file" "$pkg/artifacts/$file";done
mkdir out
"$bin"
cmp summary.txt "$pkg/artifacts/q2.txt"
if [[ -e "$pkg/raw/q2" ]]; then
    diff -qr out "$pkg/raw/q2"
    echo "Byte-identical replay"
else
    mv out "$pkg/raw/q2"
    echo "Published Q2"
fi
