.bail on
SET threads=8;
COPY (SELECT station,first_local,last_local,whole_years_in_span,span_hours,climate_class,fullhart_factor,
 air_model,moisture_model,rain_model,wind_model,solar_model FROM stations ORDER BY station) TO 'reports/coverage.csv' (HEADER);
COPY (SELECT if(local_date<date '2022-01-01','1996-2021','2022-2025') AS period,
 count(DISTINCT station) sites,count(*) AS hours,count(obs_temp_c) air,count(obs_rh_pct) rh,
 count(obs_dew_c) dew,count(obs_precip_mm) direct,count(obs_gauge_mm) gauge,count(obs_wind_ms) speed,
 count(obs_wind_deg) bearing,countif(solar_source='SRADV') sradv,countif(solar_source='SWINV') swinv,
 countif(air_method=5) s8_changes,countif(moisture_route=5) r5,countif(moisture_route IN (6,7)) r6,
 countif(rain_method=7) p7,countif(rain_method=8) p8,countif(rain_flags&1>0) gauge_timing,
 countif(rain_flags&2>0) bounded_hours,countif(speed_method=2) n2,countif(speed_method=4) n4,count(startup_prior) n7,
 countif(solar_method='L3') l3,countif(solar_method='L5') l5,countif(review_mask<>0) flagged,
 countif(wind_flags<>0) wind_reviews,countif(prolonged_zero) rh_zero_hours,countif(solar_flags<>0) solar_reviews
 FROM hourly GROUP BY 1 ORDER BY 1) TO 'reports/origins.csv' (HEADER);
COPY (SELECT count(*) dates,countif(hours_in_span=24) complete,countif(hours_in_span<24) partial_dates,
 countif(strftime(local_date,'%m-%d')='02-29') leap_dates,(SELECT count(*) FROM annual WHERE days=calendar_days) AS whole_years,
 (SELECT count(month_peak_mm) FROM support) AS complete_months,(SELECT count(*) FROM monthly) profiles,
 (SELECT count(mx30_mm_h) FROM monthly) with_mx30,(SELECT count(*) FROM wind_sectors) sectors FROM daily) TO 'reports/summary.csv' (HEADER);
COPY (SELECT station,count(*) dates,countif(reported_precip_mm IS NOT NULL) controls,
 countif(pulse_rejected) rejected,countif(abs(reported_precip_mm-precip_mm)>1e-7) disagreements,
 round(sum(reported_precip_mm),4) reported_mm,round(sum(precip_mm) FILTER(reported_precip_mm IS NOT NULL),4) series_mm,
 round(max(max_hour_mm),4) peak FROM daily_controls WHERE hours_in_span=24 GROUP BY 1 ORDER BY 1) TO 'reports/controls.csv' (HEADER);
COPY (SELECT station,count(*) n,bit_xor(hash(t,temp_c,rh_pct,dew_c,precip_mm,wind_ms,wind_deg,solar_j_m2,
 fill_mask,outside_mask,review_mask,rain_flags,thermo_flags,wind_flags,solar_flags)) AS signature
 FROM hourly GROUP BY 1 ORDER BY 1) TO 'reports/hourly.csv' (HEADER);
