#!/bin/bash
# Deliberately separate from prediction. Verify all blind receipts first.
set -euo pipefail
[[ $# == 4 ]] || exit 2
tool=$1
fx=$2
out=$3
dest=$4
a=$PWD/docs/work-packages/20261228-temperature-validation/artifacts
r=$PWD/research/ghcn-rs/validation
testdir=$PWD/docs/work-packages/20261226-ghcn/raw/hourly/national/mask-1397b0e217b4e086/test
shasum -a 256 -c "$a/implementation.sha256" >/dev/null
(cd "$out/10-1"; shasum -a 256 -c "$a/forecasts.sha256" >/dev/null)
mkdir "$dest"
"$tool" audit-validation "$fx" "$out/10-1" > "$dest/audit.csv"
cmp "$dest/audit.csv" "$a/audit.csv"
# Restrict file access to selected test sites and filter by field and UTC.
files=$(awk -F, -v dir="$testdir" 'NR>1 { printf "%s%c%s/%s/answers.parquet%c",(NR>2?",":""),39,dir,$1,39 }' "$a/sites.csv")
(
cd "$fx/private"
duckdb -no-agent -batch -bail :memory: <<SQL
COPY (SELECT string_split(filename,'/')[-2] AS station,(t-368216)::INTEGER AS idx,actual
FROM read_parquet([$files],filename=true)
WHERE element='temperature' AND t>=368216 AND t<394520
ORDER BY station,idx) TO 'pending.parquet' (format parquet,compression zstd);
SQL
mv pending.parquet answers.parquet
shasum -a 256 answers.parquet > "$dest/answers.sha256"
)
"$tool" validate "$fx" "$out/10-1" > "$dest/scores.csv"
(cd "$dest"; duckdb -no-agent -batch -bail :memory: < "$r/paired.sql")
