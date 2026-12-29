#!/bin/bash
# Reproduce the weather screen against the frozen, already acquired SNTL archive.
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$src/../../.." && pwd)
pkg="$root/docs/work-packages/20261229-snotel-screen"
base="${CACHE:-$root/docs/work-packages/20261229-snotel/raw}"
base=$(cd "$base" && pwd)
export PATH="$root/docs/work-packages/20261226-ghcn/raw/hourly/national/bin:$PATH"
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-"$root/target/ghcn-rs"}
export POLARS_MAX_THREADS=1 LC_ALL=C
cargo build --locked --release --manifest-path "$src/Cargo.toml"
bin="$(cd "$CARGO_TARGET_DIR" && pwd)/release/ghcn-snotel"
mkdir -p "$pkg/raw"
stage=$(mktemp -d "$pkg/raw/staging.XXXXXXXX")
trap 'rm -rf "$stage"' EXIT
cd "$stage"
ln -s "$base" base
mkdir reports
for dir in base base/weather; do
 (cd "$dir"; shasum -a256 -c catalog.sha256 > /dev/null)
done
db=screen.duckdb
duckdb -list "$db" <"$src/screen-input.sql"
shasum -a256 -c "$pkg/artifacts/source.sha256"
time "$bin" screen
time duckdb -list "$db" <"$src/screen-db.sql"
time duckdb -list "$db" <"$src/screen-check.sql"
duckdb -list -readonly "$db" <"$src/screen-report.sql"
for expected in "$pkg/artifacts/"*.csv; do
 cmp "$expected" "reports/${expected##*/}"
done
mv "$db" "$pkg/raw/station-screen.duckdb"
echo "$pkg/raw/station-screen.duckdb"
