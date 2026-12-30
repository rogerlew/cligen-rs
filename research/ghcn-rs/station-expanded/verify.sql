-- Confirm full hourly and daily coverage and preservation after database storage.
SET threads=6;
SET memory_limit='3GB';
CREATE TEMP TABLE audit AS SELECT station,count(*) AS hours,min(utc_start) AS first_utc,max(utc_start) AS last_utc,
 countif(temp_c IS NULL OR dew_c IS NULL OR rh_pct IS NULL OR wind_ms IS NULL OR solar_j_m2 IS NULL
 OR NOT isfinite(temp_c+dew_c+rh_pct+wind_ms+solar_j_m2) OR dew_c>temp_c OR rh_pct NOT BETWEEN 0 AND 100
 OR wind_ms<0 OR solar_j_m2<0 OR (wind_ms=0)<>(wind_deg IS NULL) OR wind_deg NOT BETWEEN 0 AND 360) AS invalid,
 countif(fill_mask&1<>0) AS temp_fills,countif(fill_mask&2<>0) AS rh_fills,countif(fill_mask&4<>0) AS dew_fills,
 countif(fill_mask&16<>0) AS vector_fills,countif(fill_mask&32<>0) AS solar_fills,
 countif(outside_mask&2<>0) AS rh_supplement,countif(outside_mask&4<>0) AS dew_supplement,
 countif(outside_mask&16<>0) AS vector_supplement,countif(outside_mask&32<>0) AS solar_supplement,
 countif(review_mask&1<>0) AS temp_review,countif(review_mask&2<>0) AS rh_review,
 countif(review_mask&4<>0) AS dew_review,countif(review_mask&32<>0) AS solar_review,
 countif(thermo_flags&8<>0) AS humidity_unanchored,countif(thermo_flags&64<>0) AS zero_rh,
 countif(review_mask<>0) AS reviewed,countif(wind_observed) AS pairs,countif(solar_method='observed') AS solar_readings,
 countif(wind_ms=0) AS calm,countif(era_direction) AS direction_fallback,
 countif(thermo_flags&32<>0) AS humidity_disagreement,
 countif((fill_mask&outside_mask)<>0 OR (review_mask&(fill_mask|outside_mask))<>review_mask
 OR (((fill_mask|outside_mask)&1)=0 AND temp_c IS DISTINCT FROM obs_temp_c)
 OR (((fill_mask|outside_mask)&2)=0 AND rh_pct IS DISTINCT FROM obs_rh_pct)
 OR (((fill_mask|outside_mask)&4)=0 AND dew_c IS DISTINCT FROM obs_dew_c)
 OR (solar_method='observed' AND solar_j_m2 IS DISTINCT FROM obs_solar_j_m2)
 OR (wind_observed AND (wind_ms<>obs_wind_ms OR (wind_ms>0 AND wind_deg IS DISTINCT FROM obs_wind_deg)))) AS breaks
 FROM hourly GROUP BY station;
SELECT IF(count(*)=1077 AND sum(hours)=213529709 AND sum(invalid+breaks)=0
 AND bool_and(hours=span_hours AND first_utc+offset_hours*INTERVAL '1 hour'=first_local
 AND last_utc+offset_hours*INTERVAL '1 hour'=last_local AND pairs=vector_hours AND solar_readings=solar_hours
 AND pairs+vector_fills+vector_supplement=hours AND solar_readings+solar_fills+solar_supplement=hours),
 'ok',error('stored hours')) FROM audit JOIN stations USING(station);
SELECT IF(count(*)=1077 AND bool_and(temp_fills-temp_review=t.gaps AND rh_fills-rh_review=r.gaps
 AND dew_fills-dew_review=d.gaps AND rh_supplement=hours-r.span_hours AND dew_supplement=hours-d.span_hours),
 'ok',error('humidity support')) FROM audit JOIN element_support r USING(station) JOIN element_support d USING(station)
 JOIN element_support t USING(station)
 WHERE t.element='temperature' AND r.element='relative_humidity' AND d.element='dew_point_temperature';
CREATE TEMP TABLE calendar AS SELECT station,count(*) AS dates,countif(hours_in_span=24) AS complete_dates,
 countif(month(local_date)=2 AND day(local_date)=29) AS leap_dates,min(local_date) AS a,max(local_date) AS b,
 sum(hours_in_span) AS slots,countif(hours_in_span NOT BETWEEN 1 AND 24 OR
 (hours_in_span=24 AND (tmin_c IS NULL OR tmax_c IS NULL OR rhmin_pct IS NULL OR rhmax_pct IS NULL OR dew_c IS NULL
 OR solar_mj_m2 IS NULL OR wind_ms IS NULL OR tmin_c>tmax_c OR rhmin_pct>rhmax_pct))
 OR (hours_in_span<24 AND coalesce(tmin_c,tmax_c,rhmin_pct,rhmax_pct,dew_c,solar_mj_m2,wind_ms) IS NOT NULL)) AS bad
 FROM daily GROUP BY station;
SELECT IF(count(*)=1077 AND sum(slots)=213529709 AND sum(dates)=8898006 AND sum(complete_dates)=8895961 AND sum(leap_dates)=6178 AND sum(bad)=0 AND bool_and(slots=span_hours
 AND a=first_local::DATE AND b=last_local::DATE AND dates=b-a+1),'ok',error('stored dates')) FROM calendar JOIN stations USING(station);
COPY (SELECT station,cohort,state,first_local,last_local,air_model,wind_model,solar_model,
 dates,complete_dates,leap_dates,audit.* EXCLUDE(station,invalid,breaks)
 FROM audit JOIN stations USING(station) JOIN calendar USING(station) ORDER BY station)
 TO '../artifacts/coverage.csv' (HEADER);
COPY (SELECT coalesce(cohort,'total') AS cohort,count(*) AS stations,sum(hours) AS hours,
 sum(dates) AS dates,sum(complete_dates) AS complete_dates,sum(leap_dates) AS leap_dates,
 sum(temp_fills) AS temp_fills,sum(rh_fills) AS rh_fills,sum(dew_fills) AS dew_fills,
 sum(vector_fills) AS vector_fills,sum(solar_fills) AS solar_fills,sum(rh_supplement) AS rh_supplement,
 sum(dew_supplement) AS dew_supplement,sum(vector_supplement) AS vector_supplement,sum(solar_supplement) AS solar_supplement,
 sum(reviewed) AS reviewed,sum(pairs) AS pairs,sum(solar_readings) AS solar_readings,sum(calm) AS calm,
 sum(direction_fallback) AS direction_fallback,sum(humidity_disagreement) AS humidity_disagreement
 FROM audit JOIN stations USING(station) JOIN calendar USING(station) GROUP BY ROLLUP(cohort) ORDER BY 1)
 TO '../artifacts/summary.csv' (HEADER);
COPY (SELECT solar_method,count(*) AS hours,count(DISTINCT station) AS stations FROM hourly GROUP BY ALL ORDER BY 1)
 TO '../artifacts/radiation.csv' (HEADER);
COPY (SELECT sum(temp_review) AS temp_review,sum(rh_review) AS rh_review,sum(dew_review) AS dew_review,
 sum(solar_review) AS solar_review,sum(humidity_unanchored) AS humidity_unanchored,sum(zero_rh) AS zero_rh,
 sum(humidity_disagreement) AS humidity_disagreement FROM audit) TO '../artifacts/review.csv' (HEADER);
SELECT IF(count(*)=34 AND bool_and(review_mask&7=3 AND fill_mask&7=3 AND dew_c=obs_dew_c AND temp_c<35 AND temp_c>=dew_c),
 'ok',error('Temple sensor review')) FROM hourly WHERE station='USW00093984'
 AND utc_start>=timestamp '2012-07-12 05:00' AND utc_start<timestamp '2012-07-13 15:00';
