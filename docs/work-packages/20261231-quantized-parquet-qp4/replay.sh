#!/bin/bash
set -euo pipefail
umask 077
here=$(cd "$(dirname "$0")" && pwd)
pk=$(dirname "$here")
mkdir -p "$here/raw"
work=$(mktemp -d "$here/raw/replay.XXXXXXXX")
echo "Workspace $work"
export DUCKDB=${DUCKDB:-"$pk/20261226-ghcn/raw/hourly/national/bin/duckdb"}
bash "$here/fresh.sh" "$work/clean"
checkout=$work/clean/checkout
tests="$checkout/docs/work-packages/$(basename "$here")"
adapter=$checkout/research/hourly-forcing/Cargo.toml
export CARGO_NET_OFFLINE=true CARGO_TARGET_DIR="$work/clean/target"
export QP4_DELIVERY="$work/clean/delivery"
export QP4_RELEASE_ID=$(jq -er .release_id "$tests/artifacts/delivery.json")
cargo test --release --locked --manifest-path "$adapter" -- --include-ignored
cargo build --release --locked --manifest-path "$adapter"
bash "$tests/extract.sh" "$CARGO_TARGET_DIR/release/hourly-forcing" "$QP4_DELIVERY" "$DUCKDB" "$work/out"
original="$pk/20261231-quantized-parquet-qp3/raw/distribution/releases/$QP4_RELEASE_ID"
node "$tests/delivery.cjs" "$original" "$QP4_DELIVERY" > "$work/out/delivery.json"
bash "$tests/check.sh" "$work/out" "$tests/daily.sql" "$tests/check-days.sql" "$tests/utc.sql" "$tests/check-hours.sql"
for f in alignment.csv closure.csv daily-summary.csv delivery.json hourly-maxima.csv; do
  cmp "$tests/artifacts/$f" "$work/out/$f"
done
test -z "$(git -C "$checkout" status --porcelain)"
echo 'QP4 receipts match'
