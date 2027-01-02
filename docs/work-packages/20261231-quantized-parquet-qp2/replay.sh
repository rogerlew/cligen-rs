#!/bin/bash
set -euo pipefail
umask 077
here=$(cd "$(dirname "$0")" && pwd)
pk=$(dirname "$here")
root=$(cd "$pk/../.." && pwd)
db=${DUCKDB:-"$pk/20261226-ghcn/raw/hourly/national/bin/duckdb"}
prior="$pk/20261231-quantized-parquet-qp1"
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-"$root/target/qp2"}
mkdir -p "$here/raw" "$CARGO_TARGET_DIR"
export CARGO_TARGET_DIR=$(cd "$CARGO_TARGET_DIR" && pwd)
work=$(mktemp -d "$here/raw/replay.XXXXXXXX")
echo "Workspace $work"
cd "$root"
if [[ -n "${QP1_LOG:-}" ]]; then
  cp "$QP1_LOG" "$work/qp1.log"
else
  CARGO_TARGET_DIR="$root/target/qp-bench" bash "$prior/replay.sh" > "$work/qp1.log" 2>&1
fi
grep -Fx 'QP1 receipts match' "$work/qp1.log"
rep=$(sed -n 's/^Workspace //p' "$work/qp1.log")
test -d "$rep/confirm/bounded-linear"
ln -s "$rep" "$work/qp1"
mkdir "$work/golden"
cargo test --locked -p cligen-hourly-parquet --no-default-features
QP2_GOLDEN_DIR="$work/golden" cargo test --locked -p cligen-hourly-parquet
cd "$work"
manifest="$here/consumer/Cargo.toml"
cargo run --locked --manifest-path "$manifest" --no-default-features
cargo run --release --locked --manifest-path "$manifest" -- qp1/dev/bounded-linear qp1/confirm/bounded-linear > population.csv
"$db" -init /dev/null -bail -list :memory: < "$here/interop.sql"
node "$here/interop.cjs" > cross.csv
ln -s golden/partial.parquet station.parquet
"$db" -init /dev/null -bail -list :memory: < "$here/examples/hourly.sql"
node "$here/examples/hourly.cjs" > hours.jsonl
jq -es 'map(.local_hour) == [22,23] and all(.[]; .wind_deg == null)' hours.jsonl >/dev/null
for f in population-summary.csv cross.csv; do cmp "$f" "$here/artifacts/$f"; done
echo 'QP2 receipts match'
