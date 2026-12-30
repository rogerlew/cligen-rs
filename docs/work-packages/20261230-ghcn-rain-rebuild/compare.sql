-- Run in raw/ against the read-only v4 file. The v3 file remains immutable.
.bail on
SET threads=6;
SET memory_limit='6GB';
ATTACH 'baseline/output/climate.duckdb' AS v3 (READ_ONLY);
SELECT IF(count(*)=1077 AND bool_and(a.first_local=b.first_local AND a.last_local=b.last_local
 AND a.span_hours=b.span_hours AND a.offset_hours=b.offset_hours AND a.whole_years_in_span=b.whole_years_in_span
 AND a.joint_observed_hours=b.joint_observed_hours),'ok',error('station change')) AS endpoints
 FROM stations a JOIN v3.stations b USING(station);
-- Both files are physically ordered. Verify the keys in the same pass.
SET threads=1;
CREATE TEMP TABLE delta AS SELECT a.station,count(*) AS samples,
 countif(a.station IS DISTINCT FROM b.station OR a.utc_start IS DISTINCT FROM b.utc_start
 OR a.local_date IS DISTINCT FROM b.local_date
 OR a.temp_c IS DISTINCT FROM b.temp_c OR a.dew_c IS DISTINCT FROM b.dew_c OR a.rh_pct IS DISTINCT FROM b.rh_pct
 OR a.solar_j_m2 IS DISTINCT FROM b.solar_j_m2 OR a.wind_ms IS DISTINCT FROM b.wind_ms OR a.wind_deg IS DISTINCT FROM b.wind_deg
 OR a.obs_precip_mm IS DISTINCT FROM b.obs_precip_mm OR a.obs_temp_c IS DISTINCT FROM b.obs_temp_c
 OR a.obs_rh_pct IS DISTINCT FROM b.obs_rh_pct OR a.obs_dew_c IS DISTINCT FROM b.obs_dew_c
 OR a.obs_solar_j_m2 IS DISTINCT FROM b.obs_solar_j_m2 OR a.obs_wind_ms IS DISTINCT FROM b.obs_wind_ms
 OR a.obs_wind_deg IS DISTINCT FROM b.obs_wind_deg OR (a.fill_mask&247)<>(b.fill_mask&247)
 OR (a.review_mask&247)<>(b.review_mask&247) OR a.outside_mask<>b.outside_mask
 OR (a.rain_ingest=0 AND b.rain_gap=0 AND a.precip_mm<>b.precip_mm)
 OR (b.review_mask&8<>0 AND a.rain_ingest<>7)) AS mismatches,
 countif(a.rain_ingest IN (1,2)) AS recovered,countif(a.rain_ingest=3) AS revised,
 countif(a.rain_ingest BETWEEN 4 AND 6) AS outages,
 countif(a.rain_gap>0) AS estimated,countif(b.rain_gap>0) AS old_estimated,
 countif(abs(a.precip_mm-b.precip_mm)>1e-7) AS rain_changed,
 round(sum(b.precip_mm),2) prior_total_mm,round(sum(a.precip_mm),2) revised_total_mm
 FROM hourly a POSITIONAL JOIN v3.hourly b GROUP BY a.station;
SELECT IF(count(*)=1077 AND sum(samples)=213529709 AND sum(mismatches)=0
 AND bool_and(estimated=old_estimated-recovered+outages),'ok',error('hourly mismatch')) AS comparison FROM delta;
COPY (FROM delta ORDER BY station) TO '../artifacts/changes.csv' (HEADER);
SET threads=6;
COPY (SELECT station,month,round(b.mx1_mm_h,4) AS old_mx1,round(a.mx1_mm_h,4) AS rebuilt_mx1,
 round(b.mx30_mm_h,4) AS old_mx30,round(a.mx30_mm_h,4) AS rebuilt_mx30,
 round(b.daily_precip_mm,4) AS old_daily_mm,round(a.daily_precip_mm,4) AS rebuilt_daily_mm,
 b.wet_days AS old_wet_days,a.wet_days AS rebuilt_wet_days
 FROM monthly a JOIN v3.monthly b USING(station,month)
 ORDER BY abs(a.mx30_mm_h-b.mx30_mm_h) DESC,station,month LIMIT 50)
 TO '../artifacts/largest-changes.csv' (HEADER);
COPY (SELECT count(*) AS profiles,countif(abs(a.mx1_mm_h-b.mx1_mm_h)>1e-7) AS changed_mx1,
 countif(abs(a.mx30_mm_h-b.mx30_mm_h)>1e-7) AS changed_mx30,
 round(median(abs(a.mx30_mm_h-b.mx30_mm_h)),5) median_abs_change_mx30,
 round(avg(b.daily_precip_mm),5) prior_mean_mm,round(avg(a.daily_precip_mm),5) rebuilt_mean_mm,
 sum(b.wet_days) prior_wet_days,sum(a.wet_days) rebuilt_wet_days
 FROM monthly a JOIN v3.monthly b USING(station,month)) TO '../artifacts/profiles.csv' (HEADER);
