#!/bin/bash
set -euo pipefail
pkg=$PWD/docs/work-packages/20261230-station-alpha-a1
i2=$PWD/docs/work-packages/20261229-hourly-peaks-i2
out=$pkg/raw
mkdir -p "$out" "$pkg/artifacts"
awk -F, 'NR==FNR {if($2=="by_year" && $9+0>0) dev[$1]=1;next} ($1 in dev){print $1,$6}' "$i2/artifacts/events.csv" "$i2/artifacts/us.csv" > "$out/sites"
test "$(wc -l < "$out/sites")" -eq 118
awk 'NR==FNR {a["us/"$1".parquet"]=1;next} ($2 in a)' "$out/sites" "$i2/artifacts/native.sha256" > "$out/native.sha256"
test "$(wc -l < "$out/native.sha256")" -eq 118
(cd "$i2/raw/preflight" && shasum -a256 --quiet -c "$out/native.sha256")
