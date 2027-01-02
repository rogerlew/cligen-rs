#!/bin/bash
set -euo pipefail
export LC_ALL=C
sn=$(cd "$(dirname "$0")/.." && pwd)
pa="$sn/../../../docs/work-packages/20261229-snotel"
mkdir -p era
cp "$sn/../station-reconstruction/receive.mjs" era/
cd era
if [[ ! -d node_modules/@openmeteo/file-reader ]];then
 npm install --ignore-scripts --no-audit --no-fund --save-exact @openmeteo/file-reader@0.0.21
fi
for v in solar wind humidity;do
 ls "$pa-$v-validation/raw/grid"|sed -n 's/_/ /;s/.json$//p'|sort > "$v.used"
 comm -23 ../cells "$v.used" > "$v.cells"
 ls "$pa-$v/raw/grid"|sed -n 's/_/ /;s/.json$//p'|sort > "$v.dev"
 comm -23 "$v.cells" "$v.dev" > "$v.extra"
done
for axis in shortwave_radiation wind_u_component_10m wind_v_component_10m dew_point_2m;do
 case $axis in short*)v=solar;;wind*)v=wind;;dew*)v=humidity;;esac
 for y in {1996..2021};do echo "$axis year_$y $v.extra";done
 for i in {904..974};do echo "$axis chunk_$i $v.cells";done
done | xargs -P 9 -n3 bash -ec '
 for delay in 1 5 12;do
   node --max-old-space-size=180 receive.mjs "$0" "$1" "$2" && exit 0
   sleep "$delay"
 done
 exit 1'
