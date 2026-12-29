.bail on
SET memory_limit='14GB';
ATTACH 'roster.duckdb' AS base (READ_ONLY);
CREATE TABLE element_support AS
 SELECT * FROM 'spans.parquet' ORDER BY station,element;
CREATE TABLE stations AS
 SELECT s.*,CASE WHEN q.eligible THEN 'eligible' WHEN q.measured>0 THEN 'partial' ELSE 'absent' END AS direction_screen,
 if(state IN ('AK','HI'),'T13','T14') AS air_model,'H13' AS moisture_model,
 state NOT IN ('AK','HI') AS prism,'storm-v1/0' AS rain_model,
 CASE WHEN w.pairs>=720 THEN 'W5G' WHEN w.pairs>0 THEN 'sparse' ELSE 'spatial' END AS wind_model,
 coalesce(w.pairs,0) AS vector_hours,w.first_hr AS first_vector_hr,w.last_hr AS last_vector_hr,
 if(solar_hours>0,'observed/S2/F4/F0','F4/F0') AS solar_model,
 solar_hours,first_solar_hr,last_solar_hr
 FROM base.stations s JOIN element_support q USING(station)
 LEFT JOIN (SELECT station,count(*) AS pairs,min(hr) AS first_hr,max(hr) AS last_hr
 FROM 'matched.parquet' GROUP BY station) w USING(station)
 JOIN (SELECT split_part(split_part(filename,'/',-1),'.',1) AS station,
 countif(method='observed') AS solar_hours,min(hour) FILTER(method='observed') AS first_solar_hr,
 max(hour) FILTER(method='observed') AS last_solar_hr
 FROM read_parquet('energy/*.parquet',filename=true) GROUP BY station) USING(station)
 WHERE q.element='wind_direction' ORDER BY station;
CREATE TABLE links AS FROM 'edges.csv' ORDER BY station,element,meters;
CREATE TABLE sources AS SELECT station,path AS source,sha256 FROM 'reports.csv'
 UNION ALL SELECT station,'USCRN/'||file,digest FROM read_csv('sun/packed/*.sources',
 columns={'station':'VARCHAR','file':'VARCHAR','digest':'VARCHAR'},header=false)
 UNION ALL SELECT NULL,filename,digest FROM 'inputs.csv' ORDER BY source;
SELECT if(countif(station IS NOT NULL)=7346 AND count(*)=count(DISTINCT source)
 AND countif(length(sha256)=64)=count(*),'pass',error('input digests')) AS provenance FROM sources;
CREATE TABLE identity AS SELECT 'station-climate-v2' AS schema_id,'US joint records, retrospective' AS scope,
 '1996-01-01'::DATE AS window_start,'2025-12-31'::DATE AS window_end,
 'fixed offset, interval start' AS hour_basis,version() AS duckdb_version,
 sha256(string_agg(source||':'||sha256,chr(10) ORDER BY source)) AS inputs_sha256 FROM sources;
CREATE TEMP VIEW radiation AS
 SELECT split_part(split_part(filename,'/',-1),'.',1) AS station,hour AS hr,
 solar_energy AS solar_j_m2,method AS solar_method,calibration_sites,obs_solar_j_m2
 FROM read_parquet('energy/*.parquet',filename=true);
-- All five input streams share the staged dense axes. Validate keys during
-- a linear scan so no national weather stream needs a hash table.
CREATE TEMP VIEW streams AS
 SELECT o.*,t.* EXCLUDE(station,hr),p.* EXCLUDE(station,hr),w.* EXCLUDE(station,hr),r.* EXCLUDE(station,hr),
 if(o.station=t.station AND o.station=p.station AND o.station=w.station AND o.station=r.station
 AND o.hr=t.hr AND o.hr=p.hr AND o.hr=w.hr AND o.hr=r.hr,o.hr,error('misaligned hourly inputs')) AS checked_hr
 FROM 'obs/*.parquet' o POSITIONAL JOIN 'thermal/*.parquet' t
 POSITIONAL JOIN 'rain/*.parquet' p POSITIONAL JOIN 'wind/*.parquet' w POSITIONAL JOIN radiation r;
CREATE TEMP VIEW bounds AS
 SELECT station,offset_hours,first_vector_hr,last_vector_hr,
 max(first_utc) FILTER(element='relative_humidity') AS rh_start,
 max(last_utc) FILTER(element='relative_humidity') AS rh_end,
 max(first_utc) FILTER(element='dew_point_temperature') AS dew_start,
 max(last_utc) FILTER(element='dew_point_temperature') AS dew_end
 FROM stations JOIN element_support USING(station) GROUP BY ALL;
CREATE TABLE hourly AS
 WITH assembled AS (
 SELECT station,TIMESTAMP '1980-01-01'+checked_hr*INTERVAL 1 HOUR AS utc_start,
 (utc_start+offset_hours*INTERVAL 1 HOUR)::DATE AS local_date,
 temp_c,dew_c,rh_pct,precip_mm,solar_j_m2,vector_speed_ms AS wind_ms,
 CASE WHEN matched AND vector_speed_ms>0 THEN wind_direction ELSE vector_dir_deg END AS wind_deg,
 wet_probability,rain_donors::UTINYINT AS rain_donors,thermo_flags::UTINYINT AS thermo_flags,
 matched AS wind_observed,era_direction,solar_method,calibration_sites::USMALLINT AS solar_donors,
 temperature AS obs_temp_c,dew_point_temperature AS obs_dew_c,relative_humidity AS obs_rh_pct,
 precipitation AS obs_precip_mm,wind_speed AS obs_wind_ms,wind_direction AS obs_wind_deg,obs_solar_j_m2,
 (if(temperature IS NOT NULL,thermo_flags&1,0)+if(relative_humidity IS NOT NULL,thermo_flags&2,0)
 +if(dew_point_temperature IS NOT NULL,thermo_flags&4,0)
 +if(precipitation IN (152.4,203.2,228.6) OR (station='USW00003104' AND precipitation IN (759.5,762,764.5,767.1,769.6)),8,0)
 +if(obs_solar_j_m2 IS NOT NULL AND solar_method<>'observed',32,0))::UTINYINT AS review_mask,
 ((thermo_flags&7)+if(precipitation IS NULL OR review_mask&8<>0,8,0)
 +if(matched,0,16)+if(solar_method='observed',0,32))::UTINYINT AS estimated,
 (if(utc_start BETWEEN rh_start AND rh_end,0,2)+if(utc_start BETWEEN dew_start AND dew_end,0,4)
 +if(hr BETWEEN first_vector_hr AND last_vector_hr,0,16)+if(solar_method IN ('F4','F0'),32,0))::UTINYINT AS outside_mask
 FROM streams JOIN bounds USING(station))
 SELECT * EXCLUDE(estimated),estimated & ~outside_mask AS fill_mask
 FROM assembled ORDER BY station,utc_start;
CHECKPOINT;
SELECT if(count(*)=39857321 AND count(DISTINCT(station,utc_start))=39857321
 AND countif(temp_c IS NULL OR dew_c IS NULL OR rh_pct IS NULL OR precip_mm IS NULL OR solar_j_m2 IS NULL OR wind_ms IS NULL
 OR NOT isfinite(temp_c+dew_c+rh_pct+precip_mm+solar_j_m2+wind_ms+wet_probability)
 OR wet_probability NOT BETWEEN 0 AND 1 OR dew_c>temp_c OR rh_pct NOT BETWEEN 0 AND 100
 OR precip_mm<0 OR solar_j_m2<0 OR wind_ms<0 OR (wind_deg IS NULL)<>(wind_ms=0)
 OR wind_deg NOT BETWEEN 0 AND 360 OR (review_mask&(fill_mask|outside_mask))<>review_mask
 OR (((fill_mask|outside_mask)&1)=0 AND temp_c IS DISTINCT FROM obs_temp_c)
 OR (((fill_mask|outside_mask)&2)=0 AND rh_pct IS DISTINCT FROM obs_rh_pct)
 OR (((fill_mask|outside_mask)&4)=0 AND dew_c IS DISTINCT FROM obs_dew_c)
 OR (((fill_mask|outside_mask)&8)=0 AND precip_mm IS DISTINCT FROM obs_precip_mm)
 OR (solar_method='observed' AND solar_j_m2 IS DISTINCT FROM obs_solar_j_m2)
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
 countif(fill_mask&16<>0)::UTINYINT AS wind_fills,countif(fill_mask&32<>0)::UTINYINT AS solar_fills,
 countif(outside_mask&2<>0)::UTINYINT AS rh_outside,countif(outside_mask&4<>0)::UTINYINT AS dew_outside,
 countif(outside_mask&16<>0)::UTINYINT AS wind_outside,countif(outside_mask&32<>0)::UTINYINT AS solar_outside,countif(review_mask<>0)::UTINYINT AS reviewed
 FROM hourly GROUP BY station,local_date ORDER BY station,local_date;
CREATE TABLE support AS
 SELECT station,year(local_date) AS y,month(local_date) AS m,day(last_day(local_date)) AS calendar_days,
 countif(hours_in_span=24)::INT AS complete_days,sum(hours_in_span)::INT AS span_hours,
 sum(t_fills)::INT AS t_fills,sum(rh_fills)::INT AS rh_fills,sum(dew_fills)::INT AS dew_fills,
 sum(rain_fills)::INT AS rain_fills,sum(wind_fills)::INT AS wind_fills,
 sum(solar_fills)::INT AS solar_fills,sum(rh_outside)::INT AS rh_outside,sum(dew_outside)::INT AS dew_outside,
 sum(wind_outside)::INT AS wind_outside,sum(solar_outside)::INT AS solar_outside,sum(reviewed)::INT AS reviewed,
 if(count(precip_mm)=day(last_day(local_date)),max(max_hour_mm),NULL) AS month_peak_mm
 FROM daily GROUP BY station,year(local_date),month(local_date),day(last_day(local_date)) ORDER BY station,y,m;
CREATE TABLE annual AS
 SELECT station,y,dayofyear(make_date(y,12,31)) AS calendar_days,sum(complete_days)::INT AS days,
 sum(span_hours)::INT AS span_hours,sum(t_fills)::INT AS t_fills,sum(rh_fills)::INT AS rh_fills,
 sum(dew_fills)::INT AS dew_fills,sum(rain_fills)::INT AS rain_fills,sum(wind_fills)::INT AS wind_fills,
 sum(solar_fills)::INT AS solar_fills,sum(rh_outside)::INT AS rh_outside,sum(dew_outside)::INT AS dew_outside,
 sum(wind_outside)::INT AS wind_outside,sum(solar_outside)::INT AS solar_outside
 FROM support GROUP BY station,y ORDER BY station,y;
SELECT if(count(*)=202 AND bool_and(n=whole_years_in_span AND hours_total=span_hours),'pass',error('annual')) AS years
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
-- Raw baselines are independent by variable. An incomplete day cannot
-- supply an extremum, a total, or an antecedent for that variable.
CREATE TEMP TABLE original AS
 SELECT station,local_date,month(local_date) AS m,
 if(count(obs_temp_c)=24,min(obs_temp_c),NULL) AS lo,
 if(count(obs_temp_c)=24,max(obs_temp_c),NULL) AS hi,
 if(count(obs_dew_c)=24,avg(obs_dew_c),NULL) AS dew,
 if(count(obs_rh_pct)=24,min(obs_rh_pct),NULL) AS rhlo,
 if(count(obs_rh_pct)=24,max(obs_rh_pct),NULL) AS rhhi,
 if(count(obs_precip_mm)=24,sum(obs_precip_mm),NULL) AS p,
 if(count(obs_precip_mm)=24,max(obs_precip_mm),NULL) AS peak
 FROM hourly GROUP BY station,local_date;
CREATE TABLE observed_monthly AS
 WITH tagged AS (SELECT *,lag(p>0) OVER(PARTITION BY station ORDER BY local_date) AS previous FROM original),
 peaks AS (SELECT station,m,count(*) AS complete_rain_months,avg(x)*fullhart_factor AS mx30_mm_h FROM
 (SELECT station,m,year(local_date),max(peak) AS x FROM original GROUP BY station,m,year(local_date),day(last_day(local_date))
 HAVING count(peak)=day(last_day(local_date))) JOIN stations USING(station) GROUP BY station,m,fullhart_factor)
 SELECT station,m AS month,avg(p) FILTER(p>0) AS wet_mm,stddev_pop(p) FILTER(p>0) AS wet_sd_mm,
 pop_skew(if(p>0,p,NULL)) AS wet_skew,avg((p>0)::INT) FILTER(previous) AS wet_after_wet,
 avg((p>0)::INT) FILTER(NOT previous) AS wet_after_dry,
 avg(lo) AS tmin_c,avg(hi) AS tmax_c,avg(dew) AS dew_c,stddev_pop(lo) AS tmin_sd_c,stddev_pop(hi) AS tmax_sd_c,
 mx30_mm_h,coalesce(complete_rain_months,0) AS complete_rain_months,countif(p>0) AS wet_days,
 count(dew) AS dew_days,count(lo) AS t_days,count(p) AS rain_days,avg(p) AS daily_precip_mm,
 count(rhlo) AS rh_days,avg(rhlo) AS rhmin_pct,avg(rhhi) AS rhmax_pct,
 stddev_pop(rhlo) AS rhmin_sd_pct,stddev_pop(rhhi) AS rhmax_sd_pct
 FROM tagged LEFT JOIN peaks USING(station,m) GROUP BY station,m,mx30_mm_h,complete_rain_months ORDER BY station,m;
CREATE VIEW monthly_change AS SELECT station,month,
 m.tmin_c-o.tmin_c AS tmin_c,m.tmax_c-o.tmax_c AS tmax_c,m.dew_c-o.dew_c AS dew_c,
 m.rhmin_pct-o.rhmin_pct AS rhmin_points,m.rhmax_pct-o.rhmax_pct AS rhmax_points,
 m.daily_precip_mm-o.daily_precip_mm AS daily_precip_mm,m.wet_mm-o.wet_mm AS wet_mm,
 m.mx30_mm_h-o.mx30_mm_h AS mx30_mm_h,m.wet_after_wet-o.wet_after_wet AS wet_after_wet,
 m.wet_after_dry-o.wet_after_dry AS wet_after_dry
 FROM monthly m JOIN observed_monthly o USING(station,month);
CREATE VIEW reviewed AS SELECT * FROM hourly WHERE review_mask<>0;
CREATE TABLE flags AS SELECT * FROM (VALUES
 (1,'temperature'),(2,'relative humidity'),(4,'dew point'),(8,'precipitation'),(16,'wind vector'),(32,'solar radiation')
 ) t(bit_value,variable);
DETACH base;
CHECKPOINT;
