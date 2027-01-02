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
 SELECT s.*,l.first_t,l.stop_t,coalesce(d.kind='measured',false) AS donor
 FROM 'stations.parquet' s JOIN limits l USING(sid) LEFT JOIN dev.stations d USING(id);
SELECT if(count(*)=693 AND countif(donor)=36 AND countif(first_t>=stop_t OR (donor AND reserved_site))=0,
 'pass',error('solar roster')) AS roster FROM roster;
CREATE TEMP TABLE jobs AS SELECT replace(filename,'.json','.parquet') AS file,parquet_sha256
 FROM sources JOIN roster ON station=id WHERE duration='HOURLY' AND filename IS NOT NULL
 AND regexp_matches(request,'SRADV::1|SWINV::1');
COPY (SELECT parquet_sha256||'  '||file FROM jobs ORDER BY file) TO 'solar.sha256' (HEADER false);
SET VARIABLE paths=(SELECT list(file ORDER BY file) FROM jobs);
CREATE TEMP TABLE obs AS WITH records AS (
 SELECT station AS id,period-87649 AS t,element,value,
 CASE qc WHEN 'V' THEN 3 WHEN 'C' THEN 2 WHEN 'E' THEN 1 END AS grade
 FROM read_parquet(getvariable('paths')) WHERE element IN ('SRADV::1','SWINV::1')
 AND isfinite(value) AND qc IN ('V','C','E')),
 accepted AS (SELECT sid,t,element,min(value) AS v,max(grade) AS q FROM records JOIN roster USING(id)
 WHERE t>=first_t AND t<stop_t GROUP BY sid,t,element HAVING min(value)=max(value)
 AND v BETWEEN 0 AND 1500)
SELECT sid,t,element,v AS watts,q FROM accepted;
SELECT if(count(*)=123 AND countif(units IS DISTINCT FROM 'watt/m2')=0,'pass',error('solar units')) AS units
 FROM 'base/sensors.parquet' JOIN roster USING(id)
 WHERE freq='HOURLY' AND element IN ('SRADV::1','SWINV::1');
WITH span AS (SELECT id,sid,greatest(first_h,first_t) AS a,least(end_h,stop_t) AS b
 FROM roster JOIN audit.quality USING(id) WHERE field='solar' AND valid>0),
 loss AS (SELECT sid,sum(least(start_h+hours,b)-greatest(start_h,a)) AS n
 FROM span JOIN audit.gaps USING(id) WHERE field='solar' AND start_h<b AND start_h+hours>a GROUP BY 1),
 expected AS (SELECT sid,greatest(b-a,0)-coalesce(n,0) AS k FROM span LEFT JOIN loss USING(sid)),
 counts AS (SELECT sid,count(*) AS k FROM obs GROUP BY 1)
 SELECT if(countif(coalesce(e.k,0)<>coalesce(c.k,0))=0,'pass',error('solar screen mismatch')) AS preserved
 FROM expected e FULL JOIN counts c USING(sid);
SELECT if((SELECT count(*) FROM jobs)=289 AND count(*)=5249825 AND count(DISTINCT (sid,t))=5249825
 AND countif(t+1>=stop_t)=71,'pass',error('paired clock support')) AS snapshot FROM obs JOIN roster USING(sid);
CREATE TEMP TABLE paired AS SELECT sid,t,watts,q,element FROM obs JOIN roster USING(sid) WHERE t+1<stop_t;
CREATE TEMP TABLE panel AS SELECT s.*,a.r_first,a.r_stop,a.element FROM roster s
 LEFT JOIN (SELECT sid,min(t) AS r_first,max(t)+1 AS r_stop,element FROM paired GROUP BY sid,element) a USING(sid);
SELECT if(count(*)=693 AND count(r_first)=111 AND count(DISTINCT cell) FILTER(r_first IS NOT NULL)=100
 AND sum(stop_t-first_t) FILTER(r_first IS NOT NULL)=18249535 AND countif(donor AND r_first IS NOT NULL)=36
 AND countif((element='SWINV::1' AND (donor OR r_first<368184)) OR
 (element='SRADV::1' AND NOT reserved_site AND NOT donor))=0,'pass',error('unexpected sensor mix')) AS panel FROM panel;
COPY (SELECT reserved_site,donor,element,t>=368184 AS late,count(*) AS readings,count(DISTINCT sid) AS sites
 FROM paired JOIN roster USING(sid) GROUP BY ALL ORDER BY 1,2,3,4) TO 'reports/panel.csv' (HEADER);
COPY (SELECT DISTINCT replace(cell,'_',' ') AS point FROM panel WHERE r_first IS NOT NULL ORDER BY 1) TO 'solar-cells' (HEADER false);
COPY (SELECT DISTINCT replace(cell,'_',' ') AS point FROM panel WHERE r_first IS NOT NULL AND cell NOT IN
 (SELECT cell FROM dev.stations) ORDER BY 1) TO 'solar-extra' (HEADER false);
SET threads=1;
COPY (FROM panel ORDER BY sid) TO 'panel.parquet';
COPY (FROM paired ORDER BY sid,t) TO 'source' (FORMAT parquet,PARTITION_BY(sid));
