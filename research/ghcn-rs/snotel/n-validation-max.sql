.bail on
-- Separate projection only for the post-forecast diagnostic.
SET threads=2;
SET memory_limit='1250MB';
CREATE TEMP TABLE panel AS FROM 'panel.parquet' WHERE s_first IS NOT NULL;
CREATE TEMP TABLE jobs AS SELECT replace(filename,'.json','.parquet') AS file,parquet_sha256
 FROM sources JOIN panel ON station=id WHERE duration='HOURLY' AND filename IS NOT NULL AND contains(request,'WSPDX::1');
SELECT if(count(*)=570 AND (SELECT count(*) FROM 'base/sensors.parquet' JOIN panel USING(id)
 WHERE element='WSPDX::1' AND freq='HOURLY' AND units='mph')=117,
 'pass',error('maximum wind metadata')) AS inventory FROM jobs;
COPY (SELECT parquet_sha256||'  '||file FROM jobs ORDER BY file) TO 'maxima.sha256' (HEADER false);
SET VARIABLE paths=(SELECT list(file ORDER BY file) FROM jobs);
SET threads=1;
COPY (WITH targets AS (SELECT sid,unnest(range(a,b))::INT AS t FROM 'blocks/*.parquet'),
 max_wind AS (SELECT sid,period-87649 AS t,min(value)*0.44704 AS peak
 FROM read_parquet(getvariable('paths')) JOIN panel ON station=id
 WHERE element='WSPDX::1' AND qc IN ('V','C','E') AND isfinite(value)
 AND period-87649>=s_first AND period-87649<s_stop
 GROUP BY 1,2 HAVING min(value)=max(value) AND min(value) BETWEEN 0 AND 200)
 SELECT * FROM targets JOIN max_wind USING(sid,t) ORDER BY sid,t) TO 'peaks.parquet' (FORMAT parquet);
