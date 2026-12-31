-- Sample support on the contributing dates, plus full-span availability.
SET threads=10;
SET memory_limit='8GB';
CREATE TEMP TABLE samples AS SELECT network,station,month,family,counts.*
 FROM read_json_auto('samples.ndjson');
CREATE TEMP TABLE span AS
 SELECT network,station,month(local_date) AS month,count(*) AS span_hours,
 count(obs_temp_c) AS t_raw,count(obs_rh_pct) AS rh_raw,count(obs_dew_c) AS dew_raw,
 count(obs_precip_mm) AS rain_raw,count(obs_wind_ms) AS wind_raw,count(obs_solar_j_m2) AS solar_raw,
 countif(wind_observed) AS vectors,countif(wind_ms=0) AS calm,
 countif(review_mask&1<>0) AS t_review,countif(review_mask&2<>0) AS rh_review,
 countif(review_mask&4<>0) AS dew_review,countif(review_mask&8<>0) AS rain_review,
 countif(review_mask&16<>0) AS wind_review,countif(review_mask&32<>0) AS solar_review,
 countif(review_mask<>0) AS reviewed
 FROM q0_hourly GROUP BY 1,2,3;
CREATE TEMP TABLE coverage AS
 SELECT network,station,m AS month,sum(span_hours)::BIGINT AS hours,sum(reviewed)::BIGINT AS reviewed,
 [sum(t_fills),sum(rh_fills),sum(dew_fills),sum(rain_fills),sum(wind_fills),sum(solar_fills)]::BIGINT[] AS filled,
 [0,sum(rh_outside),sum(dew_outside),0,sum(wind_outside),sum(solar_outside)]::BIGINT[] AS supplemental
 FROM 'q0/support.parquet' GROUP BY 1,2,3;
SELECT if(count(*)=20748 AND countif(c.hours<>s.span_hours OR c.reviewed<>s.reviewed)=0,
 'pass',error('full-span coverage mismatch')) AS coverage_check FROM coverage c JOIN span s USING(network,station,month);
CREATE TEMP TABLE channels AS
 WITH detail AS (SELECT network,station,month,span_hours,
 [t_raw,rh_raw,dew_raw,rain_raw,wind_raw,solar_raw] AS available,
 [t_review,rh_review,dew_review,rain_review,wind_review,solar_review] AS warnings,
 filled,supplemental,vectors,calm FROM span JOIN coverage USING(network,station,month))
 SELECT network,station,month,1<<(i-1)::INT AS bit_value,span_hours,available[i] AS raw_hours,
 span_hours-filled[i]-supplemental[i] AS unmarked_hours,filled[i] AS filled_hours,
 supplemental[i] AS outside_hours,warnings[i] AS reviewed_hours,
 if(i=5,vectors,NULL) AS vector_hours,if(i=5,calm,NULL) AS calm_hours,
 sum(available[i]) OVER(PARTITION BY network,station,i)::BIGINT AS record_raw_hours
 FROM detail CROSS JOIN range(1,7) idx(i);

-- Direct transitions depend on both raw dates, independently of assembled wet/dry membership.
CREATE TEMP TABLE previous AS
 WITH raw AS (SELECT 'GHCN' network,station,local_date,if(count(obs_precip_mm)=24,sum(obs_precip_mm)>0,NULL) AS wet
 FROM g.hourly GROUP BY 2,3
 UNION ALL SELECT 'SNOTEL',station,local_date,if(direct_hours=24,direct_mm>0,NULL) FROM s.porter_daily),
 linked AS (SELECT *,lag(wet) OVER(PARTITION BY network,station ORDER BY local_date) AS prior FROM raw)
 SELECT network,station,month(local_date) AS month,
 countif(wet IS NOT NULL AND prior) AS wet_before,countif(wet IS NOT NULL AND NOT prior) AS dry_before
 FROM linked GROUP BY 1,2,3;

CREATE TEMP TABLE quantities AS
 WITH climate AS (SELECT *,wet_days::DOUBLE/nullif(days,0) AS wet_frequency FROM 'q0/monthly.parquet'),
 raw AS (SELECT *,coalesce(wet_days,0)::DOUBLE/nullif(rain_days,0) AS wet_frequency FROM 'q0/observed_monthly.parquet'),
 estimates AS (FROM climate UNPIVOT INCLUDE NULLS (estimate FOR parameter IN
 (tmin_c,tmax_c,tmin_sd_c,tmax_sd_c,dew_c,rhmin_pct,rhmax_pct,rhmin_sd_pct,rhmax_sd_pct,
 solar_mj_m2,solar_sd_mj_m2,wind_ms,daily_precip_mm,wet_mm,wet_sd_mm,wet_skew,wet_after_wet,wet_after_dry,
 mx1_mm_h,mx30_mm_h,wet_frequency))),
 observed AS (FROM raw UNPIVOT INCLUDE NULLS (baseline FOR parameter IN
 (tmin_c,tmax_c,tmin_sd_c,tmax_sd_c,dew_c,rhmin_pct,rhmax_pct,rhmin_sd_pct,rhmax_sd_pct,
 daily_precip_mm,wet_mm,wet_sd_mm,wet_skew,wet_after_wet,wet_after_dry,mx30_mm_h,wet_frequency))),
 registry AS (SELECT key AS parameter,value->>0 AS units,(value->>2)::INT AS bit_value,value->>3 AS denominator
 FROM json_each((SELECT monthly FROM read_json_auto('q0/fields.json'))) WHERE json_array_length(value)=4
 UNION ALL SELECT 'wet_frequency','fraction',8,'days')
 SELECT e.network,e.station,e.month,e.parameter,units,estimate,bit_value,denominator,
 CASE denominator WHEN 'days' THEN e.days WHEN 'wet_days' THEN e.wet_days
 WHEN 'wet_antecedents' THEN e.wet_antecedents WHEN 'dry_antecedents' THEN e.dry_antecedents
 WHEN 'complete_months' THEN e.complete_months ELSE error('denominator') END AS sample_n,
 CASE WHEN denominator='wet_days' THEN 'wet' WHEN denominator='wet_antecedents' THEN 'prev_wet'
 WHEN denominator='dry_antecedents' THEN 'prev_dry' WHEN denominator='complete_months' THEN 'peak'
 ELSE CASE bit_value WHEN 1 THEN 'air' WHEN 2 THEN 'rh' WHEN 4 THEN 'dew' WHEN 8 THEN 'rain' WHEN 16 THEN 'wind' WHEN 32 THEN 'solar' END END AS family,
 baseline,
 CASE family WHEN 'air' THEN o.t_days WHEN 'rh' THEN o.rh_days WHEN 'dew' THEN o.dew_days
 WHEN 'rain' THEN o.rain_days WHEN 'wet' THEN coalesce(o.wet_days,0) WHEN 'prev_wet' THEN coalesce(wet_before,0)
 WHEN 'prev_dry' THEN coalesce(dry_before,0) WHEN 'peak' THEN o.complete_rain_months END::BIGINT AS baseline_n
 FROM estimates e JOIN registry USING(parameter) LEFT JOIN observed o USING(network,station,month,parameter)
 LEFT JOIN previous USING(network,station,month);

CREATE TEMP TABLE evidence AS
 SELECT 'ghcn-v4-snotel-v3' AS release_id,q.*,years AS contributing_years,dates AS eligible_days,
 hours AS eligible_hours,raw AS raw_hours,unmarked AS unmarked_hours,filled AS filled_hours,
 outside AS outside_hours,reviewed AS reviewed_hours,longest_fill AS longest_fill_hours,
 raw_days,unchanged_days,if(q.bit_value=8,wet_dates,NULL) AS wet_days,
 CASE WHEN sample_n=0 THEN 'no_eligible_sample' WHEN estimate IS NULL THEN 'undefined_statistic' END AS unavailable,
 CASE WHEN family IN ('wind','solar') OR parameter='mx1_mm_h' THEN 'no_archive_baseline'
 WHEN c.record_raw_hours=0 THEN 'no_local_readings'
 WHEN baseline_n=0 THEN 'no_complete_observed_sample'
 WHEN baseline IS NULL THEN 'undefined_statistic' END AS baseline_reason,
 c.record_raw_hours>0 AS local_readings_in_span,
 if(q.network='SNOTEL',estimated,NULL) AS agency_estimated_hours,
 if(q.network='SNOTEL',corrected,NULL) AS agency_corrected_hours,
 if(q.network='SNOTEL',verified,NULL) AS agency_verified_hours,
 if(q.bit_value IN (1,2,4),derived,NULL) AS companion_hours,
 CASE WHEN q.network='SNOTEL' THEN CASE WHEN starts_with(parameter,'tmin') THEN qmin
 WHEN starts_with(parameter,'tmax') THEN qmax WHEN q.bit_value=8 THEN qrain END END AS control_grades,
 if(q.network='SNOTEL' AND q.bit_value=8,rejected,NULL) AS rejected_days,
 if(q.network='SNOTEL' AND q.bit_value=8,adjusted,NULL) AS adjusted_hours,
 if(q.station='2170:NV:SNTL' AND q.bit_value=8,uniform_days,NULL) AS uniform_residual_days,
 if(family='wind' AND q.network='SNOTEL',bearing_grades,NULL) AS bearing_grades,
 if(family='wind',paired,NULL) AS vector_hours,if(family='wind',bearings,NULL) AS bearing_hours,
 if(family='wind',calm,NULL) AS calm_hours,
 if(family='solar',daylight,NULL) AS daylight_hours,if(family='solar',daylight_unmarked,NULL) AS daylight_unmarked,
 if(family='solar',daylight_filled,NULL) AS daylight_filled,if(family='solar',daylight_outside,NULL) AS daylight_outside,
 if(family='solar',solar_routes,NULL) AS solar_routes,
 if(family='peak',wet_peak_months,NULL) AS wet_peak_months,if(family='peak',unmarked_wet_peaks,NULL) AS unmarked_wet_peaks,
 CASE q.bit_value WHEN 1 THEN air_model WHEN 2 THEN moisture_model WHEN 4 THEN moisture_model
 WHEN 8 THEN rain_model WHEN 16 THEN wind_model WHEN 32 THEN solar_model END AS archive_method,
 if(parameter='mx30_mm_h',mx30_method,NULL) AS correction_method,
 if(parameter='mx30_mm_h',mx30_factor,NULL) AS correction_factor,
 i.eligible AS i7_months,i.p05_mm_h,i.median_mm_h,i.p95_mm_h
 FROM quantities q JOIN samples USING(network,station,month,family)
 JOIN channels c USING(network,station,month,bit_value)
 JOIN q0_stations USING(network,station)
 LEFT JOIN (SELECT 'GHCN' AS network,* FROM g.i7_monthly UNION ALL BY NAME SELECT 'SNOTEL' AS network,* FROM s.i7_monthly) i ON q.network=i.network AND q.parameter='mx30_mm_h' AND q.station=i.station AND q.month=i.month;
