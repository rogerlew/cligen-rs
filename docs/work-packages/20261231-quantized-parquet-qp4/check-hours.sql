SET threads=8;
SET memory_limit='5GB';
CREATE TEMP VIEW synced AS FROM 'aligned.parquet';
CREATE TEMP TABLE expected AS
 SELECT v.* FROM single_site v JOIN common USING(utc_hour);
SELECT if(count(*)=94975 AND count(DISTINCT utc_hour)=94975 AND min(utc_hour)=394472 AND max(utc_hour)=489446,
 'pass',error('common interval')) AS utc_intersection FROM common;
SELECT if(count(*)=0,'pass',error('aligned stream')) AS alignment FROM (
 (FROM synced EXCEPT ALL FROM expected) UNION ALL (FROM expected EXCEPT ALL FROM synced));
CREATE TEMP VIEW clip AS FROM read_ndjson('clip.jsonl',sample_size=-1);
SELECT if(count(*)=120,'pass',error('leap clip count')) AS clip_count FROM clip;
SELECT if(count(*)=0,'pass',error('clipped forcing')) AS leap_clip FROM (
 (FROM clip EXCEPT ALL FROM synced WHERE utc_hour>=439710 AND utc_hour<439740)
 UNION ALL (FROM synced WHERE utc_hour>=439710 AND utc_hour<439740 EXCEPT ALL FROM clip));
CREATE TEMP TABLE native AS
 SELECT h.*,epoch_us(utc_start)//3600000000 AS utc_hour,s.offset_hours,
        p.action AS porter_action,r.weak_timing AS timing_review,c.pulse_rejected
 FROM q0_hourly h JOIN q0_stations s USING(network,station)
 LEFT JOIN s.porter_daily p USING(station,local_date)
 LEFT JOIN g.rain_timing_review r USING(station,local_date)
 LEFT JOIN s.daily_controls c USING(station,local_date)
 WHERE h.station IN ('USW00000209','USW00093729','2170:NV:SNTL','911:WA:SNTL');
SELECT if(count(*)=660327 AND count(DISTINCT (network,station,utc_hour))=660327
 AND countif(n.utc_hour IS NULL OR f.utc_hour IS NULL OR
          f.utc_hour+n.offset_hours<>f.local_day*24+f.local_hour OR
          n.local_date<>DATE '1970-01-01'+f.local_day::INTEGER OR f.local_hour NOT BETWEEN 0 AND 23
          OR (f.valid_hours & (1::BIGINT<<f.local_hour))=0)=0,
 'pass',error('site keys, clock or station boundaries')) AS clock
 FROM single_site f FULL JOIN native n USING(network,station,utc_hour);
CREATE TEMP TABLE masks AS SELECT network,station,date,valid_hours,
 CASE WHEN octet_length(exact_hours)=0 THEN 0 ELSE ('0x'||left(hex(exact_hours),2))::INT END AS exact_mask
 FROM read_parquet('delivery/stations/*.parquet')
 WHERE station IN ('USW00000209','USW00093729','2170:NV:SNTL','911:WA:SNTL');
CREATE TEMP MACRO raw(x,b) AS ((x IS NOT NULL)::BIGINT << b);
CREATE TEMP MACRO grade(x,b) AS (coalesce(x,0)::BIGINT << b);
SELECT if(count(*)=660327 AND countif(
 f.release IS DISTINCT FROM (SELECT release_id FROM 'delivery.json') OR
 f.valid_hours IS DISTINCT FROM v.valid_hours OR f.exact_mask IS DISTINCT FROM v.exact_mask OR
 f.fill_mask IS DISTINCT FROM n.fill_mask OR f.outside_mask IS DISTINCT FROM n.outside_mask OR
 f.review_mask IS DISTINCT FROM n.review_mask OR
 f.raw_mask IS DISTINCT FROM (raw(obs_temp_c,0)+raw(obs_rh_pct,1)+raw(obs_dew_c,2)+raw(obs_precip_mm,3)
    +raw(obs_wind_ms,4)+raw(obs_solar_j_m2,5)+raw(obs_wind_deg,6)) OR
 f.grades_lo IS DISTINCT FROM (grade(temp_grade,0)+grade(rh_grade,2)+grade(dew_grade,4)+grade(rain_grade,6)) OR
 f.grades_hi IS DISTINCT FROM (grade(speed_grade,0)+grade(solar_grade,2)+grade(bearing_grade,4)) OR
 f.rain_method IS DISTINCT FROM coalesce(n.rain_method,0) OR f.rain_ingest IS DISTINCT FROM coalesce(n.rain_ingest,0) OR
 f.rain_control IS DISTINCT FROM coalesce(n.rain_control,0) OR f.timing_review::BOOLEAN IS DISTINCT FROM n.timing_review OR
 f.pulse_rejected IS DISTINCT FROM n.pulse_rejected OR f.porter_action IS DISTINCT FROM n.porter_action
 )=0,'pass',error('provenance')) AS flags
 FROM single_site f JOIN native n USING(network,station,utc_hour)
 JOIN masks v ON v.station=f.station AND v.network=f.network AND v.date=n.local_date;
CREATE TEMP TABLE errors AS
 SELECT f.network,f.station,f.utc_hour,n.local_date,n.offset_hours,
 abs(f.air_k-273.15-n.temp_c) AS air, abs(f.dew_k-273.15-n.dew_c) AS dew,
 abs(f.rh_fraction*100-n.rh_pct) AS rh,abs(f.precip_m*1000-n.precip_mm) AS rain,
 abs(f.solar_w_m2*3600-n.solar_j_m2) AS solar,abs(f.wind_ms-n.wind_ms) AS speed,
 abs(((f.wind_from_deg-n.wind_deg+540)%360)-180) AS bearing,
 f.wind_from_deg IS NULL AS missing_direction,
 (n.wind_deg IS NULL)<>(f.wind_from_deg IS NULL) OR
 (n.wind_deg IS NULL)<>(f.east_ms IS NULL) OR (n.wind_deg IS NULL)<>(f.north_ms IS NULL) OR
 abs(f.east_ms+f.wind_ms*sin(radians(f.wind_from_deg)))>1e-10 OR
 abs(f.north_ms+f.wind_ms*cos(radians(f.wind_from_deg)))>1e-10 AS bad_vector,
 sign(f.air_k-273.15)<>sign(n.temp_c) OR (f.precip_m>0)<>(n.precip_mm>0) OR
 (f.solar_w_m2>0)<>(n.solar_j_m2>0) OR (f.wind_ms>0)<>(n.wind_ms>0) OR
 (f.dew_k>f.air_k)<>(n.dew_c>n.temp_c) AS changed
 FROM single_site f JOIN native n USING(network,station,utc_hour);
-- Numerical tolerances are in the original units with 1e-9 conversion slack.
SELECT if(count(*)=660327 AND countif(changed OR bad_vector OR
 air IS NULL OR dew IS NULL OR rh IS NULL OR rain IS NULL OR solar IS NULL OR speed IS NULL OR
 air>0.100000001 OR dew>0.100000001 OR rh>0.200000001 OR rain>0.050000001 OR
 solar>18000.000000001 OR speed>0.100000001 OR bearing>0.704000001)=0,
 'pass',error('conversion or support')) AS forcing FROM errors;
COPY (SELECT network,station,offset_hours,count(*) AS hours,countif(missing_direction) AS no_direction,
 countif(month(local_date)=2 AND day(local_date)=29) AS leap_hours,
 round(max(air),8) AS air_c,round(max(dew),8) AS dew_c,round(max(rh),8) AS rh_pp,
 round(max(rain),8) AS rain_mm,round(max(solar),6) AS solar_j_m2,
 round(max(speed),8) AS wind_ms,round(max(bearing),8) AS bearing_deg
 FROM errors GROUP BY 1,2,3 ORDER BY 1,2) TO 'hourly-maxima.csv' (HEADER);
COPY (SELECT count(*) AS shared_hours,min(utc_hour) AS first_utc_hour,max(utc_hour)+1 AS end_utc_hour,
 (SELECT count(*) FROM synced) AS aligned_rows,(SELECT count(*) FROM clip) AS clip_rows,
 (SELECT count(*) FROM (SELECT utc_hour FROM synced GROUP BY utc_hour HAVING count(DISTINCT local_day)>1)) AS different_local_dates
 FROM common) TO 'alignment.csv' (HEADER);
CREATE TEMP TABLE closure AS
 WITH totals AS (
 SELECT network,station,DATE '1970-01-01'+local_day::INT AS date,
 count(*) AS hours,sum(precip_m*1000 ORDER BY local_hour) AS rain,
 sum(solar_w_m2*3600 ORDER BY local_hour)/1e6 AS energy
 FROM single_site GROUP BY 1,2,3)
 SELECT t.network,t.station,t.date,t.hours,bit_count(d.valid_hours) AS required,
 abs(t.rain-d.precip_total_mm) AS depth_error,abs(t.energy-d.solar_mj_m2) AS energy_error
 FROM totals t JOIN read_parquet('delivery/stations/*.parquet') d USING(network,station,date);
SELECT if(count(*)=27515 AND sum(hours)=660327 AND countif(hours<>required OR
 depth_error>1e-9 OR energy_error>1e-9)=0,'pass',error('daily closure')) AS mass FROM closure;
COPY (SELECT count(*) AS dates,countif(hours<24) AS partial_dates,
 round(max(depth_error),16) AS max_depth_error_mm,round(max(energy_error),16) AS max_energy_error_mj_m2,
 (SELECT countif(dew_k>air_k) FROM single_site) AS dew_above_air,
 (SELECT countif(wind_from_deg IS NULL) FROM single_site) AS no_direction
 FROM closure) TO 'closure.csv' (HEADER);
