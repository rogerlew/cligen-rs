#!/bin/bash
# Run from the PRISM transport directory with DuckDB on PATH.
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
export LC_ALL=C
case "${1:-development}" in
 development) n=508 days=9498 batches=22 start=1996-01-01 end=2022-01-01 leaps=7;;
 time) n=508 days=1461 batches=22 start=2022-01-01 end=2025-12-31 leaps=1;;
 station) n=114 days=10958 batches=6 start=1996-01-01 end=2025-12-31 leaps=8;;
 *) exit 2;;
esac
parts=(batch-??.stage/prism/tm??.part)
test "${#parts[@]}" -eq "$batches"
for f in "${parts[@]}";do
 stat=$(basename "$f" .part)
 test "$(wc -c < "$f")" -eq "$(jq -er '.result.csvsize' "${f%part}status")"
 head -11 "$f" | jq -Rse --arg period "Period: $start - $end" --arg variable "$stat" --arg file "$f" --arg sha "$(shasum -a256 "$f"|cut -d' ' -f1)" '
 select(contains("Climate variable: "+$variable) and contains("Spatial resolution: 800m")
 and contains($period) and contains("Dataset: AN91d")
 and contains("ending at 1200 UTC") and contains("Grid Cell Interpolation: Off"))
 | {file:$file,source_sha256:$sha,header:.}'
done > sources.tmp
# Read paired lines in lockstep. Check every key before concatenation.
for f in batch-??;do
 dir="$f.stage/prism"
 paste -d, <(tail -n +12 "$dir/tmin.part" | tr -d '\r') <(tail -n +12 "$dir/tmax.part" | tr -d '\r') | grep -v "^,$" > "$dir/pairs.tmp"
 bash "$src/temperature-guard.sh" duckdb -list -cmd "SET VARIABLE dir='$dir';" < "$src/temperature-batch.sql"
 unlink "$dir/pairs.tmp"
done
bash "$src/temperature-guard.sh" duckdb -list -cmd "SET VARIABLE sites=$n; SET VARIABLE days=$days; SET VARIABLE leaps=$leaps;
 SET VARIABLE start_date=DATE '$start'; SET VARIABLE end_date=DATE '$end';" < "$src/temperature-pack.sql"
sha=$(shasum -a256 thermal.tmp.parquet|cut -d' ' -f1)
jq -s --argjson n "$n" --argjson days "$days" --arg sha "$sha" '{source:"PRISM Climate Group, Oregon State University, Data Explorer",
 product:"AN91d",resolution_m:800,units:"degC",end_utc:12,stations:$n,days:$days,sha256:$sha,batches:.}' sources.tmp >thermal.tmp.json
jq -e --argjson batches "$batches" '.batches | length==$batches' thermal.tmp.json >/dev/null
mv thermal.tmp.parquet thermal.parquet
mv thermal.tmp.json thermal.json
unlink sources.tmp
for f in "${parts[@]}";do unlink "$f";unlink "${f%part}status";unlink "${f%part}submit";done
for f in batch-??;do
 rm "$f.stage/prism/data.parquet" "$f.stage/prism/sites.txt" "$f.stage/sites.csv" "$f"
 rmdir "$f.stage/prism" "$f.stage"
done
rm sites.csv receive.sh
