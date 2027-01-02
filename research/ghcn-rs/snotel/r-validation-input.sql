.bail on
SET threads=2;
SET memory_limit='1450MB';
ATTACH 'dev.duckdb' AS dev (READ_ONLY);
CREATE TEMP TABLE panel AS SELECT s.*,s.lo AS first_t,s.stop AS stop_t,
 coalesce(NOT d.sensorless,false) AS donor FROM 'stations.parquet' s LEFT JOIN dev.stations d USING(id);
ATTACH 'screening.duckdb' AS audit (READ_ONLY);
CREATE TEMP TABLE jobs AS SELECT replace(filename,'.json','.parquet') AS file,parquet_sha256
 FROM sources JOIN panel ON station=id WHERE duration='HOURLY' AND filename IS NOT NULL
 AND regexp_matches(request,'RHUMV?::1|DPTP::1');
SELECT if(count(*)=311,'pass',error('S8 moisture sources')) AS checked FROM jobs;
COPY (SELECT parquet_sha256||'  '||file FROM jobs ORDER BY file) TO 'moisture.sha256' (HEADER false);
SET VARIABLE paths=(SELECT list(file ORDER BY file) FROM jobs);
-- Collapse agreeing duplicates at each native timestamp before preferring RHUM over RHUMV.
CREATE TEMP TABLE obs AS WITH records AS (
 SELECT station AS id,period-87648-if(element='RHUMV::1',1,0) AS t,element,value,
 CASE qc WHEN 'V' THEN 3 WHEN 'C' THEN 2 WHEN 'E' THEN 1 END AS grade
 FROM read_parquet(getvariable('paths')) WHERE element IN ('RHUM::1','RHUMV::1','DPTP::1')
 AND isfinite(value) AND qc IN ('V','C','E')),
 accepted AS (SELECT sid,t,element,min(value) AS v,max(grade) AS q FROM records JOIN panel USING(id)
 WHERE t>=first_t AND t<stop_t GROUP BY sid,t,element HAVING min(value)=max(value)
 AND if(element='DPTP::1',v BETWEEN -120 AND 110,v BETWEEN 0 AND 100))
SELECT sid,t,max(v) FILTER(element='RHUM::1') AS instant,max(v) FILTER(element='RHUMV::1') AS mean_rh,
 max(q) FILTER(element='RHUM::1') AS qi,max(q) FILTER(element='RHUMV::1') AS qm,
 (max(v) FILTER(element='DPTP::1')-32)*5/9 AS dew,max(q) FILTER(element='DPTP::1') AS qd
 FROM accepted GROUP BY sid,t;
WITH span AS (SELECT id,sid,field,greatest(first_h,first_t) AS a,least(end_h,stop_t) AS b
 FROM panel JOIN audit.quality USING(id) WHERE field IN ('humidity','dewpoint') AND valid>0),
 loss AS (SELECT sid,field,sum(least(start_h+hours,b)-greatest(start_h,a)) AS n
 FROM span JOIN audit.gaps USING(id,field) WHERE start_h<b AND start_h+hours>a GROUP BY 1,2),
 expected AS (SELECT sid,field,greatest(b-a,0)-coalesce(n,0) AS k FROM span LEFT JOIN loss USING(sid,field)),
 counts AS (SELECT sid,'humidity' AS field,count(coalesce(instant,mean_rh)) AS k FROM obs GROUP BY 1
 UNION ALL SELECT sid,'dewpoint',count(dew) FROM obs GROUP BY 1)
 SELECT if(countif(coalesce(e.k,0)<>coalesce(c.k,0))=0,'pass',error('humidity screen mismatch')) AS preserved
 FROM expected e FULL JOIN counts c USING(sid,field);
CREATE TEMP TABLE active AS SELECT *,row_number() OVER(ORDER BY sid)-1 AS idx FROM panel
 WHERE sid IN (SELECT sid FROM obs WHERE instant IS NOT NULL OR mean_rh IS NOT NULL);
SELECT donor,reserved_site,state='AK' AS ak,count(*),count(DISTINCT cell) FROM active GROUP BY ALL;
COPY (SELECT DISTINCT replace(cell,'_',' ') AS point FROM active ORDER BY 1) TO 'dew-cells' (HEADER false);
COPY (SELECT DISTINCT replace(cell,'_',' ') AS point FROM active WHERE cell NOT IN
 (SELECT cell FROM dev.stations) ORDER BY 1) TO 'dew-extra' (HEADER false);
COPY (SELECT 'S'||replace(id,':','_') AS Name,lat AS Latitude,lon AS Longitude,id,state
 FROM active WHERE state<>'AK' ORDER BY sid) TO 'dew-sites.csv' (HEADER);
COPY (FROM active ORDER BY sid) TO 'active.parquet';
SET threads=1;
COPY (SELECT sid,t,coalesce(instant,mean_rh) AS rh,dew,coalesce(qi,qm,0) AS qr,coalesce(qd,0) AS qd,
 if(instant IS NOT NULL,1,if(mean_rh IS NOT NULL,2,0)) AS source FROM obs ORDER BY sid,t)
 TO 'source' (FORMAT parquet,PARTITION_BY(sid));
