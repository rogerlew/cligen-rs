#!/bin/bash
# Acquire only the missing years of hourly temperature_2m at training cells.
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$src/../../.." && pwd)
packages="$root/docs/work-packages"
raw="$packages/20261229-snotel-temperature/raw"
export PATH="$packages/20261226-ghcn/raw/hourly/national/bin:$PATH"
mkdir -p "$raw/era"
cd "$raw/era"
duckdb -list -readonly "$packages/20261229-snotel-precip/raw/v1/fixture.duckdb" \
 "COPY (SELECT DISTINCT round((lat+90)*4)::INT AS r,round((lon+180)*4)::INT AS c
 FROM stations WHERE NOT reserved_site ORDER BY 1,2) TO 'cells' (HEADER false,DELIMITER ' ')"
test "$(wc -l <cells)" -eq 404
cp "$src/../station-reconstruction/receive.mjs" .
if [[ ! -d node_modules/@openmeteo/file-reader ]]; then
 npm install --ignore-scripts --no-audit --no-fund --save-exact @openmeteo/file-reader@0.0.21
fi
printf 'year_%s\n' {1996..2018} | xargs -n1 -P 4 bash -ec '
 for pause in 1 4 12;do
   node receive.mjs temperature_2m "$0" && exit 0
   sleep "$pause"
 done
 exit 1'

# Use existing 2019–2021 transport responses where available, including
# the first nine local tail hours. Otherwise request only the missing cells.
for part in year_{2019..2021} chunk_904;do
 dir=temperature_2m_$part
 mkdir -p "$dir"
 while read -r row col;do
   file="$dir/${row}_${col}"
   old="$packages/20261229-snotel/raw/era/$file"
   if [[ -s "$old" && ! -s "$file" ]];then cp "$old" "$file";fi
 done <cells
 if [[ $(find "$dir" -type f |wc -l) -lt 404 ]];then node receive.mjs temperature_2m "$part";fi
done
