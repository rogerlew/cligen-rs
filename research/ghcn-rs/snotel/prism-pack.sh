#!/bin/bash
# Run in the acquisition directory. Only discard the checked intermediate responses.
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
export LC_ALL=C
parts=(batch-??.stage/prism/ppt.part)
test "${#parts[@]}" -eq 11
for f in "${parts[@]}";do
 test -s "$f"
 test "$(wc -c < "$f")" -eq "$(jq -er '.result.csvsize' "${f%part}status")"
 head -11 "$f" | jq -Rse --arg file "$f" --arg sha "$(shasum -a256 "$f"|cut -d' ' -f1)" '
 select(contains("Climate variable: ppt") and contains("Spatial resolution: 800m")
 and contains("Period: 1996-01-01 - 2022-01-01") and contains("Dataset: AN91d")
 and contains("ending at 1200 UTC") and contains("Grid Cell Interpolation: Off"))
 | {file:$file,source_sha256:$sha,header:.}'
done > sources.tmp
duckdb -list < "$src/prism-pack.sql"
sha=$(shasum -a256 precip.tmp.parquet|cut -d' ' -f1)
jq -s --arg sha "$sha" '{source:"PRISM Climate Group, Oregon State University, Data Explorer",
 product:"AN91d",resolution_m:800,units:"mm",end_utc:12,stations:508,days:9498,sha256:$sha,batches:.}' sources.tmp >precip.tmp.json
jq -e '.batches | length==11' precip.tmp.json >/dev/null
mv precip.tmp.parquet precip.parquet
mv precip.tmp.json precip.json
unlink sources.tmp
for f in "${parts[@]}";do unlink "$f";done
# The Parquet roster and JSON headers now replace the transport manifests.
for f in batch-??;do
 for name in "$f.stage/prism/"{ppt.submit,ppt.status,sites.txt} "$f.stage/sites.csv" "$f";do
  unlink "$name"
 done
 rmdir "$f.stage/prism" "$f.stage"
done
unlink sites.csv
unlink receive.sh
