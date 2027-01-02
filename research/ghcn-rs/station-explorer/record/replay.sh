#!/bin/bash
# Stage the pinned pair, retaining the installed build until all checks pass.
set -euo pipefail
umask 077
src=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$src/../../../.." && pwd)
pk=$root/docs/work-packages
source "$src/../release.sh"
e2=$pk/20261231-station-explorer-e2
export PATH="$pk/20261226-ghcn/raw/hourly/national/bin:$PATH" LC_ALL=C
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$root/target/ghcn-rs}
export POLARS_MAX_THREADS=2 RAYON_NUM_THREADS=${RAYON_NUM_THREADS:-9}
mkdir -p "$e2/raw" "$CARGO_TARGET_DIR"
bin=$(cd "$CARGO_TARGET_DIR" && pwd)/release/station-records
cargo build --release --locked --manifest-path "$src/Cargo.toml"
work=$(mktemp -d "$e2/raw/build.XXXXXXXX")
trap 'rm -rf "$work"' EXIT
cd "$work"
ln -s "$pkg/raw/q0" q0
cmp q0/manifest.json "$pkg/artifacts/q0.json"
# Reject changes to either source before writing any partitions.
for pair in GHCN SNOTEL; do
    if [[ "$pair" == GHCN ]]; then source_file=$g; else source_file=$s; fi
    digest=$(jq -er --arg n "$pair" '.sources[] | select(.network==$n) | .file_sha256' q0/manifest.json)
    echo "$digest  $source_file" | shasum -a 256 -c -
done
ln -s "$g" g.duckdb
ln -s "$s" s.duckdb
echo "ATTACH 'g.duckdb' AS g (READ_ONLY); ATTACH 's.duckdb' AS s (READ_ONLY);" > attach.sql
cat attach.sql "$src/../views.sql" "$src/stage.sql" | duckdb -bail -list :memory:
"$bin"
duckdb -bail -list :memory: < "$src/check.sql"
cmp coverage.csv "$e2/artifacts/coverage.csv"
echo "$(cat "$e2/artifacts/catalog.sha256")  out/catalog.json" | shasum -a 256 -c -
if [[ -d "$e2/raw/records" ]]; then
    diff -qr out "$e2/raw/records"
    echo "Byte-identical replay"
else
    mv out "$e2/raw/records"
fi
