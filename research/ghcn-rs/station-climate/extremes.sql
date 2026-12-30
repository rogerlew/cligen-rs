SET threads=4;
SET memory_limit='5GB';
CREATE TEMP TABLE ex AS SELECT station,hr,mm,date '1980-01-01'+((hr+offset_hours)//24)::INT dt,
 'weather/grid/'||y||'_'||x||'.parquet' AS file FROM 'extreme.parquet' JOIN 'sites.csv' USING(station);
SET VARIABLE files=(SELECT list(DISTINCT file) FROM ex);
CREATE TEMP TABLE grid AS SELECT station,ex.hr,min(mm) mm,max(g.precipitation) AS era_peak,round(sum(g.precipitation),5) AS era_sum
 FROM ex JOIN read_parquet(getvariable('files'),filename=true) g ON ex.file=g.filename AND g.hr BETWEEN ex.hr-6 AND ex.hr+6
 GROUP BY 1,2;
CREATE TEMP TABLE nearby AS SELECT e.station,hr,count(v) n,max(v) highest FROM
 (SELECT station,hr,donor FROM ex JOIN 'edges.csv' USING(station)) e
 JOIN (SELECT station AS donor,start_hr+generate_subscripts(vals,1)-1 h,unnest(vals) v FROM 'donors.parquet') p
 ON p.donor=e.donor AND h BETWEEN hr-3 AND hr+3 GROUP BY 1,2;
COPY (SELECT station,hr,dt,ex.mm,era_peak,era_sum,n,highest,max(tenths)/10. daily_max
 FROM ex JOIN grid USING(station,hr) LEFT JOIN nearby USING(station,hr)
 LEFT JOIN (SELECT station AS id,dt AS day_key,tenths FROM 'daily.parquet') d ON station=id AND day_key BETWEEN dt-1 AND dt+1
 GROUP BY ALL ORDER BY 1,2) TO 'spike.csv' (HEADER);
