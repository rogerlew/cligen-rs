.bail on
SET threads=2;
SET memory_limit='1300MB';
ATTACH 'air.duckdb' AS air (READ_ONLY);
ATTACH 'screen.duckdb' AS audit (READ_ONLY);
CREATE TEMP TABLE jobs AS SELECT replace(filename,'.json','.parquet') AS file,parquet_sha256
 FROM sources JOIN air.stations ON station=id WHERE duration='HOURLY' AND filename IS NOT NULL
 AND regexp_matches(request,'SRADV::1|SWINV::1') AND y<=2022;
SELECT if(count(*)=212,'pass',error('solar sources')) AS checked FROM jobs;
COPY (SELECT parquet_sha256||'  '||file FROM jobs ORDER BY file) TO 'solar.sha256' (HEADER false);
SET VARIABLE paths=(SELECT list(file ORDER BY file) FROM jobs);
CREATE TEMP TABLE obs AS WITH records AS (
 SELECT station AS id,period-87649 AS t,element,value,
 CASE qc WHEN 'V' THEN 3 WHEN 'C' THEN 2 WHEN 'E' THEN 1 END AS grade
 FROM read_parquet(getvariable('paths')) WHERE element IN ('SRADV::1','SWINV::1')
 AND isfinite(value) AND qc IN ('V','C','E')),
 accepted AS (SELECT sid,t,element,min(value) AS v,max(grade) AS q FROM records JOIN air.stations USING(id)
 WHERE t>=first_t AND t<stop_t GROUP BY sid,t,element HAVING min(value)=max(value)
 AND v BETWEEN 0 AND 1500)
SELECT sid,t,element,v AS watts,q FROM accepted;
SELECT if(count(*)=3009695 AND count(DISTINCT sid)=36 AND count(DISTINCT(sid,t))=count(*)
 AND countif(element<>'SRADV::1')=0,'pass',error('solar snapshot')) AS inventory FROM obs;
SELECT if(count(*)=92 AND countif(units IS DISTINCT FROM 'watt/m2')=0,'pass',error('solar units')) AS units
 FROM 'base/sensors.parquet' JOIN air.stations USING(id)
 WHERE freq='HOURLY' AND element IN ('SRADV::1','SWINV::1');
WITH span AS (SELECT id,sid,greatest(first_h,first_t) AS a,least(end_h,stop_t) AS b
 FROM air.stations JOIN audit.quality USING(id) WHERE field='solar' AND valid>0),
 loss AS (SELECT sid,sum(least(start_h+hours,b)-greatest(start_h,a)) AS n
 FROM span JOIN audit.gaps USING(id) WHERE field='solar' AND start_h<b AND start_h+hours>a GROUP BY 1),
 expected AS (SELECT sid,greatest(b-a,0)-coalesce(n,0) AS k FROM span LEFT JOIN loss USING(sid)),
 counts AS (SELECT sid,count(*) AS k FROM obs GROUP BY 1)
 SELECT if(countif(coalesce(e.k,0)<>coalesce(c.k,0))=0,'pass',error('solar screen mismatch')) AS preserved
 FROM expected e FULL JOIN counts c USING(sid);
CREATE TEMP TABLE panel AS SELECT s.*,a.r_first,a.r_stop FROM air.stations s
 LEFT JOIN (SELECT sid,min(t) AS r_first,max(t)+1 AS r_stop FROM obs GROUP BY sid) a USING(sid);
SELECT if(count(*)=534 AND sum(stop_t-first_t)=73567533 AND sum(r_stop-r_first)=3565259
 AND sum(coalesce(r_stop-r_first,stop_t-first_t))=72046842,'pass',error('solar calendar')) AS axis FROM panel;
COPY (SELECT if(state='AK','AK','CONUS') AS region,count(*) AS sites,count(r_first) AS measured,
 sum(r_stop-r_first) AS measured_span,sum(if(r_first IS NULL,stop_t-first_t,0)) AS modeled_span
 FROM panel GROUP BY 1 ORDER BY 1) TO 'reports/panel.csv' (HEADER);
COPY (SELECT element,q,count(*) AS hours,count(DISTINCT sid) AS sites,countif(watts=0) AS zeros
 FROM obs GROUP BY ALL ORDER BY 1,2) TO 'reports/grades.csv' (HEADER);
SET threads=1;
COPY (FROM panel ORDER BY sid) TO 'stations.parquet';
COPY (FROM obs ORDER BY sid,t) TO 'source' (FORMAT parquet,PARTITION_BY(sid));
