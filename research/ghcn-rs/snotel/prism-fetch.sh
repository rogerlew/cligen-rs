#!/bin/bash
# PRISM Data Explorer, daily 800 m precipitation at development sites.
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$src/../../.." && pwd)
packages="$root/docs/work-packages"
export PATH="$packages/20261226-ghcn/raw/hourly/national/bin:$PATH" LC_ALL=C
cache="$packages/20261229-snotel-prism/raw/prism"
mkdir -p "$cache"
cd "$cache"
duckdb -list -readonly "$packages/20261229-snotel-precip/raw/v1/fixture.duckdb" <<'SQL'
.bail on
COPY (SELECT 'S'||replace(id,':','_') AS Name,lat AS Latitude,lon AS Longitude,id,state
 FROM stations WHERE NOT reserved_site AND state<>'AK' ORDER BY id)
 TO 'sites.csv' (HEADER);
SELECT if(count(*)=508 AND count(DISTINCT Name)=508,'pass',error('PRISM roster')) FROM 'sites.csv';
SQL
tail -n +2 sites.csv |split -l 47 - batch-
sed -e 's/20251231/20220101/g;s/tmin tmax tdmean ppt/ppt/' "$src/../station-reconstruction/prism.sh" >receive.sh
for f in batch-??;do
 dir=$f.stage
 mkdir -p "$dir/prism"
 { head -1 sites.csv;cat "$f"; } > "$dir/sites.csv"
 echo "$f $(date -u +%T)"
 bash receive.sh "$dir/prism"
done
