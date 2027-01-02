#!/bin/bash
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
cd "$src/../../.."
export PATH=$PWD/docs/work-packages/20261226-ghcn/raw/hourly/national/bin:$PATH
cd docs/work-packages/20261230-ghcn-rain-obstime/raw
mkdir -p era
ln -sfn ../prior/era/node_modules era/node_modules
cp prior/era/receive.mjs era/
duckdb -list -bail :memory: < "$src/panel.sql"
sed "s/sites.csv/panel.csv/;s|era/request|era/panel-request|" "$src/../rain-grading/plan.sql" | duckdb -bail -list :memory:
cd era
awk '{print $2,$3 > ("panel-"$1)}' panel-request
for var in temperature_2m dew_point_2m wind_u_component_10m wind_v_component_10m shortwave_radiation;do
 cut -d' ' -f1 panel-request|sort -u|awk -v v="$var" '{print v,$1}'
done | xargs -n2 -P12 bash -ec 'for i in 1 2 3; do node receive.mjs "$0" "$1" "panel-$1" && exit 0; sleep 2;done;exit 1'
