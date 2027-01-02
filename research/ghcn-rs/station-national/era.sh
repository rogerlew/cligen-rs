#!/bin/bash
set -euo pipefail
export LC_ALL=C
src=$(cd "$(dirname "$0")" && pwd)
cd "$1/era"
pilot=$2/grid
sed 's/i+=10/i+=16/;s/i+10/i+16/' "$src/../station-reconstruction/receive.mjs" >receive.mjs
npm install --ignore-scripts --no-audit --no-fund --save-exact @openmeteo/file-reader@0.0.21
awk -F, 'NR>1{print int(($2+90)*4+0.5),int(($3+180)*4+0.5)}' ../sites.csv |sort -u >targets
awk -F, 'NR>1&&$7!="precipitation"{print int(($4+90)*4+0.5),int(($5+180)*4+0.5)}' ../edges.csv |sort -u|grep -vxFf targets >neighbors
: >cells
: >donors
for group in targets neighbors;do
 while read -r lat lon;do
 key=${lat}_$lon
 if [[ -s $pilot/$key.parquet ]] && { [[ $group == neighbors ]] || grep -q '"accumulation_shift":1' "$pilot/$key.json" && [[ $group == neighbors || $(duckdb -list -noheader -c "SELECT count(*) FROM parquet_schema('$pilot/$key.parquet') WHERE name='precipitation'") == 1 ]]; };then
   for ext in parquet json;do [[ -s ../grid/$key.$ext ]] || ln -s "$pilot/$key.$ext" ../grid/;done
 elif [[ $group == targets ]];then echo "$lat $lon" >>cells
 else echo "$lat $lon" >>donors
 fi
 done <"$group"
done
wc -l targets neighbors cells donors
{
for t in year_{1996..2021} chunk_{904..974};do
 for var in temperature_2m dew_point_2m precipitation wind_u_component_10m wind_v_component_10m shortwave_radiation;do echo "$var $t cells";done
done
for t in year_{1996..2021} chunk_{904..974};do
 for var in temperature_2m dew_point_2m;do echo "$var $t donors";done
done
} | xargs -n3 -P "${JOBS:-16}" bash -ec 'for delay in 1 5 15;do node receive.mjs "$0" "$1" "$2" && exit 0;sleep "$delay";done;exit 1'
