.bail on
SET threads=6;
SET memory_limit='5GB';
CREATE TEMP TABLE stations AS FROM 'sites.csv';
COPY (SELECT change,count(*) AS hours,count(distinct station) AS stations,countif(precipitation>0) AS wet,
 max(precipitation) AS peak_mm FROM 'ingested/*.parquet' GROUP BY 1 ORDER BY 1)
 TO '../artifacts/actions.csv' (HEADER);
CREATE TEMP TABLE changed AS
 SELECT station,date '1980-01-01'+((hr+offset_hours)//24)::int AS dt,
 count(*) n,count(precipitation) accepted,countif(change=1) ending,countif(change in (2,3)) edited,
 countif(change in (4,5,6)) outage,round(sum(precipitation),1) total
 FROM 'ingested/*.parquet' JOIN stations USING(station)
 GROUP BY 1,2 HAVING n=24 AND (ending+edited+outage)>0;
CREATE TEMP TABLE sample AS
 SELECT c.*,tenths/10. AS daily,abs(total-tenths/10.) AS err
 FROM changed c JOIN 'daily.parquet' USING(station,dt)
 JOIN (FROM 'baseline/alignment.parquet' WHERE pass) USING(station,source)
 ANTI JOIN (SELECT station,local_date dt FROM '../../20261230-ghcn-climate/artifacts/estimated-extremes.csv') USING(station,dt);
COPY (SELECT CASE WHEN edited>0 THEN 'validator' ELSE 'end_stamp' END AS class,
 CASE WHEN daily=0 THEN 'dry' WHEN daily>=25 THEN 'storm' ELSE 'wet' END AS regime,
 count(*) AS dates,count(distinct station) AS stations,countif(err<=greatest(1,daily*.1)) AS agreement,
 countif(total>0) AS rain_count,round(avg(err),3) AS mae,round(max(err),2) AS worst_mm
 FROM sample WHERE accepted=24 GROUP BY ALL ORDER BY 1,2) TO '../artifacts/check-days.csv' (HEADER);
COPY (SELECT station,dt,daily,total,err,ending,edited FROM sample WHERE accepted=24 AND err>10
 ORDER BY err DESC,station,dt LIMIT 30) TO '../artifacts/disagreement.csv' (HEADER);
