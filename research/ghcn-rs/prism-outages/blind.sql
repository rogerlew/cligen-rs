SET threads=10;
CREATE TEMP TABLE roster AS FROM '@A@/cohorts.csv';
CREATE TEMP TABLE sites AS SELECT station,role,offset_hours FROM '@A@/sites.csv' JOIN '@A@/offsets.csv' USING(station);
CREATE TEMP TABLE expected AS FROM '@S@/private/expected.parquet';
CREATE TEMP TABLE visible AS SELECT station,generate_subscripts(t,1)-1 AS idx,unnest(t) AS t,unnest(rh) AS rh,
unnest(td) AS td,td IS NOT NULL AS supported FROM '@S@/base/channels.parquet' JOIN sites USING(station);
SELECT IF(count(*)=48*26304 AND count(DISTINCT (station,idx))=48*26304 AND
countif(supported)=48*26304,'ok',error('visible axes')) FROM visible;
CREATE TEMP TABLE needed AS FROM visible WHERE t IS NULL OR rh IS NULL OR (supported AND td IS NULL);
SELECT IF(count(*)=39922+39922+39908 AND count(*)=count(DISTINCT (station,element,idx)) AND
bool_and(t IS NULL AND rh IS NULL AND td IS NULL AND (element='relative_humidity' OR supported)),'ok',error('hidden keys'))
FROM expected JOIN needed USING(station,idx);
CREATE TEMP TABLE predictions AS
SELECT string_split(filename,'/')[-2] AS arm, split_part(string_split(filename,'/')[-1],'.',1) AS station,
hour-166568 AS idx,method,t,rh,td,e,vpd,flags
FROM read_parquet('@RUN@/10-1/HV*/*.parquet',filename=true);
CREATE MACRO sat(x) AS (0.6112*exp(17.67*x/(243.5+x)));
SELECT IF(count(*)=18*(SELECT count(*) FROM needed) AND count(t)=count(*) AND count(rh)=count(*) AND count(td)=count(*) AND count(e)=count(*) AND count(vpd)=count(*) AND count(flags)=count(*) AND count(*)=count(DISTINCT (station,idx,method,arm))
AND bool_and(method IN (6,9,10,11,12,13) AND arm IN ('HV13','HV14','HV15') AND isfinite(t) AND isfinite(td) AND rh BETWEEN 0 AND 100
AND e>0 AND abs(e-sat(td))<1e-9 AND abs(vpd-greatest(0,sat(t)-e))<1e-9 AND vpd>=0
AND ((flags&96)>0 OR (td<=t AND abs(rh-100*e/sat(t))<=if((flags&6)=0,1,1e-8)))),'ok',error('physical checks')) FROM predictions;
SELECT IF(count(*)=(SELECT count(*) FROM predictions) AND
bool_and((o.t IS NULL OR p.t=o.t) AND (o.rh IS NULL OR p.rh=o.rh) AND (o.td IS NULL OR p.td=o.td)
 AND ((flags&1)>0)=(o.t IS NULL) AND ((flags&2)>0)=(o.rh IS NULL) AND ((flags&4)>0)=(o.td IS NULL)
 AND ((flags&8)>0)=NOT supported),'ok',error('preservation')) FROM predictions p JOIN needed o USING(station,idx);
-- Reconstruct uninterrupted missing runs independently from the Rust
-- router. Never use the gap table, expected keys or block widths here.
CREATE TEMP TABLE runs AS
WITH anchors AS (
 SELECT station,idx,(td IS NOT NULL AND (t IS NULL OR td<=t)) OR
   (t IS NOT NULL AND coalesce(rh>0,false)) AS ok FROM visible
), bounds AS (
 SELECT station,idx,ok,
 max(idx) FILTER(ok) OVER (PARTITION BY station ORDER BY idx ROWS BETWEEN UNBOUNDED PRECEDING AND CURRENT ROW) AS l,
 min(idx) FILTER(ok) OVER (PARTITION BY station ORDER BY idx ROWS BETWEEN CURRENT ROW AND UNBOUNDED FOLLOWING) AS r
 FROM anchors
)
SELECT station,idx,l,r,IF(ok,0,r-l-1) AS span,
 least(idx-l,r-idx) AS distance,
 coalesce(NOT ok AND r-l-1 BETWEEN 1 AND 6,false) AS short
FROM bounds JOIN needed USING(station,idx);
-- Rebuild the schedule independently and check gridded inputs for all
-- sites and dates, including dates without any hidden station reports.
CREATE MACRO lost(i) AS ((i%32 BETWEEN 3 AND 4) OR (i%32 BETWEEN 13 AND 19) OR i%32=26);
CREATE TEMP TABLE grid_check AS
SELECT station,idx,tmin,tmax,td,lo,hi,dew
FROM '@S@/base/daily.parquet'
JOIN (SELECT station,idx,tmin lo,tmax hi FROM '@S@/base/extrema.parquet') USING(station,idx)
JOIN (SELECT station,generate_subscripts(td,1)-1 AS idx,unnest(td) AS td FROM '@S@/base/prism.parquet') USING(station,idx)
JOIN (SELECT station,generate_subscripts(td,1)-1 AS idx,unnest(td) AS dew FROM '@S@/base/moisture.parquet') USING(station,idx);
SELECT IF(count(*)=48*1097 AND count(*)=count(DISTINCT (station,idx))
 AND bool_and(IF(lost(idx),lo IS NULL AND hi IS NULL AND dew IS NULL,
 (lo,hi,dew) IS NOT DISTINCT FROM (tmin,tmax,td))),'ok',error('outage grid')) FROM grid_check;
CREATE TEMP TABLE schedule AS
WITH labels AS (SELECT station,idx,span,distance,short,(idx+8+offset_hours)//24 AS day_id,(idx+20)//24 AS label
FROM runs JOIN sites USING(station))
SELECT *,lost(day_id) OR lost(least(1096,day_id+1)) AS air_off,lost(label) AS moisture_off FROM labels;
CREATE TEMP TABLE weights AS
SELECT station,idx,arm,air_off,moisture_off,
 CASE WHEN arm='HV14' OR (arm='HV15' AND NOT moisture_off) THEN 1.
 WHEN span IS NULL OR span=0 THEN 0. WHEN distance<=3 THEN 1.
 WHEN distance=4 THEN 0.84375 WHEN distance=5 THEN 0.5 WHEN distance=6 THEN 0.15625 ELSE 0. END::DOUBLE AS wt
FROM schedule CROSS JOIN (VALUES ('HV13'),('HV14'),('HV15')) a(arm);
CREATE TEMP TABLE hybrid AS
SELECT station,arm,air_off,moisture_off,wt,count(*) AS rows_checked,
 countif(p.t<>a.t OR p.t<>b.t OR p.flags<>a.flags OR p.flags<>b.flags OR
 abs(p.td-(a.td+wt*(b.td-a.td)))>=1e-9 OR
 (wt=0 AND (p.td,p.rh,p.e,p.vpd) IS DISTINCT FROM (a.td,a.rh,a.e,a.vpd)) OR
 (wt=1 AND (p.td,p.rh,p.e,p.vpd) IS DISTINCT FROM (b.td,b.rh,b.e,b.vpd))) AS mismatches
FROM weights JOIN predictions p USING(station,idx,arm)
JOIN predictions a USING(station,idx,arm) JOIN predictions b USING(station,idx,arm)
WHERE p.method=13 AND a.method=6 AND b.method=9 GROUP BY station,arm,air_off,moisture_off,wt;
SELECT IF(count(DISTINCT (station,arm))=144 AND sum(rows_checked)=3*(SELECT count(*) FROM needed)
 AND sum(mismatches)=0,'ok',error('blend mismatch')) FROM hybrid;
SELECT IF(count(*)=3*(SELECT count(*) FROM needed)
AND bool_and((a.t,a.rh,a.td,a.flags) IS NOT DISTINCT FROM (b.t,b.rh,b.td,b.flags)),
'ok',error('H11 routing')) FROM predictions a JOIN predictions b USING(station,idx,arm) WHERE a.method=11 AND b.method=9;
SELECT IF(count(*)=(SELECT count(*) FROM schedule) AND countif(air_off)>0 AND countif(NOT air_off AND p.t<>b.t)>0
 AND bool_and((NOT air_off OR p.t=b.t) AND (NOT moisture_off OR air_off)),'ok',error('air handoff'))
FROM predictions p JOIN predictions b USING(station,idx,method) JOIN schedule USING(station,idx)
WHERE p.method=13 AND p.arm='HV15' AND b.arm='HV13';
COPY (FROM hybrid ORDER BY station,arm,air_off,moisture_off,wt) TO 'routes.csv' (header);
SELECT IF(count(*)=48 AND countif(returning_site)=47 AND bool_and(continental AND NOT prior_donor),
 'ok',error('prior exposure')) FROM sites JOIN roster USING(station);
SELECT IF(countif(lo IS NULL)=48*342,'ok',error('mask count')) FROM grid_check;
