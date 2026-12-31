#!/bin/bash
# Keep all generated weather private. Print the workspace for safe inspection.
set -euo pipefail
umask 077
export LC_ALL=C
here=$(cd "$(dirname "$0")" && pwd)
prior=$here/../20261231-quantized-parquet
pk=$(dirname "$here")
root=$(cd "$pk/../.." && pwd)
src=$root/research/quantized-parquet
x=$root/research/ghcn-rs/station-explorer
source "$x/release.sh"
records=$pk/20261231-station-explorer-e2/raw/records
db=${DUCKDB:-"$pk/20261226-ghcn/raw/hourly/national/bin/duckdb"}
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-"$root/target/qp-bench"}
mkdir -p "$CARGO_TARGET_DIR" "$here/raw"
bin=$(cd "$CARGO_TARGET_DIR" && pwd)/release/qp-bench
(cd "$here" && shasum -a 256 -c artifacts/protocol.sha256)
work=$(mktemp -d "$here/raw/replay.XXXXXXXX")
echo "Workspace $work"
cd "$work"
ln -s "$g" g.duckdb
ln -s "$s" s.duckdb
for pair in GHCN SNOTEL; do
  if [[ "$pair" = GHCN ]]; then file=g.duckdb; else file=s.duckdb; fi
  sum=$(jq -er --arg net "$pair" '.sources[] | select(.network==$net) | .file_sha256' "$pkg/artifacts/q0.json")
  echo "$sum  $file" | shasum -a 256 -c -
done
echo "ATTACH 'g.duckdb' AS g (READ_ONLY); ATTACH 's.duckdb' AS s (READ_ONLY);" > attach.sql
cat attach.sql "$pkg/artifacts/preflight.sql" "$x/views.sql" "$prior/preflight.sql" |
  "$db" -init /dev/null -bail -list :memory:
for f in axis.csv boundaries.csv schema.csv; do cmp "$f" "$pkg/artifacts/$f"; done
# Readers may display the minimum bearing as -0.0 or 0.0. Compare typed values.
ln -s "$prior/artifacts/counts.csv" pinned.csv
"$db" -init /dev/null -list -bail :memory: <<'SQL'
SELECT if(count(*)=0,'pass',error('native observations')) AS observations FROM (
  (FROM 'counts.csv' EXCEPT ALL FROM 'pinned.csv') UNION ALL
  (FROM 'pinned.csv' EXCEPT ALL FROM 'counts.csv'));
SQL
node "$here/fixtures/generate.cjs" | cmp - "$here/fixtures/golden.json"
cargo test --locked --release --manifest-path "$src/Cargo.toml"
cargo build --locked --release --manifest-path "$src/Cargo.toml"
ln -s "$records/catalog.json" catalog.json
ln -s "$prior/artifacts/sizes.csv" prior_sizes.csv
"$bin" "$records" "$pkg/raw/q0/catalog.json" dev qp1-dev
"$db" -init /dev/null -bail -list :memory: < "$here/select.sql"
shasum -a 256 -c "$here/artifacts/selection.sha256"
"$bin" "$records" "$pkg/raw/q0/catalog.json" confirm "qp1-confirm-$(cat choice.txt)"
"$db" -init /dev/null -bail -list :memory: < "$here/score.sql"
cat attach.sql "$here/interop.sql" | "$db" -init /dev/null -bail -list :memory:
node "$here/interop.cjs" > interop.csv
for f in comparison costs invariants errors interop; do
    cmp "$f.csv" "$here/artifacts/$f.csv"
done
echo "QP1 receipts match"
