SET threads=10;
CREATE TEMP TABLE roster AS FROM '@A@/cohorts.csv';
CREATE TEMP TABLE sites AS SELECT station,role,offset_hours FROM '@A@/sites.csv' JOIN '@A@/offsets.csv' USING(station);
CREATE TEMP TABLE expected AS FROM '@S@/private/expected.parquet';
CREATE TEMP TABLE visible AS SELECT station,generate_subscripts(t,1)-1 AS idx,unnest(t) AS t,unnest(rh) AS rh,
unnest(td) AS td,td IS NOT NULL AS supported FROM '@S@/base/channels.parquet' JOIN sites USING(station);
SELECT IF(count(*)=48*26304 AND count(DISTINCT (station,idx))=48*26304 AND
countif(supported)=48*26304,'ok',error('visible axes')) FROM visible;
CREATE TEMP TABLE needed AS FROM visible WHERE t IS NULL OR rh IS NULL OR (supported AND td IS NULL);
SELECT IF(count(*)=40636+40468+40557 AND count(*)=count(DISTINCT (station,element,idx)) AND
bool_and(t IS NULL AND rh IS NULL AND td IS NULL AND (element='relative_humidity' OR supported)),'ok',error('hidden keys'))
FROM expected JOIN needed USING(station,idx);
CREATE TEMP TABLE predictions AS
SELECT string_split(filename,'/')[-2] AS arm, split_part(string_split(filename,'/')[-1],'.',1) AS station,
hour-131504 AS idx,method,t,rh,td,e,vpd,flags
FROM read_parquet('@RUN@/10-1/HV*/*.parquet',filename=true);
CREATE MACRO sat(x) AS (0.6112*exp(17.67*x/(243.5+x)));
SELECT IF(count(*)=30*(SELECT count(*) FROM needed) AND count(t)=count(*) AND count(rh)=count(*) AND count(td)=count(*) AND count(e)=count(*) AND count(vpd)=count(*) AND count(flags)=count(*) AND count(*)=count(DISTINCT (station,idx,method,arm))
AND bool_and(method IN (6,9,10,11,12,13) AND arm IN ('HV13','HV14','HV15','HV16','HV17') AND isfinite(t) AND isfinite(td) AND rh BETWEEN 0 AND 100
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
 CASE WHEN arm='HV14' OR (arm IN ('HV15','HV16','HV17') AND NOT moisture_off) THEN 1.
 WHEN span IS NULL OR span=0 THEN 0. WHEN distance<=3 THEN 1.
 WHEN distance=4 THEN 0.84375 WHEN distance=5 THEN 0.5 WHEN distance=6 THEN 0.15625 ELSE 0. END::DOUBLE AS wt
FROM schedule CROSS JOIN (VALUES ('HV13'),('HV14'),('HV15'),('HV16'),('HV17')) a(arm);
CREATE TEMP TABLE hybrid AS
SELECT station,arm,air_off,moisture_off,wt,count(*) AS rows_checked,
 countif(p.t<>a.t OR p.t<>b.t OR p.flags<>a.flags OR p.flags<>b.flags OR
 abs(p.td-(a.td+wt*(b.td-a.td)))>=1e-9 OR
 (wt=0 AND (p.td,p.rh,p.e,p.vpd) IS DISTINCT FROM (a.td,a.rh,a.e,a.vpd)) OR
 (wt=1 AND (p.td,p.rh,p.e,p.vpd) IS DISTINCT FROM (b.td,b.rh,b.e,b.vpd))) AS mismatches
FROM weights JOIN predictions p USING(station,idx,arm)
JOIN predictions a USING(station,idx,arm) JOIN predictions b USING(station,idx,arm)
WHERE p.method=13 AND a.method=6 AND b.method=9 GROUP BY station,arm,air_off,moisture_off,wt;
SELECT IF(count(DISTINCT (station,arm))=240 AND sum(rows_checked)=5*(SELECT count(*) FROM needed)
 AND sum(mismatches)=0,'ok',error('blend mismatch')) FROM hybrid;
SELECT IF(count(*)=5*(SELECT count(*) FROM needed)
AND bool_and((a.t,a.rh,a.td,a.flags) IS NOT DISTINCT FROM (b.t,b.rh,b.td,b.flags)),
'ok',error('H11 routing')) FROM predictions a JOIN predictions b USING(station,idx,arm) WHERE a.method=11 AND b.method=9;
SELECT IF(count(*)=(SELECT count(*) FROM schedule) AND countif(air_off)>0 AND countif(NOT air_off AND p.t<>b.t)>0
 AND bool_and((NOT air_off OR p.t=b.t) AND (NOT moisture_off OR air_off)),'ok',error('air handoff'))
FROM predictions p JOIN predictions b USING(station,idx,method) JOIN schedule USING(station,idx)
WHERE p.method=13 AND p.arm='HV15' AND b.arm='HV13';
COPY (FROM hybrid ORDER BY station,arm,air_off,moisture_off,wt) TO 'routes.csv' (header);
SELECT IF(count(*)=48 AND countif(returning_site)=48 AND bool_and(continental AND NOT prior_donor),
 'ok',error('prior exposure')) FROM sites JOIN roster USING(station);
SELECT IF(countif(lo IS NULL)=48*342,'ok',error('mask count')) FROM grid_check;
-- Explicit air decoder checks pre-resolver sparse predictions, including
-- natural gaps. Rebuild local days directly from station offsets.
CREATE TEMP TABLE sparse AS
SELECT station,idx,t[1] AS base,t[2] AS intact,t[3] AS hard,t[4] AS plain,t[5] AS guarded
FROM read_json('air.ndjson',columns={station:'VARCHAR',idx:'INTEGER',t:'DOUBLE[]'},format='newline_delimited');
SELECT IF(count(*)=(SELECT count(*) FROM visible WHERE t IS NULL) AND count(*)=count(DISTINCT (station,idx))
 AND countif(t IS NULL)=count(*),'ok',error('air axis')) FROM sparse JOIN visible USING(station,idx);
CREATE TEMP TABLE edges AS
WITH hours AS (
 SELECT station,idx,(idx+8+offset_hours)//24 AS day_id,(idx+8+offset_hours)%24 AS h
 FROM visible JOIN sites USING(station)
), days AS (
 SELECT *,lost(day_id) OR lost(least(1096,day_id+1)) AS missing_grid FROM hours
)
SELECT station,idx,day_id,h,
 CASE WHEN missing_grid THEN 0
 WHEN h<7 AND day_id>0 AND lost(day_id-1) THEN h+1
 WHEN h>=17 AND day_id+2<=1096 AND lost(day_id+2) THEN 24-h
 ELSE 8 END AS d
FROM days;
CREATE TEMP TABLE air_days AS
SELECT station,day_id,min(coalesce(v.t,hard)) lo,max(coalesce(v.t,hard)) hi,
 min(coalesce(v.t,guarded)) g_lo,max(coalesce(v.t,guarded)) g_hi,
 min(coalesce(v.t,plain)) p_lo,max(coalesce(v.t,plain)) p_hi
FROM visible v JOIN edges USING(station,idx) LEFT JOIN sparse USING(station,idx) GROUP BY ALL;
SELECT IF(countif(lo<>g_lo OR hi<>g_hi)=0,'ok',error('guarded air extrema')) FROM air_days;
CREATE TEMP TABLE air_audit AS
WITH target AS (
 SELECT station,idx,day_id,d,base,hard,plain,guarded,lo,hi,
 IF(d BETWEEN 1 AND 6,base+([19,68,135,208,275,324][d]/343.)*(hard-base),hard) AS expected_plain
 FROM sparse JOIN edges USING(station,idx) JOIN air_days USING(station,day_id)
)
SELECT *,IF(hard IN (lo,hi),hard,greatest(lo,least(hi,expected_plain))) AS expected_guard FROM target;
SELECT IF(count(*)=(SELECT count(*) FROM sparse) AND bool_and(abs(plain-expected_plain)<1e-10
 AND abs(guarded-expected_guard)<1e-10 AND (d<>0 OR hard=base)
 AND (d BETWEEN 1 AND 6 OR (plain=hard AND guarded=hard))),'ok',error('taper formula')) FROM air_audit;
CREATE TEMP TABLE resolved AS
WITH paths AS (
 SELECT station,idx,max(t) FILTER(arm='HV15') hard,max(t) FILTER(arm='HV16') plain,max(t) FILTER(arm='HV17') guarded
 FROM predictions WHERE method=13 GROUP BY station,idx
)
SELECT station,day_id,min(coalesce(v.t,hard)) lo,max(coalesce(v.t,hard)) hi,
 min(coalesce(v.t,guarded)) g_lo,max(coalesce(v.t,guarded)) g_hi,
 min(coalesce(v.t,plain)) p_lo,max(coalesce(v.t,plain)) p_hi
FROM visible v JOIN edges USING(station,idx) LEFT JOIN paths USING(station,idx) GROUP BY ALL;
SELECT countif(lo<>g_lo OR hi<>g_hi) AS resolved_changes FROM resolved;
SELECT IF(countif(lo<>g_lo OR hi<>g_hi)=0 AND count(*)=(SELECT count(*) FROM air_days),
 'ok',error('resolved extrema')) FROM resolved;
SELECT IF(count(*)=5*40636 AND bool_and(t=CASE arm WHEN 'HV13' THEN base WHEN 'HV14' THEN intact
 WHEN 'HV15' THEN hard WHEN 'HV16' THEN plain ELSE guarded END),'ok',error('hidden air path'))
FROM sparse JOIN expected USING(station,idx) JOIN predictions USING(station,idx)
WHERE element='temperature' AND method=13;
COPY (WITH tap AS (
 SELECT station,count(*) AS missing,countif(d BETWEEN 1 AND 6) AS in_band,
 countif(plain<>hard) AS plain_changed,countif(guarded<>hard) AS guarded_changed,
 countif(plain<>guarded) AS protected_hours FROM air_audit GROUP BY station
), stats AS (
 SELECT station,count(*) AS days,countif(lo<>p_lo OR hi<>p_hi) AS plain_days,
 countif(lo<>g_lo OR hi<>g_hi) AS guarded_days FROM air_days GROUP BY station
), after_h13 AS (
 SELECT station,countif(lo<>p_lo OR hi<>p_hi) AS resolved_plain_days,
 countif(lo<>g_lo OR hi<>g_hi) AS resolved_guarded_days FROM resolved GROUP BY station
)
SELECT * FROM tap JOIN stats USING(station) JOIN after_h13 USING(station) ORDER BY station)
TO 'taper.csv' (header);
