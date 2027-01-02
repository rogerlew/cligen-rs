#!/bin/bash
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
cd "$src/../../../docs/work-packages/20261230-ghcn-multivariate/raw/era"
cp new-targets cells
cp new-neighbors donors
cat cells donors >thermal
{
for t in year_{1996..2021} chunk_{904..974};do
 if [[ -s thermal ]];then
 for var in temperature_2m dew_point_2m;do echo "$var $t thermal";done
 fi
 if [[ -s cells ]];then
 for var in precipitation wind_u_component_10m wind_v_component_10m shortwave_radiation;do echo "$var $t cells";done
 fi
done
} | xargs -n3 -P "${JOBS:-20}" bash -ec 'for delay in 1 5 15;do node receive.mjs "$0" "$1" "$2" && exit 0;sleep "$delay";done;exit 1'
