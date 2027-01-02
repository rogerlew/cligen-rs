SET VARIABLE air=batch_files('filled');
SET VARIABLE rain=batch_files('rain/filled');
SET VARIABLE sun=batch_files('solar/filled');
SET VARIABLE moisture=batch_files('humidity/filled');
SET VARIABLE wind=batch_files('wind/filled');
CREATE OR REPLACE TEMP TABLE batch AS
WITH streams AS (
 SELECT h.*,a.qc,a.observed,p.* EXCLUDE(sid,t),w.* EXCLUDE(sid,t,qd),w.qd AS qb,
 l.watts,l.method AS solar_code,l.q AS solar_q,l.flags AS solar_flags,l.daylight,
 if(h.sid=a.sid AND h.sid=w.sid AND h.sid=p.sid AND h.sid=l.sid AND h.t=a.t AND h.t=w.t AND h.t=p.t AND h.t=l.t
 AND (a.observed IS NULL OR a.observed=h.temp),h.t,error('stream alignment')) AS hour_index
 FROM read_parquet(getvariable('moisture')) h
 POSITIONAL JOIN read_parquet(getvariable('air')) a
 POSITIONAL JOIN read_parquet(getvariable('wind')) w
 POSITIONAL JOIN read_parquet(getvariable('sun')) l
 POSITIONAL JOIN (SELECT r.* FROM read_parquet(getvariable('rain')) r JOIN stations USING(sid) WHERE t>=first_t AND t<stop_t ORDER BY sid,t) p),
 joined AS (SELECT x.*,s.* EXCLUDE(sid),coalesce(w.flags,0) AS wind_flags,z.t IS NOT NULL AS prolonged_zero,sc.sensor
 FROM streams x JOIN stations s USING(sid) LEFT JOIN wind_review w USING(sid,t)
 LEFT JOIN humidity_zero_runs z USING(sid,t) LEFT JOIN solar_codes sc USING(sid,t)),
 output AS (
 SELECT station,sid,hour_index AS t,timestamp '1980-01-01'+(hour_index-offset_hours)*interval 1 hour AS utc_start,
 (timestamp '1980-01-01'+hour_index*interval 1 hour)::DATE AS local_date,
 temp AS temp_c,dew AS dew_c,rh AS rh_pct,precip_mm,watts*3600. AS solar_j_m2,speed AS wind_ms,
 if(speed>0,bearing%360,NULL) AS wind_deg,vapor AS vapor_kpa,vpd AS vpd_kpa,
 observed AS obs_temp_c,if(qr>0,rh,NULL) AS obs_rh_pct,if(qd>0,dew,NULL) AS obs_dew_c,
 direct AS obs_precip_mm,gauge AS obs_gauge_mm,if(qs>0,speed,NULL) AS obs_wind_ms,
 if(qb>0,bearing,NULL) AS obs_wind_deg,if(solar_q>0,watts*3600.,NULL) AS obs_solar_j_m2,
 qc::UTINYINT AS temp_grade,qr::UTINYINT AS rh_grade,qd::UTINYINT AS dew_grade,qp::UTINYINT AS rain_grade,qg::UTINYINT AS gauge_grade,
 qs::UTINYINT AS speed_grade,qb::UTINYINT AS bearing_grade,solar_q::UTINYINT AS solar_grade,
 air_method::UTINYINT AS air_method,route::UTINYINT AS moisture_route,rain_method::UTINYINT AS rain_method,
 rain_donors::UTINYINT AS rain_donors,rain_flags::UTINYINT AS rain_flags,flags::UTINYINT AS thermo_flags,
 qs>0 AND (speed=0 OR qb>0) AS wind_observed,startup_prior::UTINYINT AS startup_prior,
 CASE WHEN qs>0 THEN 5 WHEN startup_prior IS NOT NULL THEN 7 WHEN t>=s_first AND t<s_stop THEN 2 ELSE 4 END::UTINYINT AS speed_method,
 CASE WHEN qb>0 THEN 5 WHEN speed=0 THEN NULL WHEN startup_prior IS NOT NULL THEN 7 WHEN t>=d_first AND t<d_stop THEN 2 ELSE 4 END::UTINYINT AS bearing_method,
 CASE solar_code WHEN 6 THEN 'observed' WHEN 3 THEN 'L3' WHEN 5 THEN 'L5' ELSE error('solar method') END AS solar_method,
 sensor AS solar_source,
 daylight,solar_flags::UTINYINT AS solar_flags,wind_flags::UTINYINT AS wind_flags,prolonged_zero,
 (if(qc=0,1,0)+if(qr=0,2,0)+if(qd=0,4,0)+if(qp=0,8,0)+if(wind_observed,0,16)+if(solar_q=0,32,0))::UTINYINT AS estimated,
 (if(t>=rh_first AND t<rh_stop,0,2)+if(t>=td_first AND t<td_stop,0,4)
 +if(speed_method=4 OR coalesce(bearing_method=4,false),16,0)+if(solar_code=5,32,0))::UTINYINT AS outside_mask,
 (if(review,1,0)+if(flags&96<>0,2,0)+if(flags&32<>0,4,0)
 +if(rain_flags&8<>0 OR precip_mm>50 OR (sid,t//24) IN (SELECT (sid,day) FROM 'pulse.parquet'),8,0)
 +if(wind_flags<>0,16,0)+if(solar_flags<>0,32,0))::UTINYINT AS review_mask
 FROM joined)
SELECT * EXCLUDE(estimated),estimated & ~outside_mask AS fill_mask FROM output ORDER BY sid,t;
CREATE TABLE IF NOT EXISTS hourly AS FROM batch LIMIT 0;
INSERT INTO hourly FROM batch;
DROP TABLE batch;
