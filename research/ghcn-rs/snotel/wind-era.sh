#!/bin/bash
# Reuse pilot ERA5 responses for the overlapping station cells.
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
packages="$src/../../../docs/work-packages"
cache="$packages/20261229-snotel-wind/raw/era"
mkdir -p "$cache"
cd "$cache"
export PATH="$packages/20261226-ghcn/raw/hourly/national/bin:$PATH"
duckdb -list -readonly "$packages/20261229-snotel-s8/raw/temperature.duckdb" \
 "COPY (SELECT DISTINCT replace(cell,'_',' ') AS point FROM stations ORDER BY point) TO 'cells' (HEADER false)"
test "$(wc -l <cells)" -eq 404
cp "$src/../station-reconstruction/receive.mjs" .
if [[ ! -d node_modules/@openmeteo/file-reader ]];then
 npm install --ignore-scripts --no-audit --no-fund --save-exact @openmeteo/file-reader@0.0.21
fi
for axis in wind_{u,v}_component_10m;do
 for part in year_{2019..2021} chunk_904;do
   dir="${axis}_$part"
   mkdir -p "$dir"
   while read -r row col;do
     file="$dir/${row}_$col"
     old="$packages/20261229-snotel/raw/era/$file"
     if [[ -s "$old" && ! -s "$file" ]];then cp "$old" "$file";fi
   done <cells
 done
done
for part in year_{1996..2021} chunk_904;do
 for axis in wind_{u,v}_component_10m;do echo "$axis $part";done
done | xargs -n2 -P 5 bash -ec '
 for pause in 1 5 12;do
   node --max-old-space-size=160 receive.mjs "$0" "$1" && exit 0
   sleep "$pause"
 done
 exit 1'
