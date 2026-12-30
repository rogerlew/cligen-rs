#!/bin/bash
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
cd "$src/../../.."
export PATH=$PWD/docs/work-packages/20261226-ghcn/raw/hourly/national/bin:$PATH
cd docs/work-packages/20261230-ghcn-rain-combined/raw
old=$src/../rain-grading/controls.sql
{
 sed -n '1,5p' "$old"
 cat <<'SQL'
SELECT IF(count(*)=1496 AND count(DISTINCT station)=1496 AND count(DISTINCT(y,x))=1496
 AND sum(hi-lo)=65568840 AND sum(accepted)=36339874 AND sum(visible)=33774311
 AND sum(h1+h6+h12+h24)=2565562 AND countif(visible+missing+h1+h6+h12+h24<>hi-lo)=0,'ok',error('fixture changed'))
 FROM sites JOIN 'counts.csv' USING(station);
SQL
 sed -n '11,18p;21,25p' "$old"
 cat <<'SQL'
SELECT IF(count(*)=65568840 AND count(observed)=33774311 AND countif(gap<>0 AND observed IS NOT NULL)=0,'ok',error('mask')) FROM reports;
SELECT IF(count(*)=0,'ok',error('donor overlap')) FROM sites JOIN donors USING(station);
COPY (SELECT station,a::BIGINT AS start_hr,vals FROM donors ORDER BY station) TO 'donors.parquet' (FORMAT parquet);
SQL
 sed -n '31,$p' "$old"
 cat <<'SQL'
SELECT IF(count(*)=count(DISTINCT (station,dt)),'ok',error('duplicate daily amount')) FROM daily;
COPY (SELECT station,(dt-first_day)::INTEGER AS day_index,source,tenths FROM daily JOIN sites USING(station)
 ANTI JOIN (SELECT DISTINCT station FROM alignment WHERE pass) USING(station) ORDER BY station,dt)
 TO 'offset-input.parquet' (FORMAT parquet);
COPY (SELECT s.cohort,count(*) AS sites,countif(a.n>0) AS with_qc_daily,countif(a.aligned>0) AS with_alignment,
 sum(coalesce(a.n,0)) AS qc_days,sum(coalesce(a.aligned,0)) AS aligned_days
 FROM sites s LEFT JOIN (SELECT station,count(*) AS n,countif(pass) AS aligned FROM daily LEFT JOIN alignment USING(station,source) GROUP BY station) a USING(station) GROUP BY ALL ORDER BY 1)
 TO '../artifacts/sources.csv' (HEADER);
SQL
} | duckdb -list -bail :memory:
