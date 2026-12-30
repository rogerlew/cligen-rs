.bail on
SET threads=8;
SET memory_limit='11GB';
SET preserve_insertion_order=true;
CREATE TABLE identity AS SELECT 'snotel-climate-v1' schema_id,'retrospective, unmasked, research only' usage_scope,
 'NRCS AWDB' network,1996 parameter_first_year,2025 parameter_last_year,1980 search_first_year,
 'UTC interval starts, local dates on fixed AWDB offsets' calendar;
CREATE TABLE stations AS
 SELECT id AS station,n.name,sid,state,lat AS latitude,lon AS longitude,elevation_m,utc_offset AS offset_hours,cell,
 timestamp '1980-01-01'+first_t*interval 1 hour AS first_local,
 timestamp '1980-01-01'+(stop_t-1)*interval 1 hour AS last_local,
 year(last_local+interval 1 hour)-year(first_local)-if(first_local=date_trunc('year',first_local),0,1) AS whole_years_in_span,
 stop_t-first_t span_hours,lo,stop,first_t,stop_t,rh_first,rh_stop,td_first,td_stop,s_first,s_stop,d_first,d_stop,r_first,r_stop,
 class climate_class,gauges AS fullhart_gauges,factor fullhart_factor,state<>'AK' AS prism,
 'S8' air_model,if(rh_first IS NULL,'R6','R5/R6') moisture_model,
 if(state='AK','P7','P8/P7') rain_model,if(s_first IS NULL,if(d_first IS NULL,'N4','N4/N2'),'N2/N4/N7') wind_model,
 if(r_first IS NULL,'L5','L3/L5') solar_model
 FROM 'panel.parquet' JOIN 'factors.parquet' USING(id) JOIN (SELECT id,name FROM 'base/roster.parquet') n USING(id) ORDER BY station;
SELECT if(count(*)=652 AND countif(fullhart_factor IS NULL AND climate_class='Dsb')=139 AND
 count(fullhart_factor)=513 AND sum(span_hours)=111898266,'pass',error('inventory')) AS roster FROM stations;
ATTACH 'preflight.duckdb' AS manifest (READ_ONLY);
CREATE TABLE sources AS SELECT s.station,duration,job,request,parquet_sha256,partial,absent
 FROM manifest.sources m JOIN stations s USING(station) WHERE filename IS NOT NULL AND duration IN ('DAILY','HOURLY')
 ORDER BY station,job;
DETACH manifest;
CREATE TABLE predictors AS FROM 'predictors.csv' ORDER BY field,source;
CREATE TABLE element_support AS SELECT id station,field AS element,n AS accepted_in_screen FROM 'expected.parquet' ORDER BY station,element;
CREATE TABLE controls AS SELECT station,date '1980-01-01'+c.day AS local_date,c.low AS tmin_c,c.high AS tmax_c,
 ql::UTINYINT AS tmin_grade,qh::UTINYINT AS tmax_grade,c.total AS precip_mm,qp::UTINYINT AS precip_grade,
 a.id IS NOT NULL AS pulse_rejected
 FROM (SELECT split_part(parse_filename(filename),'.',1)::INT sid,* EXCLUDE(filename)
 FROM read_parquet('controls/*.parquet',filename=true)) c JOIN stations USING(sid)
 LEFT JOIN 'pulse.parquet' a USING(sid,day) ORDER BY station,local_date;
CREATE TABLE wind_review AS FROM 'wind-review.parquet';
CREATE TABLE humidity_zero_runs AS FROM 'rh-zeros.parquet';
CREATE TABLE alternate_rh AS SELECT station,t,mean_rh,qm FROM 'aux/*.parquet' JOIN stations USING(sid)
 WHERE qi>0 AND qm>0 ORDER BY station,t;
CREATE TEMP MACRO batch_files(dir) AS (SELECT list(dir||'/'||sid||'.parquet' ORDER BY sid) FROM stations
 WHERE sid BETWEEN getvariable('batch_start') AND getvariable('batch_start')+15);
CREATE TEMP TABLE solar_codes AS SELECT sid,t,if(qa>0,'SRADV','SWINV') AS sensor FROM 'aux/*.parquet' WHERE qa+qb>0;
