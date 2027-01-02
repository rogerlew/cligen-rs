CREATE TEMP TABLE result AS FROM 'out/evidence.parquet';
SELECT if(count(*)=435708 AND count(DISTINCT (network,station,month,parameter))=435708
 AND count(DISTINCT parameter)=21 AND count(*) FILTER(WHERE
 (baseline_reason IS NULL)<>(baseline IS NOT NULL) OR (unavailable IS NULL)<>(estimate IS NOT NULL)
 OR (baseline IS NOT NULL AND (baseline_n IS NULL OR baseline_n=0 OR NOT isfinite(baseline)))
 OR (estimate IS NOT NULL AND (sample_n=0 OR NOT isfinite(estimate)))
 OR (sample_n=0 AND estimate IS NOT NULL)
 OR (family<>'peak' AND sample_n<>eligible_days) OR (family='peak' AND sample_n<>contributing_years)
 OR eligible_days*24<>eligible_hours OR unmarked_hours+outside_hours+filled_hours<>eligible_hours
 OR raw_hours>eligible_hours OR reviewed_hours>eligible_hours OR longest_fill_hours>filled_hours
 OR (network='SNOTEL' AND raw_hours<>agency_verified_hours+agency_corrected_hours+agency_estimated_hours)
 OR (network='GHCN' AND (agency_verified_hours IS NOT NULL OR control_grades IS NOT NULL))
 OR (family IN ('rain','air','rh','dew') AND raw_days IS DISTINCT FROM baseline_n)
 OR list_sum(control_grades)<>eligible_days OR list_sum(solar_routes)<>eligible_hours
 OR daylight_hours<>daylight_unmarked+daylight_filled+daylight_outside
 OR unmarked_wet_peaks>wet_peak_months OR wet_peak_months>sample_n AND family='peak'
 OR bearing_hours<>bearing_grades[2]+bearing_grades[3]+bearing_grades[4]
 OR vector_hours<>unmarked_hours OR companion_hours>filled_hours+outside_hours)=0,
 'pass',error('Q1 value or mask accounting')) AS identities FROM result;

SELECT if(count(*)=124488 AND sum(span_hours)=325427975*6 AND
 countif(unmarked_hours<>span_hours-filled_hours-outside_hours OR unmarked_hours<0 OR raw_hours>span_hours)=0,
 'pass',error('Q1 full spans')) AS spans FROM 'out/channels.parquet';

-- Check all six variables on complete dates, independently of the Rust scan.
WITH summary AS (SELECT network,station,month(local_date) AS month,count(*) n,
 [sum(t_fills),sum(rh_fills),sum(dew_fills),sum(rain_fills),sum(wind_fills),sum(solar_fills)] AS fills,
 [0,sum(rh_outside),sum(dew_outside),0,sum(wind_outside),sum(solar_outside)] AS ext
 FROM q0_daily WHERE hours_in_span=24 GROUP BY 1,2,3)
SELECT if(count(*)=124488 AND countif(eligible_days<>n OR filled_hours<>fills[1+log2(bit_value)::INT]
 OR outside_hours<>ext[1+log2(bit_value)::INT])=0,'pass',error('daily mask parity')) AS full_days
 FROM result JOIN summary USING(network,station,month)
 WHERE parameter IN ('tmin_c','rhmin_pct','dew_c','daily_precip_mm','wind_ms','solar_mj_m2');

SELECT if(count(*)=352716 AND sum(samples)=325427975 AND sum(observed_hours)=
 (SELECT sum(vector_hours) FROM channels WHERE bit_value=16),
 'pass',error('sector samples')) AS sectors FROM 'out/wind_sectors.parquet';

SELECT if(sum(eligible_days)=4662393 AND sum(eligible_days-control_grades[1])=4657480
 AND sum(rejected_days)=1 AND sum(uniform_residual_days)=110 AND sum(adjusted_hours)=8084
 AND sum(raw_hours) FILTER(station='2170:NV:SNTL')=85270
 AND sum(unmarked_hours) FILTER(station='2170:NV:SNTL')=77186,
 'pass',error('control lineage')) AS snotel FROM result WHERE parameter='daily_precip_mm' AND network='SNOTEL';

SELECT if(countif(correction_method='I7')=1896 AND count(i7_months)=951 AND
 countif(correction_method='Fullhart')=18852 AND sum(sample_n)=443957,
 'pass',error('peak lineage')) AS peaks FROM result WHERE parameter='mx30_mm_h';

SELECT if(count(*)=41496 AND countif(abs(wet_days/nullif(eligible_days,0)-estimate)>1e-12)=0,
 'pass',error('transition support')) AS transitions FROM result WHERE family IN ('prev_wet','prev_dry');
SELECT if(count(*)=20748 AND sum(eligible_days)=13558354 AND countif(baseline_n=0 AND baseline IS NULL)>0 AND
 countif(baseline_n=0 AND baseline IS NOT NULL)=0,'pass',error('undefined observed rates')) AS missing
 FROM result WHERE parameter='wet_frequency';
