.bail on
ATTACH 'baseline.duckdb' AS base (READ_ONLY);
CREATE TABLE stations AS
 SELECT station,name,state,latitude,longitude,elevation_m,offset_hours,first_local,last_local,
 whole_years_in_span,span_hours,direction_screen,climate_class,fullhart_factor,
 if(state IN ('AK','HI'),'T13','T14') AS air_model,'H13' AS moisture_model,
 state NOT IN ('AK','HI') AS prism,'storm-v1/0' AS rain_model,'W5G' AS wind_model,
 'F4/F0' AS solar_model FROM base.stations ORDER BY station;
CREATE TABLE links AS FROM 'edges.csv' ORDER BY station,element,meters;
CREATE TABLE sources AS SELECT * FROM base.sources WHERE station IS NOT NULL
 UNION ALL SELECT NULL,filename AS source,digest AS sha256 FROM 'inputs.csv' ORDER BY source;
SELECT if(countif(source='baseline.duckdb' AND length(sha256)=64)=1,'pass',error('baseline digest')) AS provenance FROM sources;
CREATE TABLE identity AS SELECT 'station-climate-v1' AS schema_id,'development, retrospective' AS scope,
 '1996-01-01'::DATE AS window_start,'2025-12-31'::DATE AS window_end,
 'fixed offset, interval start' AS hour_basis,version() AS duckdb_version,
 sha256(string_agg(source||':'||sha256,chr(10) ORDER BY source)) AS inputs_sha256 FROM sources;
CREATE TEMP VIEW radiation AS
 SELECT split_part(split_part(filename,'/',-1),'.',1) AS station,hour AS hr,
 solar_energy AS solar_j_m2,method AS solar_method,calibration_sites
 FROM read_parquet('energy/*.parquet',filename=true);
-- Physical station-major layout allows zone-map pruning without an ART index.
CREATE TABLE hourly AS
 WITH assembled AS (
 SELECT station,hr,TIMESTAMP '1980-01-01'+hr*INTERVAL 1 HOUR AS utc_start,
 (utc_start+offset_hours*INTERVAL 1 HOUR)::DATE AS local_date,
 temp_c,dew_c,rh_pct,precip_mm,solar_j_m2,vector_speed_ms AS wind_ms,
 CASE WHEN matched AND vector_speed_ms>0 THEN wind_direction ELSE vector_dir_deg END AS wind_deg,
 wet_probability,rain_donors::UTINYINT AS rain_donors,thermo_flags::UTINYINT AS thermo_flags,
 matched AS wind_observed,era_direction,solar_method,calibration_sites::USMALLINT AS solar_donors,
 temperature AS obs_temp_c,dew_point_temperature AS obs_dew_c,relative_humidity AS obs_rh_pct,
 precipitation AS obs_precip_mm,wind_speed AS obs_wind_ms,wind_direction AS obs_wind_deg,
 ((thermo_flags&7)+8*if(precipitation IS NULL OR precipitation IN (152.4,203.2,228.6),1,0)
 +16*if(matched,0,1))::UTINYINT AS fill_mask,
 (if(temperature IS NOT NULL,thermo_flags&1,0)+if(relative_humidity IS NOT NULL,thermo_flags&2,0)
 +if(dew_point_temperature IS NOT NULL,thermo_flags&4,0)+if(precipitation IN (152.4,203.2,228.6),8,0))::UTINYINT AS review_mask
 FROM 'obs/*.parquet' JOIN 'thermal/*.parquet' USING(station,hr)
 JOIN 'rain/*.parquet' USING(station,hr) JOIN 'wind/*.parquet' USING(station,hr)
 JOIN radiation USING(station,hr) JOIN stations USING(station))
 SELECT * EXCLUDE(hr) FROM assembled ORDER BY station,utc_start;
CHECKPOINT;
SELECT if(count(*)=11512696 AND count(DISTINCT(station,utc_start))=11512696
 AND countif(temp_c IS NULL OR dew_c IS NULL OR rh_pct IS NULL OR precip_mm IS NULL OR solar_j_m2 IS NULL OR wind_ms IS NULL
 OR NOT isfinite(temp_c+dew_c+rh_pct+precip_mm+solar_j_m2+wind_ms+wet_probability)
 OR wet_probability NOT BETWEEN 0 AND 1 OR dew_c>temp_c OR rh_pct NOT BETWEEN 0 AND 100
 OR precip_mm<0 OR solar_j_m2<0 OR wind_ms<0 OR (wind_deg IS NULL)<>(wind_ms=0)
 OR wind_deg NOT BETWEEN 0 AND 360 OR (review_mask&fill_mask)<>review_mask
 OR ((fill_mask&1)=0 AND temp_c IS DISTINCT FROM obs_temp_c)
 OR ((fill_mask&2)=0 AND rh_pct IS DISTINCT FROM obs_rh_pct)
 OR ((fill_mask&4)=0 AND dew_c IS DISTINCT FROM obs_dew_c)
 OR ((fill_mask&8)=0 AND precip_mm IS DISTINCT FROM obs_precip_mm)
 OR (wind_observed AND (wind_ms<>obs_wind_ms OR (wind_ms>0 AND wind_deg IS DISTINCT FROM obs_wind_deg))))=0,
 'pass',error('hourly')) AS aligned FROM hourly;
SET threads=1;
CREATE TABLE daily AS
 SELECT station,local_date,count(*)::UTINYINT AS hours_in_span,
 if(count(*)=24,min(temp_c),NULL) AS tmin_c,if(count(*)=24,max(temp_c),NULL) AS tmax_c,
 if(count(*)=24,avg(dew_c),NULL) AS dew_c,
 if(count(*)=24,min(rh_pct),NULL) AS rhmin_pct,if(count(*)=24,max(rh_pct),NULL) AS rhmax_pct,
 if(count(*)=24,sum(precip_mm),NULL) AS precip_mm,
 if(count(*)=24,max(precip_mm),NULL) AS max_hour_mm,
 if(count(*)=24,sum(solar_j_m2)/1e6,NULL) AS solar_mj_m2,
 if(count(*)=24,avg(wind_ms),NULL) AS wind_ms,
 countif(fill_mask&1<>0)::UTINYINT AS t_fills,countif(fill_mask&2<>0)::UTINYINT AS rh_fills,
 countif(fill_mask&4<>0)::UTINYINT AS dew_fills,countif(fill_mask&8<>0)::UTINYINT AS rain_fills,
 countif(NOT wind_observed)::UTINYINT AS wind_fills,countif(review_mask<>0)::UTINYINT AS reviewed
 FROM hourly GROUP BY station,local_date ORDER BY station,local_date;
CREATE TABLE support AS
 SELECT station,year(local_date) AS y,month(local_date) AS m,day(last_day(local_date)) AS calendar_days,
 countif(hours_in_span=24)::INT AS complete_days,sum(hours_in_span)::INT AS span_hours,
 sum(t_fills)::INT AS t_fills,sum(rh_fills)::INT AS rh_fills,sum(dew_fills)::INT AS dew_fills,
 sum(rain_fills)::INT AS rain_fills,sum(wind_fills)::INT AS wind_fills,sum(reviewed)::INT AS reviewed,
 if(count(precip_mm)=day(last_day(local_date)),max(max_hour_mm),NULL) AS month_peak_mm
 FROM daily GROUP BY station,year(local_date),month(local_date),day(last_day(local_date)) ORDER BY station,y,m;
CREATE TABLE annual AS
 SELECT station,y,dayofyear(make_date(y,12,31)) AS calendar_days,sum(complete_days)::INT AS days,
 sum(span_hours)::INT AS span_hours,sum(t_fills)::INT AS t_fills,sum(rh_fills)::INT AS rh_fills,
 sum(dew_fills)::INT AS dew_fills,sum(rain_fills)::INT AS rain_fills,sum(wind_fills)::INT AS wind_fills
 FROM support GROUP BY station,y ORDER BY station,y;
SELECT if(count(*)=50 AND bool_and(n=whole_years_in_span AND hours_total=span_hours),'pass',error('annual')) AS years
 FROM (SELECT station,countif(days=calendar_days) AS n,sum(span_hours) AS hours_total FROM annual GROUP BY station)
 JOIN stations USING(station);
CREATE TEMP MACRO pop_skew(x) AS CASE WHEN count(x)=2 AND min(x)<>max(x) THEN 0.
 WHEN count(x)>=3 AND stddev_pop(x)>0 THEN skewness(x)*(count(x)-2)/sqrt(count(x)*(count(x)-1)) END;
CREATE TABLE monthly AS
 WITH tagged AS (SELECT *,month(local_date) AS m,precip_mm>0 AS wet,
 lag(precip_mm>0) OVER(PARTITION BY station ORDER BY local_date) AS prev_wet FROM daily),
 peaks AS (SELECT station,m,count(month_peak_mm) AS complete_months,avg(month_peak_mm)*fullhart_factor AS mx30_mm_h
 FROM support JOIN stations USING(station) GROUP BY station,m,fullhart_factor)
 SELECT station,m AS month,count(*) AS days,count(DISTINCT year(local_date)) AS years,
 complete_months,mx30_mm_h,avg(tmin_c) AS tmin_c,avg(tmax_c) AS tmax_c,
 stddev_pop(tmin_c) AS tmin_sd_c,stddev_pop(tmax_c) AS tmax_sd_c,avg(dew_c) AS dew_c,
 avg(rhmin_pct) AS rhmin_pct,avg(rhmax_pct) AS rhmax_pct,stddev_pop(rhmin_pct) AS rhmin_sd_pct,
 stddev_pop(rhmax_pct) AS rhmax_sd_pct,avg(solar_mj_m2) AS solar_mj_m2,stddev_pop(solar_mj_m2) AS solar_sd_mj_m2,
 avg(wind_ms) AS wind_ms,avg(precip_mm) AS daily_precip_mm,countif(wet) AS wet_days,
 avg(precip_mm) FILTER(wet) AS wet_mm,stddev_pop(precip_mm) FILTER(wet) AS wet_sd_mm,
 pop_skew(if(wet,precip_mm,NULL)) AS wet_skew,
 countif(prev_wet) AS wet_antecedents,countif(NOT prev_wet) AS dry_antecedents,
 avg(wet::INT) FILTER(prev_wet) AS wet_after_wet,avg(wet::INT) FILTER(NOT prev_wet) AS wet_after_dry
 FROM tagged JOIN peaks USING(station,m) WHERE hours_in_span=24
 GROUP BY station,m,complete_months,mx30_mm_h ORDER BY station,m;


CREATE TABLE wind_sectors AS
 WITH wind AS (SELECT station,month(local_date) AS m,wind_ms,wind_observed,
 if(wind_ms=0,-1,floor((wind_deg+11.25)/22.5)::INT%16) AS sector FROM hourly),
 bins AS (SELECT station,m,sector,count(*) AS n,countif(wind_observed) AS measured,
 avg(wind_ms) AS mean_ms,stddev_pop(wind_ms) AS sd_ms,pop_skew(wind_ms) AS skew FROM wind GROUP BY ALL),
 totals AS (SELECT station,m,sum(n) AS total FROM bins GROUP BY ALL)
 SELECT station,m AS month,sector AS sector_id,
 ['calm','N','NNE','NE','ENE','E','ESE','SE','SSE','S','SSW','SW','WSW','W','WNW','NW','NNW'][sector+2] AS sector,
 coalesce(n,0) AS samples,coalesce(measured,0) AS observed_hours,coalesce(n,0)/total AS frequency,
 mean_ms,sd_ms,skew FROM totals CROSS JOIN range(-1,16) r(sector)
 LEFT JOIN bins USING(station,m,sector) ORDER BY station,m,sector_id;
-- Preserve full precision comparisons in the same metric units as the model.
CREATE TABLE observed_monthly AS
 WITH original AS (SELECT station,month,
 max(estimate) FILTER(field='p_mean') AS wet_mm,max(estimate) FILTER(field='p_sd') AS wet_sd_mm,
 max(estimate) FILTER(field='p_skew') AS wet_skew,max(estimate) FILTER(field='ww') AS wet_after_wet,
 max(estimate) FILTER(field='wd') AS wet_after_dry,max(estimate) FILTER(field='tmin') AS tmin_c,
 max(estimate) FILTER(field='tmax') AS tmax_c,max(estimate) FILTER(field='dew') AS dew_c,
 max(estimate) FILTER(field='sdmin') AS tmin_sd_c,max(estimate) FILTER(field='sdmax') AS tmax_sd_c,
 max(estimate) FILTER(field='half_hour_intensity') AS mx30_mm_h,
 max(samples) FILTER(field='half_hour_intensity') AS complete_rain_months,
 max(samples) FILTER(field='p_mean') AS wet_days,max(samples) FILTER(field='dew') AS dew_days,
 max(samples) FILTER(field='tmin') AS t_days FROM base.details GROUP BY station,month),
 rain AS (SELECT station,month(local_date) AS month,count(precip_mm) AS rain_days,avg(precip_mm) AS daily_precip_mm
 FROM base.daily GROUP BY station,month(local_date))
 SELECT original.*,rain_days,daily_precip_mm,h.days AS rh_days,h.rhmin_pct,h.rhmax_pct,
 h.sd_rhmin_pct AS rhmin_sd_pct,h.sd_rhmax_pct AS rhmax_sd_pct
 FROM original JOIN base.humidity_monthly h USING(station,month) JOIN rain USING(station,month)
 ORDER BY station,month;
CREATE VIEW monthly_change AS SELECT station,month,
 m.tmin_c-o.tmin_c AS tmin_c,m.tmax_c-o.tmax_c AS tmax_c,m.dew_c-o.dew_c AS dew_c,
 m.rhmin_pct-o.rhmin_pct AS rhmin_points,m.rhmax_pct-o.rhmax_pct AS rhmax_points,
 m.daily_precip_mm-o.daily_precip_mm AS daily_precip_mm,m.wet_mm-o.wet_mm AS wet_mm,
 m.mx30_mm_h-o.mx30_mm_h AS mx30_mm_h,m.wet_after_wet-o.wet_after_wet AS wet_after_wet,
 m.wet_after_dry-o.wet_after_dry AS wet_after_dry
 FROM monthly m JOIN observed_monthly o USING(station,month);
CREATE VIEW reviewed AS SELECT * FROM hourly WHERE review_mask<>0;
CREATE TABLE flags AS SELECT * FROM (VALUES
 (1,'temperature'),(2,'relative humidity'),(4,'dew point'),(8,'precipitation'),(16,'wind vector')
 ) t(bit_value,variable);
DETACH base;
CHECKPOINT;
