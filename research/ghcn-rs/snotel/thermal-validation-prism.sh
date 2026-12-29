#!/bin/bash
# Merge only after verifying the one-day overlap and the physical row order.
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
export LC_ALL=C
for group in station time; do
 cache="extensions/$group"
 if [[ ! -s "$cache/thermal.json" || ! -s "$cache/thermal.parquet" ]];then
   bash "$src/temperature-prism.sh" "$group"
   (cd "$cache"; bash "$src/temperature-pack.sh" "$group")
 fi
 test "$(shasum -a256 "$cache/thermal.parquet" | cut -d' ' -f1)" = "$(jq -er .sha256 "$cache/thermal.json")"
done
mkdir -p prism
bash "$src/temperature-guard.sh" duckdb -list < "$src/thermal-validation-prism.sql"
sha=$(shasum -a256 prism/thermal.tmp.parquet|cut -d' ' -f1)
jq -n --arg sha "$sha" --arg history "$(shasum -a256 history.parquet|cut -d' ' -f1)" \
 --arg station "$(jq -r .sha256 extensions/station/thermal.json)" --arg time "$(jq -r .sha256 extensions/time/thermal.json)" \
 '{source:"PRISM Climate Group, Oregon State University, Data Explorer",product:"AN91d",
 resolution_m:800,units:"degC",end_utc:12,stations:622,days:10958,sha256:$sha,
 history_sha256:$history,station_sha256:$station,time_sha256:$time}' >prism/thermal.tmp.json
mv prism/thermal.tmp.parquet prism/thermal.parquet
mv prism/thermal.tmp.json prism/thermal.json
