#!/bin/bash
set -euo pipefail
cd "$1"
awk -F, 'NR>1&&$7!="precipitation" {print int(($4+90)*4+0.5),int(($5+180)*4+0.5)}' ../edges.csv | LC_ALL=C sort -u | grep -vxFf cells > donors
{
 for t in year_{1996..2021} chunk_{904..974};do
  for var in temperature_2m dew_point_2m;do
   echo "$var $t donors"
  done
 done
} | xargs -n3 -P "${JOBS:-12}" node receive.mjs
