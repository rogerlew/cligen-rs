SET threads=1;
CREATE TEMP TABLE sites AS SELECT station,lat,lon,elevation_m,offset_hours,state NOT IN ('AK','HI') covered
FROM '@HA@/sites.csv' JOIN '@A@/temperature-offsets.csv' USING(station) JOIN '@HA@/cases.csv' USING(station)
WHERE td>0;
SELECT IF(count(*)=18 AND countif(covered)=15,'ok',error('direct Td sites')) FROM sites;
CREATE TEMP TABLE visible AS SELECT station,generate_subscripts(t,1)-1 AS idx,
 unnest(t) t,unnest(td) td,unnest(rh) rh,unnest(rain) rain FROM '@HS@/fixture/inputs/channels.parquet' JOIN sites USING(station);
SELECT IF(count(*)=18*26304 AND count(*)=count(DISTINCT(station,idx)) AND
 date_diff('hour',TIMESTAMP '2019-01-01 08:00',TIMESTAMP '2022-01-01 08:00')=26304
 AND TIMESTAMP '2019-01-01 08:00'+interval '424 days'=TIMESTAMP '2020-02-29 08:00','ok',error('axis')) FROM visible;
CREATE TEMP TABLE raw AS SELECT station,field,x FROM read_json_auto('weather.ndjson',format='newline_delimited') JOIN sites USING(station);
SELECT IF(count(*)=72 AND count(distinct(station,field))=72 AND bool_and(list_count(x)=26316),'ok',error('grid strips')) FROM raw;
CREATE TEMP TABLE wx AS
WITH grid AS (SELECT station,first(x) FILTER(field='shortwave_radiation') sol,first(x) FILTER(field='wind_u_component_10m') u,
 first(x) FILTER(field='wind_v_component_10m') v,first(x) FILTER(field='precipitation') rain FROM raw GROUP BY station)
SELECT station,generate_subscripts(sol,1)-1 AS utc,unnest(sol) sol,unnest(u) u,unnest(v) v,unnest(rain) precip FROM grid;
SELECT IF(count(*)=18*26304 AND bool_and(abs(precip-rain)<0.051),'ok',error('ERA5 rain clock')) FROM wx
JOIN (SELECT station,generate_subscripts(precip,1)+7 AS utc,unnest(precip) rain FROM '@HS@/fixture/inputs/era.parquet' JOIN sites USING(station))
USING(station,utc);
COPY (FROM wx ORDER BY station,utc) TO 'weather.parquet' (format parquet,compression zstd);
CREATE TEMP TABLE calendar AS
SELECT station,utc-8 AS idx,DATE '2019-01-01'+((utc+offset_hours)//24)::INT AS date,
 (utc+offset_hours)%24 AS hour,sol,u,v,precip FROM wx JOIN sites USING(station)
WHERE utc+offset_hours BETWEEN 0 AND 26303;
CREATE TEMP TABLE export AS
SELECT station,date,IF(count(t)=24,min(t),NULL) tmin_c,IF(count(t)=24,max(t),NULL) tmax_c,
 IF(count(td)=24,round(avg(td),6),NULL) td_c,NULL::DOUBLE rh_pct,round(sum(sol)*0.0036,5) solar_mj,
 round(avg(sqrt(u*u+v*v)),5) wind_ms,round((degrees(atan2(-avg(u),-avg(v)))+360)%360,5) wind_deg,
 round(sum(precip),4) rain_mm
FROM calendar LEFT JOIN visible USING(station,idx) GROUP BY station,date HAVING count(*)=24;
SELECT IF(count(*)=18*1096 AND count(*)=count(DISTINCT(station,date)) AND countif(date='2020-02-29')=18
 AND bool_and(solar_mj BETWEEN 0 AND 60 AND wind_ms BETWEEN 0 AND 100 AND wind_deg BETWEEN 0 AND 360 AND rain_mm BETWEEN 0 AND 2000),'ok',error('calendar')) FROM export;
-- Rust D is the simultaneous three-channel holdout. Reconstruct H13 from
-- its frozen resolved controls. Selection and weights use no truth values.
CREATE TEMP TABLE spans AS
WITH anchors AS (
 SELECT station,idx,(td IS NOT NULL AND (t IS NULL OR td<=t)) OR (t IS NOT NULL AND coalesce(rh>0,false)) AS ok FROM visible
), bounds AS (
 SELECT station,idx,max(idx) FILTER(ok) OVER (PARTITION BY station ORDER BY idx ROWS BETWEEN UNBOUNDED PRECEDING AND CURRENT ROW) l,
 min(idx) FILTER(ok) OVER (PARTITION BY station ORDER BY idx ROWS BETWEEN CURRENT ROW AND UNBOUNDED FOLLOWING) r FROM anchors
)
SELECT station,idx,CASE WHEN covered THEN 1. WHEN l IS NULL OR r IS NULL THEN 0.
 WHEN least(idx-l,r-idx)<=3 THEN 1. WHEN least(idx-l,r-idx)=4 THEN 0.84375
 WHEN least(idx-l,r-idx)=5 THEN 0.5 WHEN least(idx-l,r-idx)=6 THEN 0.15625 ELSE 0. END::DOUBLE AS w
FROM bounds JOIN sites USING(station);
CREATE TEMP TABLE fc AS
SELECT split_part(string_split(filename,'/')[-1],'.',1) AS station,hour-341888 AS idx,method,t,td
FROM read_parquet('@HS@/verified/10-1/D/*.parquet',filename=true) WHERE method IN (6,9);
CREATE TEMP TABLE paths AS SELECT station,idx,a.t AS air,IF(w=1,b.td,a.td+w*(b.td-a.td)) AS dew
FROM fc a JOIN fc b USING(station,idx) JOIN spans USING(station,idx)
WHERE a.method=6 AND b.method=9 AND a.t=b.t;
CREATE TEMP TABLE targets AS
SELECT station,date,min(y.t) AS tmin_c,max(y.t) AS tmax_c,avg(y.td) AS td_c
FROM '@HS@/fixture/private/truth.parquet' y JOIN calendar USING(station,idx) JOIN visible x USING(station,idx)
GROUP BY station,date HAVING count(*)=24 AND count(distinct hour)=24 AND count(y.t)=24 AND count(y.td)=24
 AND count(y.rh)=24 AND count(y.rain)=24 AND count(x.t)=0 AND count(x.td)=0 AND count(x.rh)=0 AND count(x.rain)=0;
SELECT IF(count(*)=615 AND count(distinct station)=18 AND bool_and(e.tmin_c IS NULL AND e.tmax_c IS NULL AND e.td_c IS NULL AND e.rh_pct IS NULL),
 'ok',error('leak or incomplete keys')) FROM targets JOIN export e USING(station,date);
CREATE TEMP TABLE candidate AS
SELECT station,date,min(air) AS tmin_c,max(air) AS tmax_c,avg(dew) AS td_c
FROM paths JOIN calendar USING(station,idx) JOIN targets USING(station,date)
GROUP BY station,date HAVING count(*)=24 AND count(distinct hour)=24 AND count(air)=24 AND count(dew)=24;
SELECT IF(count(*)=615,'ok',error('candidate keys')) FROM candidate JOIN targets USING(station,date);
COPY (SELECT station,date FROM targets ORDER BY station,date) TO 'keys.csv' (header);
COPY (FROM targets ORDER BY station,date) TO 'truth.parquet' (format parquet,compression zstd);
COPY (FROM candidate ORDER BY station,date) TO 'native.parquet' (format parquet,compression zstd);
COPY (SELECT station,covered,count(*) AS cases FROM targets JOIN sites USING(station) GROUP BY ALL ORDER BY station) TO 'counts.csv' (header);
COPY (SELECT station,* EXCLUDE(station) FROM export ORDER BY station,date) TO 'masked.parquet' (format parquet,compression zstd);
COPY (SELECT * EXCLUDE(covered) FROM sites ORDER BY station) TO 'sites.csv' (header);
