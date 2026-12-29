#!/bin/bash
# ERA5 downwelling shortwave flux. One additional interval end at 09 UTC.
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
packages="$src/../../../docs/work-packages"
cd "$packages/20261229-snotel-solar/raw"
mkdir -p era
duckdb -readonly -list air.duckdb "COPY (SELECT DISTINCT replace(cell,'_',' ') AS point FROM stations ORDER BY point) TO 'era/cells' (HEADER false)"
cd era
test "$(wc -l < cells)" -eq 404
cp "$src/../station-reconstruction/receive.mjs" .
if [[ ! -d node_modules/@openmeteo/file-reader ]];then
 npm install --ignore-scripts --no-audit --no-fund --save-exact @openmeteo/file-reader@0.0.21
fi
for part in year_{1996..2021} chunk_904;do
 dir=shortwave_radiation_$part
 mkdir -p "$dir"
 while read -r row col;do
  f="$dir/${row}_$col"
  old="$packages/20261229-station-national/raw/era/$f"
  if [[ -s "$old" && ! -s "$f" ]]; then cp "$old" "$f";fi
 done < cells
 echo "$part"
done | xargs -n1 -P 6 bash -ec '
 for delay in 1 5 15;do
   node --max-old-space-size=160 receive.mjs shortwave_radiation "$0" && exit 0
   sleep "$delay"
 done
 exit 1'
