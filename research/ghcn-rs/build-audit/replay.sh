#!/bin/bash
# Run from the checkout root. This never replaces the frozen evidence.
set -euo pipefail
export LC_ALL=C
rs=research/ghcn-rs
src=$rs/build-audit
pk=docs/work-packages
b0=$pk/20261230-cligen-build-b0
gh=$PWD/$pk/20261230-ghcn-rain-rebuild/raw/output/climate.duckdb
sn=$PWD/$pk/20261230-snotel-porter/raw/snotel-climate-v3.duckdb
export PATH="$PWD/$pk/20261226-ghcn/raw/hourly/national/bin:$PATH"
export CARGO_TARGET_DIR=$PWD/target/ghcn-rs
mkdir -p "$b0/raw"
raw=$(mktemp -d "$b0/raw/audit.XXXXXXXX")
out=$raw/check
mkdir "$out"
echo "Audit directory $raw"
test "$(duckdb -no-agent -version | awk '{print $1,$NF}')" = 'v2.0.1 8d78114e90'
cargo build --offline --locked --release --manifest-path "$rs/Cargo.toml" --example build_inventory
bash "$src/inputs.sh" | RAYON_NUM_THREADS=8 "$CARGO_TARGET_DIR/release/examples/build_inventory" > "$raw/index.tsv"
node "$src/manifest.mjs" "$raw" "$out"
bash "$src/awdb.sh" "$raw/awdb" > "$out/awdb.txt"
sed "s|@files@|$raw/index.tsv|g" "$src/source.sql" | duckdb -list :memory: > "$out/source.txt"
for network in ghcn snotel;do
 db=$gh
 if [[ $network == snotel ]];then db=$sn;fi
 node "$src/hourly.mjs" "$db" "$raw/$network.csv" &
 worker=$!
 node "$src/tables.mjs" "$db" "$raw/$network.json" || { wait "$worker"; exit 1; }
 wait "$worker"
done
bash "$src/calendar.sh" "$raw" "$gh" "$sn" > "$out/calendar.txt"
node "$src/baseline.mjs" "$raw" "$out"
for f in dependencies.json baseline.json ghcn.csv snotel.csv i7.csv calendar.txt awdb.txt source.txt;do
 cmp "$out/$f" "$b0/artifacts/$f"
done
bash "$src/sample.sh" "$raw/probe" "$gh" "$sn" > "$out/probe.txt"
node "$src/budget.mjs" "$out" "$(df -k . | awk 'END{print $4}')"
bash "$src/regression.sh" "$raw/regression" "$raw/probe" "$out"
echo "Reference inventory matches. New sizing evidence is in $out/budget.json"
