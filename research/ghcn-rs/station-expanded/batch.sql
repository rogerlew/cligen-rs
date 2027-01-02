SET VARIABLE files=(SELECT list(station ORDER BY station) FROM stations WHERE station BETWEEN '@first@' AND '@last@');
-- Verify every positional key before assembly. Each batch is ordered by station and hour.
CREATE OR REPLACE TEMP TABLE batch AS
WITH radiation AS (
 SELECT left(parse_filename(filename),11) AS station,hour AS hr,solar_energy AS solar_j_m2,
 method AS solar_method,calibration_sites,obs_solar_j_m2
 FROM read_parquet(list_transform(getvariable('files'), lambda s: 'energy/'||s||'.parquet'),filename=true)),
 streams AS (
 SELECT o.*,t.* EXCLUDE(station,hr),w.* EXCLUDE(station,hr),r.* EXCLUDE(station,hr),
 if(o.station=t.station AND o.station=w.station AND o.station=r.station AND o.hr=t.hr AND o.hr=w.hr AND o.hr=r.hr,
 o.hr,error('hourly key')) AS checked_hr
 FROM read_parquet(list_transform(getvariable('files'), lambda s: 'obs/'||s||'.parquet')) o
 POSITIONAL JOIN read_parquet(list_transform(getvariable('files'), lambda s: 'thermal/'||s||'.parquet')) t
 POSITIONAL JOIN read_parquet(list_transform(getvariable('files'), lambda s: 'wind/'||s||'.parquet')) w
 POSITIONAL JOIN radiation r),
 assembled AS (
 SELECT station,TIMESTAMP '1980-01-01'+checked_hr*interval '1 hour' AS utc_start,
 (utc_start+offset_hours*interval '1 hour')::DATE AS local_date,
 temp_c,dew_c,rh_pct,solar_j_m2,vector_speed_ms AS wind_ms,
 CASE WHEN matched AND vector_speed_ms>0 THEN wind_direction ELSE vector_dir_deg END AS wind_deg,
 thermo_flags::UTINYINT AS thermo_flags,matched AS wind_observed,era_direction,solar_method,calibration_sites::USMALLINT AS solar_donors,
 temperature AS obs_temp_c,dew_point_temperature AS obs_dew_c,relative_humidity AS obs_rh_pct,
 wind_speed AS obs_wind_ms,wind_direction AS obs_wind_deg,obs_solar_j_m2,
 (if(temperature IS NOT NULL,thermo_flags&1,0)+if(relative_humidity IS NOT NULL,thermo_flags&2,0)
 +if(dew_point_temperature IS NOT NULL,thermo_flags&4,0)
 +if(obs_solar_j_m2 IS NOT NULL AND solar_method<>'observed',32,0))::UTINYINT AS review_mask,
 ((thermo_flags&7)+if(matched,0,16)+if(solar_method='observed',0,32))::UTINYINT AS estimated,
 (if(utc_start BETWEEN rh_start AND rh_end,0,2)+if(utc_start BETWEEN dew_start AND dew_end,0,4)
 +if(hr BETWEEN first_vector_hr AND last_vector_hr,0,16)+if(solar_method IN ('F4','F0'),32,0))::UTINYINT AS outside_mask
 FROM streams JOIN stations USING(station)
 JOIN (SELECT station,max(first_utc) FILTER(element='relative_humidity') AS rh_start,
 max(last_utc) FILTER(element='relative_humidity') AS rh_end,max(first_utc) FILTER(element='dew_point_temperature') AS dew_start,
 max(last_utc) FILTER(element='dew_point_temperature') AS dew_end
 FROM element_support GROUP BY station) USING(station))
SELECT * EXCLUDE(estimated),estimated & ~outside_mask AS fill_mask FROM assembled ORDER BY station,utc_start;
SELECT IF(count(*)=(SELECT sum(span_hours) FROM stations WHERE station IN getvariable('files'))
 AND countif(temp_c IS NULL OR dew_c IS NULL OR rh_pct IS NULL OR solar_j_m2 IS NULL OR wind_ms IS NULL
 OR NOT isfinite(temp_c+dew_c+rh_pct+solar_j_m2+wind_ms) OR dew_c>temp_c OR rh_pct NOT BETWEEN 0 AND 100
 OR solar_j_m2<0 OR wind_ms<0 OR (wind_deg IS NULL)<>(wind_ms=0) OR wind_deg NOT BETWEEN 0 AND 360
 OR (review_mask&(fill_mask|outside_mask))<>review_mask OR (fill_mask&outside_mask)<>0
 OR (((fill_mask|outside_mask)&1)=0 AND temp_c IS DISTINCT FROM obs_temp_c)
 OR (((fill_mask|outside_mask)&2)=0 AND rh_pct IS DISTINCT FROM obs_rh_pct)
 OR (((fill_mask|outside_mask)&4)=0 AND dew_c IS DISTINCT FROM obs_dew_c)
 OR (solar_method='observed' AND solar_j_m2 IS DISTINCT FROM obs_solar_j_m2)
 OR (wind_observed AND (wind_ms<>obs_wind_ms OR (wind_ms>0 AND wind_deg IS DISTINCT FROM obs_wind_deg))))=0,
 'pass',error('hourly verification @first@')) FROM batch;
SELECT IF(count(*)=len(getvariable('files')) AND bool_and(n=span_hours AND a=lo AND z=hi AND uniq=n),
 'pass',error('station axis @first@')) FROM
 (SELECT station,count(*) n,count(DISTINCT utc_start) uniq,date_diff('hour',timestamp '1980-01-01',min(utc_start)) a,
 date_diff('hour',timestamp '1980-01-01',max(utc_start))+1 z FROM batch GROUP BY station) b JOIN stations USING(station);
CREATE TABLE IF NOT EXISTS hourly AS FROM batch LIMIT 0;
INSERT INTO hourly FROM batch;
-- Sum ordered hourly rows on one thread so daily aggregates replay exactly.
SET threads=1;
CREATE OR REPLACE TEMP TABLE days AS SELECT station,local_date,count(*)::UTINYINT AS hours_in_span,
 if(count(*)=24,min(temp_c),NULL) AS tmin_c,if(count(*)=24,max(temp_c),NULL) AS tmax_c,
 if(count(*)=24,avg(dew_c),NULL) AS dew_c,if(count(*)=24,min(rh_pct),NULL) AS rhmin_pct,
 if(count(*)=24,max(rh_pct),NULL) AS rhmax_pct,if(count(*)=24,sum(solar_j_m2)/1e6,NULL) AS solar_mj_m2,
 if(count(*)=24,avg(wind_ms),NULL) AS wind_ms,bit_or(fill_mask) AS fill_mask,
 bit_or(review_mask) AS review_mask,bit_or(outside_mask) AS outside_mask
 FROM batch GROUP BY station,local_date ORDER BY station,local_date;
CREATE TABLE IF NOT EXISTS daily AS FROM days LIMIT 0;
INSERT INTO daily FROM days;
DROP TABLE batch;
DROP TABLE days;
