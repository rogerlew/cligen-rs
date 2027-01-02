#!/bin/bash
# External transport only. The Rust stage handles units and axis alignment.
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
cd "$1"
mkdir -p era
awk '$1 ~ /_HOURLY_1_0_2019_2021$/ {print $2}' queue >era/panel
duckdb -list -bail <<'SQL'
COPY (SELECT id,lat,lon,elevation_m,utc_offset,round((lat+90)*4)::INT AS r,
 round((lon+180)*4)::INT AS c FROM 'roster.parquet' JOIN read_csv('era/panel',header=false,columns={id:'VARCHAR'}) USING(id)
 ORDER BY id) TO 'era/sites' (HEADER false,DELIMITER ' ');
SQL
cd era
awk '{print $6,$7}' sites|LC_ALL=C sort -u >cells
cp "$src/../station-reconstruction/receive.mjs" .
npm install --ignore-scripts --no-audit --no-fund --save-exact @openmeteo/file-reader@0.0.21
for t in year_{2019..2021} chunk_904;do
 for v in temperature_2m dew_point_2m precipitation wind_u_component_10m wind_v_component_10m;do echo "$v $t";done
done | xargs -P 8 -n2 bash -ec '
 for d in 1 5 30;do node receive.mjs "$0" "$1" && exit 0;sleep "$d";done
 exit 1'
