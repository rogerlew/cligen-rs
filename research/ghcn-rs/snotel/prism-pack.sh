#!/bin/bash
# Run in the acquisition directory. Only discard the checked intermediate responses.
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
export LC_ALL=C
case "${1:-development}" in
 development) n=508 days=9498 batches=11 start=1996-01-01 end=2022-01-01 leaps=7;;
 time) n=508 days=1461 batches=11 start=2022-01-01 end=2025-12-31 leaps=1;;
 station) n=114 days=10958 batches=3 start=1996-01-01 end=2025-12-31 leaps=8;;
 *) exit 2;;
esac
parts=(batch-??.stage/prism/ppt.part)
test "${#parts[@]}" -eq "$batches"
for f in "${parts[@]}";do
 test -s "$f"
 test "$(wc -c < "$f")" -eq "$(jq -er '.result.csvsize' "${f%part}status")"
 head -11 "$f" | jq -Rse --arg period "Period: $start - $end" --arg file "$f" --arg sha "$(shasum -a256 "$f"|cut -d' ' -f1)" '
 select(contains("Climate variable: ppt") and contains("Spatial resolution: 800m")
 and contains($period) and contains("Dataset: AN91d")
 and contains("ending at 1200 UTC") and contains("Grid Cell Interpolation: Off"))
 | {file:$file,source_sha256:$sha,header:.}'
done > sources.tmp
duckdb -list -cmd "SET VARIABLE sites=$n; SET VARIABLE days=$days; SET VARIABLE leaps=$leaps;
 SET VARIABLE start_date=DATE '$start'; SET VARIABLE end_date=DATE '$end';" < "$src/prism-pack.sql"
sha=$(shasum -a256 precip.tmp.parquet|cut -d' ' -f1)
jq -s --argjson n "$n" --argjson days "$days" --arg sha "$sha" '{source:"PRISM Climate Group, Oregon State University, Data Explorer",
 product:"AN91d",resolution_m:800,units:"mm",end_utc:12,stations:$n,days:$days,sha256:$sha,batches:.}' sources.tmp >precip.tmp.json
jq -e --argjson batches "$batches" '.batches | length==$batches' precip.tmp.json >/dev/null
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
