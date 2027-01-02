#!/bin/bash
# Data transport only. Project released quarter-degree ERA5 hourly cells.
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
cd "$1"
cp "$src/receive.mjs" .
npm install --ignore-scripts --no-audit --no-fund --save-exact @openmeteo/file-reader@0.0.21
awk -F, 'NR>1{print int(($2+90)*4+0.5),int(($3+180)*4+0.5)}' ../sites.csv |LC_ALL=C sort -u >cells
{
 for t in year_{1996..2021} chunk_{904..974}; do
  for var in temperature_2m dew_point_2m precipitation wind_u_component_10m wind_v_component_10m shortwave_radiation;do
   echo "$var $t cells"
  done
 done
} | xargs -n3 -P "${JOBS:-10}" node receive.mjs
