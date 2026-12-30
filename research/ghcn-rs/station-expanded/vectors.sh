#!/bin/bash
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
cd "$src/../../.."
export PATH=$PWD/docs/work-packages/20261226-ghcn/raw/hourly/national/bin:$PATH
cd docs/work-packages/20261230-ghcn-multivariate/raw
old=$src/../station-national
{ sed -e '/^CREATE TEMP TABLE axis/,$d' -e 's/count(\*)=1212/count(*)=6462/' "$old/preflight.sql"
cat <<'SQL'
SELECT if(count(*)=1077 AND sum(n)=213529709 AND bool_and(n=span_hours AND a=stations.lo AND z=stations.hi),'pass',error('axis'))
FROM (SELECT station,count(*) n,min(hr) a,max(hr)+1 z FROM 'obs/*.parquet' GROUP BY station) t JOIN inventory.stations USING(station);
SELECT if(sum(measured) FILTER(element='temperature')=211743741 AND sum(measured) FILTER(element='relative_humidity')=204050562
 AND sum(measured) FILTER(element='dew_point_temperature')=186993634 AND sum(measured) FILTER(element='wind_speed')=201114774
 AND sum(measured) FILTER(element='wind_direction')=148480074,'pass',error('mask')) FROM 'spans.parquet';
SQL
} |duckdb -bail -list :memory:
cp inventory.csv ../artifacts/inventory.csv
mkdir -p audit vectors
tail -n +2 sites.csv|cut -d, -f1|split -l 42 - audit/list-
for list in audit/list-??;do
 [[ -s $list.ok ]] && continue
 {
 echo "SET memory_limit='4GB'; SET threads=8;"
 echo "SET VARIABLE ids=(SELECT list(column0) FROM read_csv('$list',header=false));"
 echo "CREATE TEMP VIEW pairs AS FROM read_parquet(list_transform(getvariable('ids'), lambda x: 'pairs/'||x||'.parquet'));"
 echo "SET VARIABLE reports=(SELECT list(path ORDER BY station,year) FROM 'reports.csv' WHERE station IN getvariable('ids'));"
 sed -n '/^CREATE TEMP TABLE matched/,/^ QUALIFY/p' "$old/wind.sql"
 echo "COPY (SELECT DISTINCT station,src,alias FROM matched ORDER BY ALL) TO '$list.alias' (HEADER);"
 echo "COPY (SELECT station,hr::INT AS hr,speed,bearing,src,report FROM matched ORDER BY station,hr) TO 'vectors' (FORMAT parquet,COMPRESSION zstd,PARTITION_BY(station),OVERWRITE_OR_IGNORE);"
 }|duckdb -list -bail :memory:
 touch "$list.ok"
done
duckdb -list -bail :memory: <<'SQL'
SELECT if(count(*)=0,'ok',error('shared source station')) FROM
 (SELECT src,alias FROM read_csv('audit/*.alias',header=true,all_varchar=true) GROUP BY ALL HAVING count(distinct station)>1);
SELECT count(*),count(DISTINCT station),countif(speed=0) FROM 'vectors/*/*.parquet';
SQL
