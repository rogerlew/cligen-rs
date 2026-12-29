#!/bin/bash
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$src/../../.." && pwd)
packages="$root/docs/work-packages"
export PATH="$packages/20261226-ghcn/raw/hourly/national/bin:$PATH" LC_ALL=C
dir="$packages/20261229-snotel-temperature-validation/raw/era"
mkdir -p "$dir"
cd "$dir"
duckdb -list -readonly "$packages/20261229-snotel-precip/raw/v1/fixture.duckdb" <<'SQL'
.bail on
CREATE TEMP TABLE keys AS SELECT round((lat+90)*4)::INT AS r,round((lon+180)*4)::INT AS c,
 bool_and(reserved_site) AS extra FROM stations GROUP BY 1,2;
COPY (SELECT r,c FROM keys ORDER BY 1,2) TO 'cells' (HEADER false,DELIMITER ' ');
COPY (SELECT r,c FROM keys WHERE extra ORDER BY 1,2) TO 'extra' (HEADER false,DELIMITER ' ');
SELECT if(count(*)=479 AND countif(extra)=75,'pass',error('grid roster')) FROM keys;
SQL
cp "$src/../station-reconstruction/receive.mjs" .
if [[ ! -d node_modules/@openmeteo/file-reader ]];then
 npm install --ignore-scripts --no-audit --no-fund --save-exact @openmeteo/file-reader@0.0.21
fi
{
 printf 'year_%s extra\n' {1996..2021}
 printf 'chunk_%s cells\n' {904..974}
} | xargs -P 4 -n2 bash -ec '
 for pause in 1 5 15;do
   node --max-old-space-size=160 receive.mjs temperature_2m "$0" "$1" && exit 0
   sleep "$pause"
 done
 exit 1'
