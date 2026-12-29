.bail on
-- This session runs read-only with just the database in its directory.
SET threads=1;
SELECT if(count(*)=202 AND sum(span_hours)=39857321 AND sum(whole_years_in_span)=4246,
 'pass',error('roster')) AS roster FROM stations;
SELECT if(count(*)=2424 AND count(mx30_mm_h)=2424
 AND count(rhmin_pct)=2424 AND count(rhmax_pct)=2424 AND min(complete_months)>=12 AND sum(complete_months)=54271,
 'pass',error('monthly')) AS parameters FROM monthly;
SELECT if(count(*)=2424 AND max(abs(total-1))<1e-12 AND sum(n)=39857321 AND sum(measured)=14764016,
 'pass',error('wind')) AS wind FROM (SELECT station,month,sum(samples) n,sum(frequency) total,
 sum(observed_hours) measured FROM wind_sectors GROUP BY ALL);
SELECT if(count(*)=1660896 AND countif(hours_in_span=24)=1660521
 AND countif(month(local_date)=2 AND day(local_date)=29)=1136
 AND countif((hours_in_span=24) IS DISTINCT FROM (rhmin_pct IS NOT NULL AND dew_c IS NOT NULL
 AND tmin_c IS NOT NULL AND tmax_c IS NOT NULL AND solar_mj_m2 IS NOT NULL AND precip_mm IS NOT NULL AND wind_ms IS NOT NULL))=0,
 'pass',error('daily')) AS dates FROM daily;
SELECT if(count(*)=39857321 AND count(obs_temp_c)=39682560 AND count(obs_dew_c)=18740387
 AND count(obs_rh_pct)=32943915 AND count(obs_precip_mm)=38645123
 AND count(obs_wind_ms)=30793140 AND count(obs_wind_deg)=15317277
 AND count(obs_solar_j_m2)=18387009 AND countif(solar_method='observed')=18362774
 AND countif(era_direction)=28049 AND countif(review_mask&8<>0)=64 AND countif(review_mask&32<>0)=24235
 AND countif((outside_mask&fill_mask)<>0 OR outside_mask&9<>0
 OR (fill_mask&32<>0)<>(solar_method='S2') OR (outside_mask&32<>0)<>(solar_method IN ('F4','F0'))
 OR (solar_method='observed')<>(obs_solar_j_m2 IS NOT NULL AND review_mask&32=0)
 OR (((fill_mask|outside_mask)&1)<>0)<>(obs_temp_c IS NULL OR review_mask&1<>0)
 OR (((fill_mask|outside_mask)&2)<>0)<>(obs_rh_pct IS NULL OR review_mask&2<>0)
 OR (((fill_mask|outside_mask)&4)<>0)<>(obs_dew_c IS NULL OR review_mask&4<>0)
 OR (((fill_mask|outside_mask)&8)<>0)<>(obs_precip_mm IS NULL OR review_mask&8<>0)
 OR (((fill_mask|outside_mask)&16)<>0)=wind_observed OR (wind_observed AND era_direction)
 OR (wind_ms>0 AND wind_deg IS NULL))=0,'pass',error('support')) AS masks FROM hourly;
SELECT if(count(*)=2424 AND max(abs(lo-rhmin_pct))<1e-10 AND max(abs(hi-rhmax_pct))<1e-10
 AND max(abs(r-daily_precip_mm))<1e-10,'pass',error('daily pooling')) AS pooling
 FROM (SELECT station,month(local_date) AS month,avg(low) lo,avg(high) hi,avg(p) r
 FROM (SELECT station,local_date,min(rh_pct) low,max(rh_pct) high,sum(precip_mm) p FROM hourly
 GROUP BY station,local_date HAVING count(*)=24) GROUP BY ALL) JOIN monthly USING(station,month);
SELECT if(count(*)=202 AND bool_and(a=first_local AND b=last_local AND n=span_hours AND bad=0),
 'pass',error('per-station windows')) AS windows FROM
 (SELECT station,min(utc_start)+offset_hours*INTERVAL 1 HOUR AS a,max(utc_start)+offset_hours*INTERVAL 1 HOUR AS b,
 count(*) AS n,countif((outside_mask&2=0) IS DISTINCT FROM coalesce(utc_start BETWEEN r.first_utc AND r.last_utc,false)
 OR (outside_mask&4=0) IS DISTINCT FROM coalesce(utc_start BETWEEN d.first_utc AND d.last_utc,false)
 OR (outside_mask&16=0) IS DISTINCT FROM coalesce(date_diff('hour',TIMESTAMP '1980-01-01',utc_start)
 BETWEEN first_vector_hr AND last_vector_hr,false)
 OR (outside_mask&32=0) IS DISTINCT FROM coalesce(date_diff('hour',TIMESTAMP '1980-01-01',utc_start)
 BETWEEN first_solar_hr AND last_solar_hr,false)) bad
 FROM hourly JOIN stations USING(station)
 JOIN (FROM element_support WHERE element='relative_humidity') r USING(station)
 JOIN (FROM element_support WHERE element='dew_point_temperature') d USING(station)
 GROUP BY station,offset_hours) JOIN stations USING(station);
COPY (SELECT station,first_local,last_local,whole_years_in_span,air_model,span_hours,
 x.* EXCLUDE(station) FROM stations JOIN (SELECT station,sum(complete_days) AS full_days,
 sum(t_fills) AS temp_fills,sum(dew_fills) AS dew_fills,sum(rh_fills) AS rh_fills,
 sum(rain_fills) AS rain_fills,sum(wind_fills) AS wind_fills,sum(solar_fills) AS solar_fills,
 sum(dew_outside) AS dew_outside,sum(rh_outside) AS rh_outside,sum(wind_outside) AS wind_outside,
 sum(solar_outside) AS solar_outside,sum(reviewed) AS review_hours
 FROM support GROUP BY station) x USING(station) ORDER BY station) TO 'coverage.csv' (HEADER);
COPY (WITH changes AS (UNPIVOT monthly_change ON COLUMNS(* EXCLUDE(station,month)) INTO NAME field VALUE delta)
 SELECT field,count(*) AS n,round(avg(delta),8) AS mean_change,round(avg(abs(delta)),8) AS mean_absolute_change,
 round(max(abs(delta)),8) AS max_absolute_change FROM changes GROUP BY field ORDER BY field) TO 'changes.csv' (HEADER);
COPY (SELECT station,count(*) AS n,bit_xor(hash(h)) AS hourly_digest FROM hourly h GROUP BY station ORDER BY station)
 TO 'hourly-checks.csv' (HEADER);
COPY (SELECT variable,countif((fill_mask|outside_mask)&bit_value=0) AS observed,
 countif(fill_mask&bit_value<>0) AS filled,countif(outside_mask&bit_value<>0) AS outside_record,
 countif(review_mask&bit_value<>0) AS reviewed
 FROM hourly CROSS JOIN flags GROUP BY variable ORDER BY variable) TO 'origins.csv' (HEADER);
