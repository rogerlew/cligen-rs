SET threads=8;
SET memory_limit='6GB';
CREATE TEMP TABLE sites AS SELECT network,station,offset_hours,
 row_number() OVER(ORDER BY network,station)::INT site,
 date_diff('hour',timestamp '1970-01-01',first_local)::INT AS lo,span_hours AS n FROM q0_stations;
COPY (FROM sites ORDER BY site) TO 'sites.json' (FORMAT JSON, ARRAY);
COPY (SELECT site,date_diff('day',date '1970-01-01',local_date)::INT AS local_day,
 hours_in_span::INT AS n_hours,tmin_c,tmax_c,dew_c,rhmin_pct,rhmax_pct,precip_mm,max_hour_mm,solar_mj_m2,wind_ms,
 reported_tmin_c,reported_tmax_c,tmin_grade::INT AS tmin_grade,tmax_grade::INT AS tmax_grade,pulse_rejected,
 reported_precip_mm,coalesce(precip_grade,0)::INT AS precip_grade,
 r.weak_timing AS timing_review, p.action AS porter_action
 FROM q0_daily JOIN sites USING(network,station)
 LEFT JOIN s.porter_daily p USING(station,local_date)
 LEFT JOIN g.rain_timing_review r USING(station,local_date))
 TO 'days' (FORMAT PARQUET,PARTITION_BY(site),COMPRESSION ZSTD);
COPY (SELECT site,date_diff('hour',timestamp '1970-01-01',utc_start)::INT AS utc_hour,
 temp_c,rh_pct,dew_c,precip_mm,wind_ms,solar_j_m2,wind_deg,
 obs_temp_c,obs_rh_pct,obs_dew_c,obs_precip_mm,obs_wind_ms,obs_solar_j_m2,obs_wind_deg,
 fill_mask::INT AS fill_mask,outside_mask::INT AS outside_mask,review_mask::INT AS review_mask,
 temp_grade::INT AS temp_grade,rh_grade::INT AS rh_grade,dew_grade::INT AS dew_grade,rain_grade::INT AS rain_grade,
 speed_grade::INT AS speed_grade,solar_grade::INT AS solar_grade,bearing_grade::INT AS bearing_grade,
 rain_ingest::INT AS rain_ingest,rain_control::INT AS rain_control,rain_method::INT AS rain_method
 FROM q0_hourly JOIN sites USING(network,station))
 TO 'hours' (FORMAT PARQUET,PARTITION_BY(site),COMPRESSION ZSTD);
