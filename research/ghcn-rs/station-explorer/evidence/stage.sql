SET threads=10;
SET memory_limit='8GB';
CREATE TEMP TABLE sites AS SELECT network,station,latitude,longitude,offset_hours,
 row_number() OVER(ORDER BY network,station)::INT site,
 date_diff('hour',timestamp '1980-01-01',first_local)::INT AS lo,span_hours AS n FROM q0_stations;
COPY (FROM sites ORDER BY site) TO 'sites.json' (FORMAT JSON, ARRAY);
COPY (SELECT site,date_diff('day',date '1980-01-01',local_date)::INT AS d,
 hours_in_span=24 AS eligible,coalesce(precip_mm>0,false) AS wet,
 coalesce(tmin_grade,0)::INT AS qmin,coalesce(tmax_grade,0)::INT AS qmax,
 coalesce(precip_grade,0)::INT AS qrain,coalesce(pulse_rejected,false) AS rejected,
 coalesce(action='uniform',false) AS uniform_day
 FROM q0_daily JOIN sites USING(network,station)
 LEFT JOIN s.porter_daily p USING(station,local_date))
 TO 'days' (FORMAT PARQUET,PARTITION_BY(site),COMPRESSION ZSTD);
COPY (SELECT site,(date_diff('hour',timestamp '1980-01-01',utc_start)+offset_hours-lo)::INT AS i,
 fill_mask::INT AS fill,outside_mask::INT AS ext,review_mask::INT AS review,
 if(obs_temp_c IS NULL,0,1)+if(obs_rh_pct IS NULL,0,2)+if(obs_dew_c IS NULL,0,4)+
 if(obs_precip_mm IS NULL,0,8)+if(obs_wind_ms IS NULL,0,16)+if(obs_solar_j_m2 IS NULL,0,32) AS raw_mask,
 coalesce(temp_grade,0)::INT+4*coalesce(rh_grade,0)::INT+16*coalesce(dew_grade,0)::INT+
 64*coalesce(rain_grade,0)::INT+256*coalesce(speed_grade,0)::INT+1024*coalesce(solar_grade,0)::INT+4096*coalesce(bearing_grade,0)::INT AS grades,
 if(wind_observed,1,0)+if(wind_ms=0,2,0)+if(daylight,4,0)+if(thermo_flags&16<>0,8,0)
 +if(rain_method IN (9,10) AND obs_precip_mm IS NOT NULL,16,0)+if(obs_wind_deg IS NOT NULL,32,0) AS extra,
 CASE solar_method WHEN 'observed' THEN 0 WHEN 'S2' THEN 1 WHEN 'F4' THEN 2 WHEN 'F0' THEN 3 WHEN 'L3' THEN 4 WHEN 'L5' THEN 5 ELSE error('solar method') END AS solar,
 precip_mm
 FROM q0_hourly JOIN sites USING(network,station))
 TO 'hours' (FORMAT PARQUET,PARTITION_BY(site),COMPRESSION ZSTD);
