#!/bin/bash
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
cd "$src/../../.."
export PATH=$PWD/docs/work-packages/20261226-ghcn/raw/hourly/national/bin:$PATH
exe=$PWD/target/ghcn-rs/release/archive-cache
cd docs/work-packages/20261230-ghcn-climate/raw
while read -r id;do
 for ext in parquet json;do
  p=../../20261230-ghcn-rain-o7/raw/national/cache/$id.$ext
  if [[ -s $p ]];then ln -sfn "$PWD/$p" cache/;fi
 done
done < ids
sed -n '/^xargs /,$p' "$src/../rain-obstime/fetch.sh"|bash -eu -o pipefail
"$exe"
sed -n '/^# Remove/,$p' "$src/../rain-obstime/cache.sh"|bash -eu -o pipefail
duckdb -list -bail <<'SQL'
CREATE TEMP TABLE reports AS SELECT *,strptime(ymd::VARCHAR,'%Y%m%d')::DATE AS dt FROM 'cache/*.parquet';
CREATE TEMP TABLE matched AS SELECT d.*,s.first_day,r.hhmm,
 CASE WHEN r.station IS NULL THEN 'missing' WHEN r.qflag<>'' OR r.mflag<>d.mflag OR r.source<>d.source OR r.tenths<>d.tenths THEN 'changed'
 WHEN r.hhmm='' THEN 'blank' WHEN r.hhmm IN ('0000','2400') THEN 'midnight'
 WHEN regexp_full_match(r.hhmm,'(0[1-9]|1[0-9]|2[0-3])00') THEN 'whole' ELSE 'other' END AS status
 FROM 'unaligned.parquet' d JOIN 'sites.csv' s USING(station) LEFT JOIN reports r USING(station,dt);
SELECT IF(count(*)=count(DISTINCT(station,dt)) AND count(distinct station)=42,'ok',error('clock coverage')) FROM matched;
COPY (SELECT station,source,(dt-first_day)::INT AS day_index,tenths,hhmm[:2]::INT AS cutoff FROM matched
 WHERE status='whole' ORDER BY station,dt) TO 'reported.parquet' (FORMAT parquet);
COPY (SELECT status,count(*) n,count(distinct station) stations FROM matched GROUP BY status ORDER BY 1)
 TO '../artifacts/clocks.csv' (HEADER);
SQL
