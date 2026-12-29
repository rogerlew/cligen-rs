#!/bin/bash
# Controls on development only. Start from a verified I4 output directory.
set -euo pipefail
bin=$1
stage=$2
cd "$3"
for variant in no_local no_pressure flat;do
  mkdir "$variant"
  ln -s ../neighbors.parquet "$variant/neighbors.parquet"
done
duckdb -bail -csv -c "
SET threads=1;
COPY (SELECT * REPLACE (NULL::DOUBLE AS t,NULL::DOUBLE AS td,NULL::DOUBLE AS vpd,
  NULL::DOUBLE AS dt1,NULL::DOUBLE AS dtd1,NULL::DOUBLE AS dvpd1,
  NULL::DOUBLE AS dt3,NULL::DOUBLE AS dtd3,NULL::DOUBLE AS dvpd3)
  FROM 'weather.parquet' ORDER BY key) TO 'no_local/weather.parquet' (FORMAT parquet);
COPY (SELECT * REPLACE (NULL::DOUBLE AS dp1,NULL::DOUBLE AS dp3)
  FROM 'weather.parquet' ORDER BY key) TO 'no_pressure/weather.parquet' (FORMAT parquet);
COPY (SELECT * REPLACE (dp1*0 AS dp1,dp3*0 AS dp3)
  FROM 'weather.parquet' ORDER BY key) TO 'flat/weather.parquet' (FORMAT parquet);"
for variant in no_local no_pressure flat;do
  "$bin" condition "$stage" "$variant"
done
# Test every draw summary and both first trajectories.
duckdb -bail -csv -c "
SET threads=4;
CREATE MACRO arm(x,i) AS list_select(x,list_filter(range(1,2049),lambda j: ((j-1)//4)%2=i));
CREATE MACRO trace(x,i) AS list_slice(x,1+i*len(x)//2,(i+1)*len(x)//2);
SELECT IF(count(*)=31818 AND countif(a.level=0
  AND arm(a.summaries,0)=arm(r.summaries,1) AND arm(a.summaries,1)=arm(r.summaries,1)
  AND trace(a.first,0)=trace(r.first,1) AND trace(a.first,1)=trace(r.first,1))=31818,
  'pass',error('local withdrawal')) AS no_local
FROM 'no_local/draws.parquet' a JOIN 'rain.parquet' r USING(key);
SELECT IF(count(*)=31818 AND countif(a.level<2
  AND arm(a.summaries,0)=arm(r.summaries,0) AND arm(a.summaries,1)=arm(r.summaries,0)
  AND trace(a.first,0)=trace(r.first,0) AND trace(a.first,1)=trace(r.first,0))=31818,
  'pass',error('pressure withdrawal')) AS no_pressure
FROM 'no_pressure/draws.parquet' a JOIN 'draws.parquet' r USING(key);"
# Use the same donor mask with pressure changes set to zero as the control.
# The scorer takes the second forecast in rain.parquet as the control.
mkdir matched
ln -s ../neighbors.parquet matched/
ln -s ../draws.parquet matched/
ln -s ../flat/draws.parquet matched/rain.parquet
"$bin" compare "$stage" matched
awk -F, 'NR==1 || ($3=="pressure" && $4=="rain")' matched/bootstrap.csv |
  sed 's/,rain,/,same_donors_flat_pressure,/' >matched.csv
duckdb -bail -csv -c "
SET threads=1;
COPY (WITH by_site AS (
  SELECT station,avg(crps) FILTER(model='pressure') AS actual,
    avg(crps) FILTER(model='rain') AS flat
  FROM 'matched/scores.parquet' GROUP BY station
)
SELECT count(*) AS sites,round(avg(actual),8) AS pressure_crps,round(avg(flat),8) AS flat_crps,
  round(100*(1-avg(actual)/avg(flat)),6) AS gain_pct FROM by_site)
TO 'contrast.csv' (HEADER);"
