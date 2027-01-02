COPY (
 SELECT network,count(*) hours_total,count(obs_temp_c) raw_t,count(obs_rh_pct) raw_rh,count(obs_dew_c) raw_dew,
 count(obs_precip_mm) raw_rain,count(obs_solar_j_m2) raw_solar,count(obs_wind_ms) raw_speed,count(obs_wind_deg) raw_direction,
 countif(review_mask<>0) reviewed,countif(precip_mm>0) wet_hours,countif(solar_j_m2>0) lit_hours,
 countif(wind_deg IS NULL) no_direction,countif(temp_c IS NULL OR rh_pct IS NULL OR dew_c IS NULL OR
 precip_mm IS NULL OR solar_j_m2 IS NULL OR wind_ms IS NULL) missing,
 min(precip_mm) min_rain,min(solar_j_m2) min_solar,min(wind_ms) min_speed,min(rh_pct) min_rh,max(rh_pct) max_rh,
 min(wind_deg) min_dir,max(wind_deg) max_dir,countif(utc_start::TIMESTAMP+offset_hours*interval 1 hour < first_local OR
 utc_start::TIMESTAMP+offset_hours*interval 1 hour > last_local OR (utc_start+offset_hours*interval 1 hour)::date<>local_date) bad_clock
 FROM q0_hourly JOIN q0_stations USING(network,station)
 GROUP BY network ORDER BY network) TO 'counts.csv' (HEADER);
