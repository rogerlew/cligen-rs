#!/bin/bash
# Build a standalone v2 from the verified SNOTEL archive and the original I7 donors.
set -euo pipefail
umask 077
src=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$src/../../.." && pwd)
root=$(cd "$repo/../.." && pwd)
pk=$root/docs/work-packages
pkg=$pk/20261230-snotel-i7
art=$pkg/artifacts
raw=$pkg/raw
base=$pk/20261230-snotel-climate/raw/snotel-climate.duckdb
i2=$pk/20261229-hourly-peaks-i2/artifacts
donors=${I6_STAGE:-$pk/20261229-hourly-peaks-i6/raw/locked/stage}
donors=$(cd "$donors" && pwd)
export PATH="$pk/20261226-ghcn/raw/hourly/national/bin:$PATH" LC_ALL=C POLARS_MAX_THREADS=1
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$root/target/ghcn-rs}
mkdir -p "$raw" "$CARGO_TARGET_DIR"
CARGO_TARGET_DIR=$(cd "$CARGO_TARGET_DIR" && pwd)
dest=$raw/snotel-climate-i7.duckdb
work=$(mktemp -d "$raw/replay.XXXXXXXX")
trap 'rm -rf "$work"' EXIT
cd "$work"
ln -s "$base" base.duckdb
ln -s "$donors" stage
(cd "$root";shasum -a256 -c "$art/model.sha256")
cmp stage/events.csv "$i2/events.csv"
sed -En 's@  (hourly|reference)/dev/@  \1/@p' "$i2/paired.sha256" > donors.sha256
test "$(wc -l < donors.sha256)" -eq 236
(cd stage;shasum -a256 -c "$work/donors.sha256" >/dev/null)
duckdb -readonly -list base.duckdb < "$src/preflight.sql"
cmp inputs.csv "$art/inputs.csv"
duckdb -list < "$src/support.sql"
cmp support.csv "$art/support.csv"
shasum -a256 -c "$art/axis.sha256"
cargo test --locked --manifest-path "$repo/Cargo.toml" --bin ghcn-snotel-i7
cargo build --release --locked --manifest-path "$repo/Cargo.toml" --bin ghcn-snotel-i7
for mode in parallel serial;do
 mkdir "$mode"
 (cd "$mode"
  ln -s ../stage ../inputs.csv ../hours.parquet .
  if [[ $mode = serial ]];then export RAYON_NUM_THREADS=1;fi
  time "$CARGO_TARGET_DIR/release/ghcn-snotel-i7"
  cmp mask.csv ../selected.csv
  cmp factors.csv "$art/factors.csv"
  cmp months.csv "$art/months.csv")
done
if [[ -e $dest ]];then
 file=$dest
else
 file=candidate.duckdb
 if [[ $(uname -s) = Darwin ]];then cp -c "$base" "$file" || cp "$base" "$file"
 else cp --reflink=auto "$base" "$file";fi
 chmod u+w "$file"
 duckdb -list "$file" < "$src/upgrade.sql"
fi
duckdb -readonly -list "$file" < "$src/check.sql" |tee checks.txt
cmp checks.txt "$art/checks.txt"
cmp states.csv "$art/states.csv"
if [[ $file != "$dest" ]];then
 chmod 400 "$file"
 ln "$file" "$dest"
fi
echo "Verified $dest"
