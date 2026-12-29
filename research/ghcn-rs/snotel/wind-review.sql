.bail on
-- Post-fit diagnostics only. Maximum wind never enters training or prediction.
SET threads=2;
SET memory_limit='1200MB';
ATTACH 'preflight.duckdb' AS manifest (READ_ONLY);
CREATE TEMP TABLE jobs AS SELECT replace(filename,'.json','.parquet') AS file,parquet_sha256
 FROM manifest.sources JOIN stations ON station=id WHERE kind='paired' AND duration='HOURLY'
 AND filename IS NOT NULL AND contains(request,'WSPDX::1') AND y<=2022;
SELECT if(count(*)=246 AND (SELECT count(*) FROM 'base/sensors.parquet' JOIN stations USING(id)
 WHERE element='WSPDX::1' AND freq='HOURLY' AND units='mph' AND kind='paired')=77,
 'pass',error('maximum wind inputs')) AS inventory FROM jobs;
COPY (SELECT parquet_sha256||'  '||file FROM jobs ORDER BY file) TO 'maxima.sha256' (HEADER false);
SET VARIABLE paths=(SELECT list(file ORDER BY file) FROM jobs);
CREATE TEMP TABLE maxima AS SELECT sid,period-87649 AS t,min(value)*0.44704 AS peak
 FROM read_parquet(getvariable('paths')) JOIN stations ON station=id
 WHERE element='WSPDX::1' AND qc IN ('V','C','E') AND isfinite(value)
 AND period-87649>=s_first AND period-87649<s_stop
 GROUP BY 1,2 HAVING min(value)=max(value) AND min(value) BETWEEN 0 AND 200;
CREATE TEMP TABLE long_zeros AS WITH seq AS (
 SELECT sid,t,t-row_number() OVER(PARTITION BY sid ORDER BY t) AS g FROM samples WHERE speed=0 AND qs>0)
 SELECT sid,t FROM seq QUALIFY count(*) OVER(PARTITION BY sid,g)>=24;
CREATE TABLE wind_review_reasons AS FROM (VALUES (1,'hourly mean at least 30 m/s'),
 (2,'mean exceeds co-stamped WSPDX by more than 5 m/s'),(4,'at least 24 consecutive reported calm hours'))
 r(mask,reason);
CREATE TABLE wind_review AS SELECT sid,t,peak,
 (if(speed>=30,1,0)+if(speed>peak+5,2,0)+if(z.flag,4,0))::TINYINT AS flags
 FROM samples LEFT JOIN maxima USING(sid,t)
 LEFT JOIN (SELECT *,true AS flag FROM long_zeros) z USING(sid,t)
 WHERE speed>=30 OR speed>peak+5 OR z.flag;
CREATE VIEW reviewed_hours AS SELECT h.*,coalesce(w.flags,0) AS review_flags,w.peak AS review_max_ms
 FROM station_hours h LEFT JOIN wind_review w USING(sid,t);
SELECT if(count(*)=count(DISTINCT (sid,t)) AND countif(flags NOT BETWEEN 1 AND 7)=0,
 'pass',error('duplicate or invalid wind warning')) AS warnings FROM wind_review;
COPY (SELECT qs=0 AS estimated,speed>=30 AS high,count(*) AS hours,count(peak) AS with_max,
 countif(speed>peak+5) AS above_max,count(DISTINCT sid) FILTER(speed>peak+5) AS conflict_sites
 FROM samples JOIN stations USING(sid) LEFT JOIN maxima USING(sid,t)
 WHERE kind='paired' AND speed IS NOT NULL GROUP BY ALL ORDER BY 1,2) TO 'reports/comparison.csv' (HEADER);
COPY (SELECT id,qs=0 AS estimated,count(*) AS flagged,countif(review_flags&1>0) AS high,
 countif(review_flags&2>0) AS above_max,countif(review_flags&4>0) AS long_zero,
 round(max(speed),3) AS top_speed FROM reviewed_hours WHERE review_flags<>0 GROUP BY ALL ORDER BY 1,2)
 TO 'reports/warnings.csv' (HEADER);
CHECKPOINT;
