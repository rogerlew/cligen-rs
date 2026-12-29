#!/bin/bash
# PRISM Data Explorer, daily 800 m precipitation at continental sites.
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$src/../../.." && pwd)
packages="$root/docs/work-packages"
export PATH="$packages/20261226-ghcn/raw/hourly/national/bin:$PATH" LC_ALL=C
cache="$packages/20261229-snotel-prism/raw/prism"
filter="NOT reserved_site" start=19960101 end=20220101 n=508
case "${1:-development}" in
 development) ;;
 time) cache="$packages/20261229-snotel-validation/raw/prism/time"
       start=20220101 end=20251231;;
 station) cache="$packages/20261229-snotel-validation/raw/prism/station"
          filter=reserved_site end=20251231 n=114;;
 *) exit 2;;
esac
mkdir -p "$cache"
cd "$cache"
duckdb -list -readonly "$packages/20261229-snotel-precip/raw/v1/fixture.duckdb" <<SQL
.bail on
COPY (SELECT 'S'||replace(id,':','_') AS Name,lat AS Latitude,lon AS Longitude,id,state
 FROM stations WHERE $filter AND state<>'AK' ORDER BY id)
 TO 'sites.csv' (HEADER);
SELECT if(count(*)=$n AND count(DISTINCT Name)=$n,'pass',error('PRISM roster')) FROM 'sites.csv';
SQL
tail -n +2 sites.csv |split -l 47 - batch-
sed -e "s/19960101/$start/g;s/20251231/$end/g;s/tmin tmax tdmean ppt/ppt/" "$src/../station-reconstruction/prism.sh" >receive.sh
for f in batch-??;do
 dir=$f.stage
 mkdir -p "$dir/prism"
 { head -1 sites.csv;cat "$f"; } > "$dir/sites.csv"
 echo "$f $(date -u +%T)"
 bash receive.sh "$dir/prism"
done
