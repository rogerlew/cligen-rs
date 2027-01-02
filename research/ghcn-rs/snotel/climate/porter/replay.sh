#!/bin/bash
# Build v3 beside v2. An existing v3 is verified against a fresh reconstruction.
set -euo pipefail
umask 077
src=$(cd "$(dirname "$0")" && pwd)
sn=$(cd "$src/../.." && pwd)
root=$(cd "$sn/../../.." && pwd)
pk=$root/docs/work-packages
pkg=$pk/20261230-snotel-porter
art=$pkg/artifacts
raw=$pkg/raw
base=$pk/20261230-snotel-i7/raw/snotel-climate-i7.duckdb
export PATH="$pk/20261226-ghcn/raw/hourly/national/bin:$PATH" LC_ALL=C
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$root/target/ghcn-rs}
mkdir -p "$raw"
dest=$raw/snotel-climate-v3.duckdb
work=$(mktemp -d "$raw/replay.XXXXXXXX")
trap 'rm -rf "$work"' EXIT
cd "$work"
ln -s "$base" v2.duckdb
ln -s "$pk/20261229-snotel/raw" base
ln -s "$pk/20261229-snotel-validation/raw/grid/518_250.parquet" era.parquet
ln -s "$pk/20261229-snotel-prism/raw/prism/precip.parquet" history.parquet
ln -s "$pk/20261229-snotel-validation/raw/prism/time/precip.parquet" recent.parquet
shasum -a256 -c "$art/awdb.sha256"
shasum -a256 -c "$art/grids.sha256"
duckdb -readonly -list v2.duckdb < "$src/pre.sql"
cmp "$art/awdb.sha256" awdb.sha256
cmp "$art/clock.csv" clock.csv
cargo test --locked --manifest-path "$sn/Cargo.toml" --example porter
cargo run --release --locked --manifest-path "$sn/Cargo.toml" --example porter
if [[ -e $dest ]];then
 file=$dest
else
 file=candidate.duckdb
 if [[ $(uname -s) = Darwin ]];then cp -c "$base" "$file" || cp "$base" "$file"
 else cp --reflink=auto "$base" "$file";fi
 chmod u+w "$file"
 bash "$src/aggregates.sh" > aggregates.sql
 duckdb -list "$file" < "$src/upgrade.sql"
fi
duckdb -readonly -list "$file" < "$src/check.sql" | tee checks.txt
for receipt in actions.csv years.csv checks.txt; do cmp "$receipt" "$art/$receipt"; done
duckdb -readonly -list "$file" < "$src/scope.sql" | tee scope.txt
cmp scope.txt "$art/scope.txt"
if [[ $file != "$dest" ]];then
 chmod 400 "$file"
 ln "$file" "$dest"
fi
echo "Verified $dest"
