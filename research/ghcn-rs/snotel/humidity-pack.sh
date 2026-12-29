#!/bin/bash
# Run from the PRISM tdmean transport directory.
set -euo pipefail
export LC_ALL=C
src=$(cd "$(dirname "$0")" && pwd)
parts=(batch-??.stage/prism/tdmean.part)
test "${#parts[@]}" -eq 11
for f in "${parts[@]}";do
 test "$(wc -c < "$f")" -eq "$(jq -er '.result.csvsize' "${f%part}status")"
 head -11 "$f" | jq -Rse --arg file "$f" --arg sha "$(shasum -a256 "$f"|cut -d' ' -f1)" '
 select(contains("Climate variable: tdmean") and contains("Spatial resolution: 800m")
 and contains("Period: 1996-01-01 - 2022-01-01") and contains("Dataset: AN91d")
 and contains("ending at 1200 UTC") and contains("Grid Cell Interpolation: Off"))
 | {file:$file,source_sha256:$sha,header:.}'
done > sources.tmp
bash "$src/temperature-guard.sh" duckdb -list <<'SQL'
.bail on
SET threads=2;
SET memory_limit='1450MB';
CREATE TEMP TABLE linked AS SELECT s.id,s.Latitude AS lat,s.Longitude AS lon,o.d,o.td
 FROM read_csv('batch-??.stage/prism/tdmean.part',header=false,skip=11,auto_detect=false,
 delim=',',columns={'name':'VARCHAR','lon':'DOUBLE','lat':'DOUBLE','z':'INTEGER','d':'DATE','td':'DOUBLE'}) o
 JOIN 'sites.csv' s USING(Name)
 WHERE abs(o.lat-s.Latitude)<=0.000051 AND abs(o.lon-s.Longitude)<=0.000051;
WITH checks AS (SELECT id,count(*) AS n,count(DISTINCT d) AS dates,min(d) AS a,max(d) AS b,
 countif(td IS NULL OR NOT (td BETWEEN -120 AND 65)) AS bad FROM linked GROUP BY id)
SELECT if(count(*)=508 AND countif(n<>9498 OR dates<>9498 OR a<>DATE '1996-01-01'
 OR b<>DATE '2022-01-01' OR bad<>0)=0,'pass',error('site, calendar, values or coordinates')) AS calendar FROM checks;
SET threads=1;
COPY (FROM linked ORDER BY id,d) TO 'dew.tmp.parquet' (FORMAT parquet,compression zstd);
SELECT if(count(*)=0,'pass',error('Parquet mismatch')) AS packed FROM (FROM linked EXCEPT ALL FROM 'dew.tmp.parquet');
SQL
sha=$(shasum -a256 dew.tmp.parquet|cut -d' ' -f1)
jq -s --arg sha "$sha" '{source:"PRISM Climate Group, Oregon State University, Data Explorer",
 product:"AN91d",variable:"tdmean",resolution_m:800,units:"degC",end_utc:12,stations:508,days:9498,sha256:$sha,batches:.}' sources.tmp >dew.tmp.json
mv dew.tmp.parquet dew.parquet
mv dew.tmp.json dew.json
rm sources.tmp sites.csv receive.sh
for f in batch-??;do rm -r "$f.stage";rm "$f";done
