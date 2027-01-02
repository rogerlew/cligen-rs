.bail on
SET threads=8;
SET memory_limit='7GB';
ATTACH 'preflight.duckdb' AS manifest (READ_ONLY);
CREATE TEMP VIEW stations AS SELECT *,if(s_first IS NULL,'external','paired') kind FROM 'panel.parquet';
CREATE TEMP VIEW samples AS FROM 'wind/filled/*.parquet';
CREATE TEMP TABLE jobs AS SELECT replace(filename,'.json','.parquet') AS file,parquet_sha256
 FROM manifest.sources JOIN stations ON station=id WHERE kind='paired' AND duration='HOURLY'
 AND filename IS NOT NULL AND contains(request,'WSPDX::1');
SELECT if(countif(units IS DISTINCT FROM 'mph')=0 AND count(*)>0,'pass',error('wind unit')) AS units
 FROM 'base/sensors.parquet' JOIN stations USING(id) WHERE element='WSPDX::1' AND freq='HOURLY' AND kind='paired';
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
COPY (FROM wind_review ORDER BY sid,t) TO 'wind-review.parquet';
COPY (SELECT sid,t FROM (SELECT sid,t,t-row_number() OVER(PARTITION BY sid ORDER BY t) AS g
 FROM 'aux/*.parquet' WHERE coalesce(instant,mean_rh)=0)
 QUALIFY count(*) OVER(PARTITION BY sid,g)>=24 ORDER BY sid,t) TO 'rh-zeros.parquet';
