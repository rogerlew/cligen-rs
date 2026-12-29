.bail on
-- Keep floating point reductions in a fixed order after parallel screening.
SET threads=1;
CREATE TABLE sources AS
 SELECT station,split_part(path,'/',-1) AS source,sha256 FROM 'reports.csv'
 UNION ALL SELECT NULL,source,sha256 FROM 'inputs.csv' ORDER BY source;
CREATE TABLE identity AS SELECT 'ghcnh-station-research-v1' AS schema_id,
 '1996-01-01'::DATE AS window_start,'2025-12-31'::DATE AS window_end,
 'development observations only' AS scope,version() AS duckdb_version,
 sha256(string_agg(source||':'||sha256,chr(10) ORDER BY source)) AS input_digest FROM sources;
CREATE TABLE metadata AS
 SELECT substr(line,1,11) station,substr(line,32,6)::DOUBLE AS elevation_m,
 substr(line,13,8)::DOUBLE AS latitude,substr(line,22,9)::DOUBLE AS longitude,line AS noaa_record
 FROM read_csv('stations.txt',columns={'line':'VARCHAR'},delim='|',header=false,quote='')
 SEMI JOIN 'pilot.csv' p ON substr(line,1,11)=p.station ORDER BY station;
CREATE TABLE stations AS
 SELECT station,station||'.par' AS par,pilot_rank,name,state,latitude,longitude,elevation_m,
 offset_hours,six_first AS first_local,six_last AS last_local,six_years AS whole_years_in_span,
 six_span_hours AS span_hours,wind_pair_hours,direction_screen,class AS climate_class,
 gauges,factor AS fullhart_factor,NULL::INT storm_type,NULL::DOUBLE tp6_in,
 'unresolved' AS scalar_status
 FROM 'pilot.csv' JOIN metadata USING(station) JOIN 'factors.parquet' USING(station)
 WHERE lat=latitude AND lon=longitude AND factor>0 AND elevation_m<>-999.9 ORDER BY station;
SELECT if(count(*)=50 AND count(DISTINCT par)=50,'pass',error('metadata')) AS roster FROM stations;
CREATE TABLE support AS FROM 'expected.parquet';
CREATE TABLE daily AS
 SELECT d.station,s.first_local::DATE+d.day_index AS local_date,d.* EXCLUDE(station,day_index)
 FROM 'days/*.parquet' d JOIN stations s USING(station) ORDER BY station,local_date;

-- Compare the new masks to the independent gap inventory before pooling.
CREATE TEMP VIEW observed AS
 UNPIVOT (SELECT station,sum(bit_count(p_mask)) precipitation,sum(bit_count(t_mask)) temperature,
 sum(bit_count(rh_mask)) relative_humidity,sum(bit_count(dew_mask)) dew_point_temperature,
 sum(bit_count(speed_mask)) wind_speed,sum(bit_count(direction_mask)) wind_direction
 FROM daily GROUP BY station) ON COLUMNS(* EXCLUDE(station)) INTO NAME element VALUE n;
SELECT if(count(*)=300 AND countif(n IS DISTINCT FROM observed)=0,'pass',error('hours')) AS masks
 FROM observed FULL JOIN support USING(station,element);
SELECT if(count(*)=479732 AND count(DISTINCT (station,local_date))=479732 AND
 countif(local_date NOT BETWEEN first_local::DATE AND last_local::DATE
 OR (rh_mask=16777215)<>(rhmin_pct IS NOT NULL) OR (rhmin_pct IS NULL)<>(rhmax_pct IS NULL)
 OR rhmin_pct<0 OR rhmin_pct>rhmax_pct OR rhmax_pct>100)=0,'pass',error('days')) AS dates
 FROM daily JOIN stations USING(station);
SELECT if(count(*)=50 AND bool_and(n=wind_pair_hours),'pass',error('wind overlap')) AS pairs
 FROM (SELECT station,sum(bit_count(speed_mask & direction_mask)) n FROM daily GROUP BY station)
 JOIN stations USING(station);
CREATE TABLE month_support AS
 SELECT station,year(local_date) AS y,month(local_date) AS m,day(last_day(local_date)) AS calendar_days,
 count(*) AS span_days,count(rhmin_pct) AS rh_days,count(tmin_c) AS t_days,
 count(dew_c) AS dew_days,count(precip_mm) AS p_days,
 sum(bit_count(rh_mask))::INT AS rh_hours,sum(bit_count(p_mask))::INT AS p_hours,
 sum(bit_count(t_mask))::INT AS t_hours,sum(bit_count(dew_mask))::INT AS dew_hours,
 sum(bit_count(speed_mask))::INT AS speed_hours,sum(bit_count(direction_mask))::INT AS direction_hours,
 if(count(precip_mm)=day(last_day(local_date)),max(max_hour_mm),NULL) AS complete_max_mm
 FROM daily GROUP BY station,year(local_date),month(local_date),day(last_day(local_date)) ORDER BY ALL;
CREATE VIEW year_support AS
 SELECT station,y,dayofyear(make_date(y,12,31)) AS calendar_days,
 sum(span_days) AS span_days,sum(rh_days) AS rh_days,sum(p_days) AS p_days,
 sum(t_days) AS t_days,sum(dew_days) AS dew_days
 FROM month_support GROUP BY station,y;
CREATE TEMP VIEW tagged AS
 SELECT *,year(local_date) AS y,month(local_date) AS m,precip_mm>0 AS wet,
 lag(precip_mm>0) OVER (PARTITION BY station ORDER BY local_date) AS prev_wet
 FROM daily;
CREATE TABLE humidity_monthly AS
 SELECT station,m AS month,count(rhmin_pct) AS days,
 count(DISTINCT y) FILTER(rhmin_pct IS NOT NULL) AS years,
 count(DISTINCT y) FILTER(rh_days=calendar_days) AS complete_months,
 avg(rhmin_pct) AS rhmin_pct,avg(rhmax_pct) AS rhmax_pct,
 stddev_pop(rhmin_pct) AS sd_rhmin_pct,stddev_pop(rhmax_pct) AS sd_rhmax_pct,
 avg(rhmin_pct) FILTER(rh_days=calendar_days) AS complete_month_rhmin_pct,
 avg(rhmax_pct) FILTER(rh_days=calendar_days) AS complete_month_rhmax_pct
 FROM tagged JOIN month_support USING(station,y,m) GROUP BY station,m ORDER BY station,m;

-- Undo the finite-sample correction for DuckDB skewness.
CREATE TEMP MACRO pop_skew(x) AS
 CASE WHEN count(x)=2 AND min(x)<>max(x) THEN 0.0
 WHEN count(x)>=3 AND stddev_pop(x)>0 THEN
 skewness(x)*(count(x)-2)/sqrt(count(x)*(count(x)-1)) END;
CREATE TEMP TABLE pooled AS
 SELECT station,m,count(tmin_c) AS nt,count(dew_c) AS nd,count(precip_mm) AS np,
 countif(wet) AS nw,count(wet) FILTER(prev_wet) AS nww,count(wet) FILTER(NOT prev_wet) AS nwd,
 avg(precip_mm) FILTER(wet) AS p_mean,stddev_pop(precip_mm) FILTER(wet) AS p_sd,
 pop_skew(if(wet,precip_mm,NULL)) AS p_skew,
 avg(wet::INT) FILTER(prev_wet) AS ww,avg(wet::INT) FILTER(NOT prev_wet) AS wd,
 avg(tmax_c) AS tmax,avg(tmin_c) AS tmin,stddev_pop(tmax_c) AS sdmax,
 stddev_pop(tmin_c) AS sdmin,avg(dew_c) AS dew
 FROM tagged GROUP BY station,m;
CREATE TEMP TABLE peaks AS
 SELECT station,m,count(complete_max_mm) AS n,avg(complete_max_mm)*fullhart_factor AS peak
 FROM month_support JOIN stations USING(station) GROUP BY station,m,fullhart_factor;


CREATE TEMP TABLE sectors AS
 SELECT i,['N','NNE','NE','ENE','E','ESE','SE','SSE','S','SSW','SW','WSW','W','WNW','NW','NNW'][i+1] AS sector
 FROM range(16) t(i);
CREATE TEMP TABLE wind AS
 SELECT station,month(TIMESTAMP '1980-01-01'+(hr+offset_hours)*INTERVAL 1 HOUR) AS m,
 if(speed=0,-1,floor((bearing+11.25)/22.5)::INT%16) AS i,
 count(*) AS n,avg(speed) AS mean_speed,stddev_pop(speed) AS sd_speed,pop_skew(speed) AS skew_speed
 FROM 'matched.parquet' JOIN stations USING(station) GROUP BY station,m,i;
CREATE TABLE wind_support AS
 WITH total AS (SELECT station,m,sum(n)::INT AS matched,sum(if(i=-1,n,0))::INT AS calm FROM wind GROUP BY station,m),
 hours AS (SELECT station,m,sum(speed_hours)::INT AS observed_speed,sum(direction_hours)::INT AS observed_direction
 FROM month_support GROUP BY station,m)
 SELECT station,m,observed_speed,observed_direction,coalesce(variable_reports,0) AS variable_reports,
 coalesce(matched,0) AS matched,coalesce(calm,0) AS calm,observed_speed-coalesce(matched,0) AS unmatched_speed
 FROM hours LEFT JOIN total USING(station,m) LEFT JOIN 'variable.parquet' USING(station,m) ORDER BY station,m;
CREATE TABLE wind_sectors AS
 SELECT station,m,i,sector,coalesce(n,0) AS n,matched,
 100.*coalesce(n,0)/nullif(matched,0) AS frequency,mean_speed,sd_speed,skew_speed
 FROM wind_support CROSS JOIN sectors LEFT JOIN wind USING(station,m,i) ORDER BY station,m,i;

-- B4 names and units. Keep the four RH extensions outside records 4–82.
CREATE TABLE fields AS
 SELECT * FROM (VALUES
 ('p_mean',4,'mm','inch'),('p_sd',5,'mm','inch'),('p_skew',6,'dimensionless','dimensionless'),
 ('ww',7,'fraction','fraction'),('wd',8,'fraction','fraction'),
 ('tmax',9,'°C','°F'),('tmin',10,'°C','°F'),('sdmax',11,'°C','°F'),('sdmin',12,'°C','°F'),
 ('solar',13,'MJ/m²/day','Langley/day'),('solar_sd',14,'MJ/m²/day','Langley/day'),
 ('half_hour_intensity',15,'mm/h','inch/hour'),('dew',16,'°C','°F'),
 ('time_to_peak',17,'fraction','fraction'),('calm',82,'percent','percent'),
 ('rhmin',NULL,'percent',NULL),('rhmax',NULL,'percent',NULL),
 ('sd_rhmin',NULL,'percentage points',NULL),('sd_rhmax',NULL,'percentage points',NULL)
 ) f(field,record,unit,file_unit)
 UNION ALL SELECT sector||'_'||suffix,(18+4*i+k)::INT,unit,unit FROM sectors CROSS JOIN
 (VALUES (0,'frequency','percent'),(1,'mean','m/s'),(2,'sd','m/s'),(3,'skew','dimensionless')) t(k,suffix,unit)
 ORDER BY record,field;
CREATE TEMP VIEW measurements AS
 SELECT pooled.station,pooled.m,v.* FROM pooled JOIN peaks USING(station,m)
 JOIN humidity_monthly h ON h.station=pooled.station AND h.month=pooled.m
 CROSS JOIN LATERAL (VALUES
 ('p_mean',p_mean,nw,'wet days'),('p_sd',p_sd,nw,'wet days'),('p_skew',p_skew,nw,'wet days'),
 ('ww',ww,nww,'wet antecedents'),('wd',wd,nwd,'dry antecedents'),
 ('tmax',tmax,nt,'days'),('tmin',tmin,nt,'days'),('sdmax',sdmax,nt,'days'),('sdmin',sdmin,nt,'days'),
 ('dew',dew,nd,'days'),('half_hour_intensity',peak,n,'complete months'),
 ('rhmin',rhmin_pct,days,'days'),('rhmax',rhmax_pct,days,'days'),
 ('sd_rhmin',sd_rhmin_pct,days,'days'),('sd_rhmax',sd_rhmax_pct,days,'days'),
 ('solar',NULL,0,'days'),('solar_sd',NULL,0,'days'),('time_to_peak',NULL,0,'events')
 ) v(field,estimate,samples,sample_unit)
 UNION ALL SELECT station,m,sector||'_'||suffix,x,samples,'hours' FROM wind_sectors CROSS JOIN LATERAL
 (VALUES ('frequency',frequency,matched),('mean',mean_speed,n),('sd',sd_speed,n),('skew',skew_speed,n)) v(suffix,x,samples)
 UNION ALL SELECT station,m,'calm',100.*calm/nullif(matched,0),matched,'hours' FROM wind_support;
CREATE TABLE details AS
 SELECT par,station,field,record,if(record=17,'bin','month') AS axis,
 if(record=17,NULL,m) AS month,if(record=17,m,NULL) AS bin,m AS slot,
 estimate,unit,samples,sample_unit,
 CASE WHEN record IN (4,5,15) THEN estimate/25.4 WHEN record IN (9,10,16) THEN estimate*1.8+32
 WHEN record IN (11,12) THEN estimate*1.8 WHEN record IS NOT NULL THEN estimate END AS file_value,
 file_unit,
 CASE WHEN record IN (13,14) THEN 'no_solar_series' WHEN record=17 THEN 'experimental_deferred'
 WHEN samples=0 THEN 'no_support' WHEN estimate IS NULL THEN 'undefined_moment'
 WHEN record=15 THEN 'fullhart' WHEN record>=18 AND direction_screen='review' THEN 'wind_review'
 WHEN record>=18 THEN 'matched_wind' WHEN record BETWEEN 4 AND 8 AND least(nw,nww,nwd)<30 THEN 'sparse_rain'
 ELSE 'observed' END AS disposition
 FROM measurements JOIN fields USING(field) JOIN stations USING(station) JOIN pooled USING(station,m)
 ORDER BY par,record,field,m;
CREATE VIEW primary_slots AS SELECT * FROM details WHERE axis='month';
CREATE TABLE station_documents AS
 WITH docs AS (
 SELECT par,to_json(struct_pack(schema_id:=schema_id,input_digest:=input_digest,
 station:=s,slots:=(SELECT list(d ORDER BY d.record,d.field,d.slot) FROM details d WHERE d.par=s.par))) AS document
 FROM stations s CROSS JOIN identity)
 SELECT *,sha256(document::VARCHAR) AS sha256 FROM docs ORDER BY par;
SELECT if(count(*)=49800 AND count(DISTINCT (par,field,slot))=49800 AND
 countif(NOT isfinite(estimate) OR NOT isfinite(file_value))=0 AND
 countif(record IS NULL AND estimate IS NOT NULL)=2400,'pass',error('slots')) AS slots FROM details;
SELECT if(count(*)=600 AND min(matched)>0 AND min(unmatched_speed)>=0 AND
 max(abs(100-total))<1e-8,'pass',error('sectors')) AS closure
 FROM wind_support JOIN (SELECT station,month AS m,sum(estimate) AS total FROM details
 WHERE field='calm' OR ends_with(field,'_frequency') GROUP BY station,month) USING(station,m);
SELECT if(count(*)=50 AND min(json_array_length(document,'$.slots'))=996,'pass',error('documents')) AS documents FROM station_documents;
-- Two unequal values have symmetric deviations. Identical values have
-- no defined standardized moment, even in the two-observation case.
SELECT if(pop_skew(x)=0 AND pop_skew(1::DOUBLE) IS NULL,'pass',error('two samples')) AS moments
 FROM (VALUES (0.3::DOUBLE),(0.5::DOUBLE)) v(x);
