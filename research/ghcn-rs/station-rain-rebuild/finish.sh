#!/bin/bash
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
cd "$src/../../.."
export PATH=$PWD/docs/work-packages/20261226-ghcn/raw/hourly/national/bin:$PATH
cd docs/work-packages/20261230-ghcn-rain-rebuild/raw
db=output/build.duckdb
if [[ $(duckdb -readonly -list -noheader -bail "$db" -c "SELECT count(*) FROM information_schema.tables WHERE table_name='monthly'") == 0 ]];then
 {
 cat "$src/stations.sql"
 sed -n '103,190p' "$src/../station-national/publish.sql" |sed -e 's/count(\*)=202 /count(*)=1077 /' -e 's/fullhart_factor/mx30_factor/g' \
 -e 's/avg(month_peak_mm)\*mx30_factor/avg(month_peak_mm) AS mx1_mm_h,avg(month_peak_mm)*mx30_factor/' \
 -e 's/complete_months,mx30_mm_h/complete_months,mx1_mm_h,mx30_mm_h/'
 echo 'COMMIT; CHECKPOINT;'
 }|duckdb -list -bail "$db"
fi
