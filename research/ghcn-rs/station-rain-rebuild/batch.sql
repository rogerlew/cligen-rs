.bail on
SET threads=6;
SET memory_limit='5GB';
ATTACH 'weather.duckdb' AS w (READ_ONLY);
SET VARIABLE files=(SELECT list(station ORDER BY station) FROM sites WHERE station BETWEEN '@first@' AND '@last@');
BEGIN;
CREATE TEMP TABLE r AS
 SELECT p.*,timestamp '1980-01-01'+p.hr*interval 1 hour AS utc_start FROM
 read_parquet(list_transform(getvariable('files'),lambda id: 'rain/'||id||'.parquet')) p
 POSITIONAL JOIN (SELECT station AS sid,hr AS t,precipitation AS original_mm FROM
 read_parquet(list_transform(getvariable('files'),lambda id: 'weather/obs/'||id||'.parquet'))) orig
 WHERE IF(p.station=sid AND p.hr=t AND p.obs_precip_mm IS NOT DISTINCT FROM original_mm,true,error('source'));
SELECT IF(count(*)=sum_expected AND countif(precip_mm IS NULL OR NOT isfinite(precip_mm) OR precip_mm<0
 OR (rain_ingest=0 AND rain_gap=0 AND precip_mm IS DISTINCT FROM obs_precip_mm) OR rain_donors NOT BETWEEN 0 AND 8
 OR (rain_gap>0) IS DISTINCT FROM (rain_ingest>=4 OR (rain_ingest=0 AND obs_precip_mm IS NULL))
 OR (reason IS NOT NULL)<>(rain_ingest=7) OR rain_ingest NOT BETWEEN 0 AND 7
 OR (rain_ingest IN (1,2) AND obs_precip_mm IS NOT NULL) OR (rain_ingest>=3 AND obs_precip_mm IS NULL)
 OR (rain_control<>0 AND rain_gap=0))=0,'ok',error('rain review'))
 FROM r LEFT JOIN (FROM rain_review WHERE reason<>'retained') USING(station,hr)
 CROSS JOIN (SELECT sum(span_hours) AS sum_expected FROM sites WHERE station IN getvariable('files')) GROUP BY sum_expected;
CREATE TEMP TABLE batch AS SELECT station,utc_start,local_date,temp_c,dew_c,rh_pct,precip_mm,solar_j_m2,wind_ms,wind_deg,
 NULL::DOUBLE AS wet_probability,rain_donors::UTINYINT AS rain_donors,thermo_flags,wind_observed,era_direction,
 solar_method,solar_donors,obs_temp_c,obs_dew_c,obs_rh_pct,obs_precip_mm,obs_wind_ms,obs_wind_deg,obs_solar_j_m2,
 (review_mask|if(rain_gap>0 AND obs_precip_mm IS NOT NULL,8,0))::UTINYINT AS review_mask,
 outside_mask,(fill_mask|if(rain_gap>0,8,0))::UTINYINT AS fill_mask,rain_ingest::UTINYINT AS rain_ingest,rain_gap,rain_control::UTINYINT AS rain_control
 FROM (FROM w.hourly WHERE station BETWEEN '@first@' AND '@last@') h JOIN r USING(station,utc_start) ORDER BY station,utc_start;
SELECT IF(count(*)=len(getvariable('files')) AND bool_and(n=span_hours AND n=uniq AND a=first_local AND b=last_local),
 'ok',error('bounds')) FROM sites JOIN (SELECT station,count(*) n,count(distinct utc_start) uniq,
 min(utc_start) + min(offset_hours)*interval 1 hour a,max(utc_start) + min(offset_hours)*interval 1 hour b
 FROM batch JOIN sites USING(station) GROUP BY station) USING(station);
CREATE TABLE IF NOT EXISTS hourly AS FROM batch LIMIT 0;
INSERT INTO hourly FROM batch;
