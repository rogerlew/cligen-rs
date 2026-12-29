.bail on
SET threads=2;
SET memory_limit='1300MB';
ATTACH 'dev.duckdb' AS dev (READ_ONLY);
ATTACH 'screening.duckdb' AS audit (READ_ONLY);
-- Trim any temperature gap touching either edge, without using temperature values.
CREATE TEMP TABLE roster AS WITH limits AS (
 SELECT sid,coalesce(max(start_h+hours) FILTER(start_h<=lo AND start_h+hours>lo),lo)::INT AS first_t,
 coalesce(min(start_h) FILTER(start_h<stop AND start_h+hours>=stop),stop)::INT AS stop_t
 FROM 'stations.parquet' LEFT JOIN (FROM audit.gaps WHERE field='temp') USING(id) GROUP BY sid,lo,stop)
 SELECT s.*,l.first_t,l.stop_t,coalesce(d.kind='paired',false) AS donor
 FROM 'stations.parquet' s JOIN limits l USING(sid) LEFT JOIN dev.stations d USING(id);
SELECT if(count(*)=693 AND countif(donor)=77 AND countif(first_t>=stop_t OR (donor AND reserved_site))=0,
 'pass',error('wind roster')) AS roster FROM roster;
CREATE TEMP TABLE jobs AS SELECT replace(filename,'.json','.parquet') AS file,parquet_sha256
 FROM sources JOIN roster ON station=id WHERE duration='HOURLY' AND filename IS NOT NULL
 AND regexp_matches(request,'WSPDV::1|WDIRV::1');
SELECT if(count(*)=486,'pass',error('wind sources')) AS checked FROM jobs;
COPY (SELECT parquet_sha256||'  '||file FROM jobs ORDER BY file) TO 'wind.sha256' (HEADER false);
SET VARIABLE paths=(SELECT list(file ORDER BY file) FROM jobs);
CREATE TEMP TABLE obs AS WITH records AS (
 SELECT station AS id,period-87649 AS t,element,value,
 CASE qc WHEN 'V' THEN 3 WHEN 'C' THEN 2 WHEN 'E' THEN 1 END AS grade
 FROM read_parquet(getvariable('paths')) WHERE element IN ('WSPDV::1','WDIRV::1')
 AND isfinite(value) AND qc IN ('V','C','E')),
 accepted AS (SELECT sid,t,element,min(value) AS v,max(grade) AS q FROM records JOIN roster USING(id)
 WHERE t>=first_t AND t<stop_t GROUP BY sid,t,element HAVING min(value)=max(value)
 AND v BETWEEN 0 AND if(element='WSPDV::1',145,360))
SELECT sid,t,max(v) FILTER(element='WSPDV::1')*0.44704 AS speed,max(v) FILTER(element='WDIRV::1') AS bearing,
 coalesce(max(q) FILTER(element='WSPDV::1'),0) AS qs,coalesce(max(q) FILTER(element='WDIRV::1'),0) AS qd
 FROM accepted GROUP BY sid,t;
WITH span AS (SELECT id,sid,field,greatest(first_h,first_t) AS a,least(end_h,stop_t) AS b
 FROM roster JOIN audit.quality USING(id) WHERE field IN ('wind_speed','wind_vector') AND valid>0),
 loss AS (SELECT sid,field,sum(least(start_h+hours,b)-greatest(start_h,a)) AS n
 FROM span JOIN audit.gaps USING(id,field) WHERE start_h<b AND start_h+hours>a GROUP BY 1,2),
 expected AS (SELECT sid,field,greatest(b-a,0)-coalesce(n,0) AS k FROM span LEFT JOIN loss USING(sid,field)),
 counts AS (SELECT sid,'wind_speed' AS field,count(speed) AS k FROM obs GROUP BY 1
 UNION ALL SELECT sid,'wind_vector',countif(speed=0 OR (speed>0 AND bearing IS NOT NULL)) FROM obs GROUP BY 1)
 SELECT if(countif(coalesce(e.k,0)<>coalesce(c.k,0))=0,'pass',error('wind screen mismatch')) AS preserved
 FROM expected e FULL JOIN counts c USING(sid,field);
CREATE TEMP TABLE panel AS SELECT s.*,a.s_first,a.s_stop,a.d_first,a.d_stop FROM roster s
 LEFT JOIN (SELECT sid,min(t) FILTER(qs>0) AS s_first,max(t) FILTER(qs>0)+1 AS s_stop,
 min(t) FILTER(qd>0) AS d_first,max(t) FILTER(qd>0)+1 AS d_stop FROM obs GROUP BY sid) a USING(sid);
COPY (SELECT state='AK' AS alaska,count(*) AS sites,count(s_first) AS speed_sites,count(d_first) AS bearing_sites,
 countif(s_first IS NOT NULL AND d_first IS NOT NULL) AS both_sites,
 sum(stop_t-first_t) AS hours,sum(s_stop-s_first) AS speed_span,sum(d_stop-d_first) AS bearing_span
 FROM panel GROUP BY 1 ORDER BY 1) TO 'reports/panel.csv' (HEADER);
COPY (SELECT code,ordinal,units,count(*) AS listed,count(s.sid) AS roster_sites,count(height_in) AS heights
 FROM 'base/sensors.parquet' b LEFT JOIN panel s USING(id) WHERE freq='HOURLY' AND (code LIKE 'WSP%' OR code LIKE 'WDI%')
 GROUP BY ALL ORDER BY 1,2,3) TO 'reports/metadata.csv' (HEADER);
CREATE TEMP TABLE active AS FROM panel WHERE d_first IS NOT NULL;
COPY (SELECT DISTINCT replace(cell,'_',' ') AS point FROM active ORDER BY 1) TO 'wind-cells' (HEADER false);
COPY (SELECT DISTINCT replace(cell,'_',' ') AS point FROM active WHERE cell NOT IN
 (SELECT cell FROM dev.stations) ORDER BY 1) TO 'wind-extra' (HEADER false);
SELECT reserved_site,donor,s_first IS NULL AS dir_only,count(*),count(DISTINCT cell) FROM active GROUP BY ALL;
SET threads=1;
COPY (FROM panel ORDER BY sid) TO 'panel.parquet';
COPY (FROM obs ORDER BY sid,t) TO 'source' (FORMAT parquet,PARTITION_BY(sid));
