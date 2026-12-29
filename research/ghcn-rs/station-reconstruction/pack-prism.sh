#!/bin/bash
set -euo pipefail
cd "$1"
for field in tmin tmax tdmean ppt;do
 if [[ ! -e $field.parquet ]];then
  duckdb -list -bail -c "COPY (SELECT Name AS station,Date::DATE AS d,Longitude,Latitude,columns('^$field.*')::DOUBLE AS x FROM read_csv('$field.part',header=true,skip=10) ORDER BY station,d) TO '$field.parquet' (FORMAT parquet,compression zstd)"
  head -11 "$field.part"|jq -Rs --arg source "$(shasum -a256 "$field.part"|cut -d' ' -f1)" --arg sha "$(shasum -a256 "$field.parquet"|cut -d' ' -f1)" '{source:"PRISM Climate Group, Oregon State University",header:.,source_sha256:$source,sha256:$sha}' > "$field.json"
 fi
 echo "$(jq -er .sha256 "$field.json")  $field.parquet" |shasum -a256 -c -
done
duckdb -list -bail <<'SQL'
SET threads=1;
CREATE TEMP TABLE met AS SELECT station,d,a.x AS lo,b.x AS hi,c.x AS dew,e.x AS ppt
 FROM 'tmin.parquet' a JOIN 'tmax.parquet' b USING(station,d,Longitude,Latitude)
 JOIN 'tdmean.parquet' c USING(station,d,Longitude,Latitude)
 JOIN 'ppt.parquet' e USING(station,d,Longitude,Latitude)
 JOIN '../sites.csv' USING(station,Longitude,Latitude);
SELECT if(count(*)=493110 AND count(DISTINCT(station,d))=493110 AND count(DISTINCT station)=45
 AND min(d)='1996-01-01' AND max(d)='2025-12-31' AND countif(month(d)=2 AND day(d)=29)=360
 AND countif(lo IS NULL OR hi IS NULL OR dew IS NULL OR ppt IS NULL OR lo>hi OR lo< -100 OR hi>70 OR dew< -110 OR ppt<0)=0,
 'pass',error('PRISM support')) AS prism FROM met;
COPY (SELECT station,list(lo ORDER BY d) AS lo,list(hi ORDER BY d) AS hi,
 list(dew ORDER BY d) AS dew,list(ppt ORDER BY d) AS ppt FROM met GROUP BY station ORDER BY station)
 TO 'grid.parquet' (FORMAT parquet,compression zstd);
SQL
for field in tmin tmax tdmean ppt;do
 if [[ -e $field.part ]];then unlink "$field.part";fi
done
