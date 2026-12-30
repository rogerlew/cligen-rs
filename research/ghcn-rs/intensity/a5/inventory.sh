#!/bin/bash
set -euo pipefail
i2=$PWD/docs/work-packages/20261229-hourly-peaks-i2
raw=$PWD/docs/work-packages/20261230-station-alpha-a5/raw
awk -F, '$2=="USCRN"{print $1,$6,$4,$5}' "$i2/artifacts/us.csv" > "$raw/sites"
test "$(wc -l < "$raw/sites")" -eq 143
awk 'NR==FNR{used["us/"$1".parquet"]=1;next} ($2 in used)' "$raw/sites" "$i2/artifacts/native.sha256" > "$raw/native.sha256"
test "$(wc -l < "$raw/native.sha256")" -eq 143
(cd "$i2/raw/preflight" && shasum -a256 --quiet -c "$raw/native.sha256")
