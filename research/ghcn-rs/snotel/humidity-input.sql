.bail on
SET threads=2;
SET memory_limit='1450MB';
ATTACH 'air.duckdb' AS air (READ_ONLY);
ATTACH 'screen.duckdb' AS audit (READ_ONLY);
CREATE TEMP TABLE jobs AS SELECT replace(filename,'.json','.parquet') AS file,parquet_sha256
 FROM sources JOIN air.stations ON station=id WHERE duration='HOURLY' AND filename IS NOT NULL
 AND regexp_matches(request,'RHUMV?::1|DPTP::1') AND y<=2022;
SELECT if(count(*)=256,'pass',error('S8 moisture sources')) AS checked FROM jobs;
COPY (SELECT parquet_sha256||'  '||file FROM jobs ORDER BY file) TO 'moisture.sha256' (HEADER false);
SET VARIABLE paths=(SELECT list(file ORDER BY file) FROM jobs);
-- Collapse agreeing duplicates at each native timestamp before preferring RHUM over RHUMV.
CREATE TEMP TABLE obs AS WITH records AS (
 SELECT station AS id,period-87648-if(element='RHUMV::1',1,0) AS t,element,value,
 CASE qc WHEN 'V' THEN 3 WHEN 'C' THEN 2 WHEN 'E' THEN 1 END AS grade
 FROM read_parquet(getvariable('paths')) WHERE element IN ('RHUM::1','RHUMV::1','DPTP::1')
 AND isfinite(value) AND qc IN ('V','C','E')),
 accepted AS (SELECT sid,t,element,min(value) AS v,max(grade) AS q FROM records JOIN air.stations USING(id)
 WHERE t>=first_t AND t<stop_t GROUP BY sid,t,element HAVING min(value)=max(value)
 AND if(element='DPTP::1',v BETWEEN -120 AND 110,v BETWEEN 0 AND 100))
SELECT sid,t,max(v) FILTER(element='RHUM::1') AS instant,max(v) FILTER(element='RHUMV::1') AS mean_rh,
 max(q) FILTER(element='RHUM::1') AS qi,max(q) FILTER(element='RHUMV::1') AS qm,
 (max(v) FILTER(element='DPTP::1')-32)*5/9 AS dew,max(q) FILTER(element='DPTP::1') AS qd
 FROM accepted GROUP BY sid,t;
WITH span AS (SELECT id,sid,field,greatest(first_h,first_t) AS a,least(end_h,stop_t) AS b
 FROM air.stations JOIN audit.quality USING(id) WHERE field IN ('humidity','dewpoint') AND valid>0),
 loss AS (SELECT sid,field,sum(least(start_h+hours,b)-greatest(start_h,a)) AS n
 FROM span JOIN audit.gaps USING(id,field) WHERE start_h<b AND start_h+hours>a GROUP BY 1,2),
 expected AS (SELECT sid,field,greatest(b-a,0)-coalesce(n,0) AS k FROM span LEFT JOIN loss USING(sid,field)),
 counts AS (SELECT sid,'humidity' AS field,count(coalesce(instant,mean_rh)) AS k FROM obs GROUP BY 1
 UNION ALL SELECT sid,'dewpoint',count(dew) FROM obs GROUP BY 1)
 SELECT if(countif(coalesce(e.k,0)<>coalesce(c.k,0))=0,'pass',error('humidity screen mismatch')) AS preserved
 FROM expected e FULL JOIN counts c USING(sid,field);
COPY (SELECT sid,t,mean_rh,qm FROM obs WHERE instant IS NOT NULL AND mean_rh IS NOT NULL
 ORDER BY sid,t) TO 'alternate.parquet';
CREATE TEMP TABLE panel AS SELECT s.*,a.rh_first,a.rh_stop,a.td_first,a.td_stop FROM air.stations s
 LEFT JOIN (SELECT sid,min(t) FILTER(coalesce(instant,mean_rh) IS NOT NULL) AS rh_first,
 max(t) FILTER(coalesce(instant,mean_rh) IS NOT NULL)+1 AS rh_stop,
 min(t) FILTER(dew IS NOT NULL) AS td_first,max(t) FILTER(dew IS NOT NULL)+1 AS td_stop FROM obs GROUP BY sid) a USING(sid);
COPY (SELECT state='AK' AS alaska,count(*) AS sites,count(rh_first) AS rh_sites,count(td_first) AS td_sites,
 sum(stop_t-first_t) AS hours,sum(rh_stop-rh_first) AS rh_span,sum(td_stop-td_first) AS td_span
 FROM panel GROUP BY 1 ORDER BY 1) TO 'reports/panel.csv' (HEADER);
COPY (SELECT count(instant) AS rhum,count(mean_rh) AS rhumv,countif(instant IS NOT NULL AND mean_rh IS NOT NULL) AS both_rh,
 count(coalesce(instant,mean_rh)) AS rh,count(dew) AS dew,countif(coalesce(instant,mean_rh)=0) AS dry
 FROM obs) TO 'reports/sensors.csv' (HEADER);
SET threads=1;
COPY (FROM panel ORDER BY sid) TO 'stations.parquet';
COPY (SELECT sid,t,coalesce(instant,mean_rh) AS rh,dew,coalesce(qi,qm,0) AS qr,coalesce(qd,0) AS qd,
 if(instant IS NOT NULL,1,if(mean_rh IS NOT NULL,2,0)) AS source FROM obs ORDER BY sid,t)
 TO 'source' (FORMAT parquet,PARTITION_BY(sid));
COPY (SELECT sid,t,temp,method::INTEGER AS method,review FROM air.samples)
 TO 'temperature' (FORMAT parquet,PARTITION_BY(sid));
