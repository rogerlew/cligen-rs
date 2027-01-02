#!/bin/bash
# Start with tracked files only. Never copy a QP3 payload into the build.
set -euo pipefail
umask 077
here=$(cd "$(dirname "$0")" && pwd)
pk=$(dirname "$here")
root=$(cd "$pk/../.." && pwd)
work=$1
rev=${2:-HEAD}
mkdir "$work"
work=$(cd "$work" && pwd)
checkout=$work/checkout
git clone -q --local --no-checkout "$root" "$checkout"
git -C "$checkout" checkout -q --detach "$(git -C "$root" rev-parse "$rev")"
cd "$checkout"
git rev-parse HEAD > "$work/revision.txt"
test -z "$(git status --porcelain)"
export CARGO_NET_OFFLINE=true CARGO_TARGET_DIR="$work/target"
export DUCKDB=${DUCKDB:-"$pk/20261226-ghcn/raw/hourly/national/bin/duckdb"}
rustc -V | grep -Fx 'rustc 1.95.0 (59807616e 2026-04-14)'
b5=20261230-cligen-build-b5/raw/build
e2=20261231-station-explorer-e2/raw/records
hp=research/cligen-build/hourly
mkdir -p "docs/work-packages/$(dirname "$b5")"
ln -s "$pk/$b5" "docs/work-packages/$b5"
bash "$hp/preflight.sh" "$work/intake"
echo 'Preflight passed'
cargo build --offline --locked --release --manifest-path "$hp/Cargo.toml"
"$work/target/release/cligen-hourly-build" build --b5 "$pk/$b5" --records "$pk/$e2" \
  --catalog "$work/intake/catalog.json" --store "$work/store" > "$work/result.json"
expected=docs/work-packages/20261231-quantized-parquet-qp3/artifacts/release.json
id=$(jq -er .release_id "$expected")
jq -e --arg id "$id" '.release_id==$id and .missing==1729 and .reused==0' "$work/result.json"
test -z "$(git status --porcelain)"
# Deliver the folder alone, outside the input and publication trees.
mv "$work/store/releases/$id" "$work/delivery"
echo "$id  $work/delivery/catalog.json" | shasum -a 256 -c -
echo 'Fresh release ready'
