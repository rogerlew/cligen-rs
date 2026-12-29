.bail on
SET threads=8;
COPY (WITH splits AS (SELECT field,count(DISTINCT id) FILTER(eligible) AS retained_split
 FROM segments GROUP BY field)
 SELECT field,slot_hours,countif(valid>0) AS measured,countif(eligible) AS retained,retained_split,
 countif(valid>0 AND short_record) AS short,countif(sparse) AS sparse,countif(extended_gap) AS over_90d,
 countif(long_burden) AS over_budget,sum(valid) AS accepted_h,sum(missing) AS missing_h,
 sum(valid) FILTER(eligible) AS retained_h,sum(missing) FILTER(eligible) AS retained_missing_h
 FROM quality LEFT JOIN splits USING(field) GROUP BY 1,2,5 ORDER BY 1)
 TO 'reports/screening.csv' (HEADER);
COPY (SELECT field,eligible,duration,sum(events) AS events,sum(missing_h) AS missing_h,
 max(g.longest) AS longest FROM gap_summary g JOIN quality USING(id,field)
 GROUP BY 1,2,3 ORDER BY 1,2,3) TO 'reports/durations.csv' (HEADER);
COPY (SELECT field,month(month_start) AS month_number,sum(exposure_h) AS exposure_h,
 sum(missing_h) AS missing_h,sum(off_schedule_missing_h) AS off_schedule_missing_h FROM monthly
 JOIN quality USING(id,field) WHERE eligible GROUP BY 1,2 ORDER BY 1,2) TO 'reports/seasonal.csv' (HEADER);
COPY (SELECT field,yr,count(*) AS stations,sum(exposure_h) AS exposure_h,sum(accepted_h) AS accepted_h,
 sum(missing_h) AS missing_h,sum(off_schedule_missing_h) AS off_schedule_missing_h
 FROM annual WHERE field IN ('temp','gauge','joint','rain_day','humidity','wind_speed','solar')
 GROUP BY 1,2 ORDER BY 1,2) TO 'reports/annual.csv' (HEADER);
COPY (SELECT field,period_h,count(*) AS active_months,sum(missing_h) AS missing_h,
 sum(off_schedule_missing_h) AS off_schedule_missing_h FROM monthly
 WHERE field IN ('temp','gauge','joint','humidity','wind_speed') GROUP BY 1,2 ORDER BY 1,2)
 TO 'reports/cadence.csv' (HEADER);
COPY (SELECT duration,alternate,sum(missing_slots) AS missing_slots,sum(covered_slots) AS covered_slots
 FROM alternates GROUP BY 1,2 ORDER BY 1,2) TO 'reports/alternates.csv' (HEADER);
COPY (SELECT id,state,full_pair,full_triple,split_pair,split_triple,joint_full,era_candidate,
 era_first,era_last,era_accepted_h,round(era_coverage,6) AS era_coverage,era_longest
 FROM station_screen ORDER BY id) TO 'reports/stations.csv' (HEADER);
COPY (SELECT field,countif(accepted_h>0) AS reporting,countif(10*accepted_h>=9*window_h) AS over_90pct,
 sum(window_h) AS window_h,sum(outside_support_h) AS outside_support_h,sum(missing_h) AS missing_h,
 sum(accepted_h) AS accepted_h FROM era_availability GROUP BY 1 ORDER BY 1)
 TO 'reports/era-availability.csv' (HEADER);
COPY (SELECT pattern,temperature,gauge,rain_control,rain,sum(hours) AS missing_h FROM era_missing
 JOIN station_screen USING(id) WHERE era_candidate GROUP BY 1,2,3,4,5 ORDER BY 1,2,3,4,5)
 TO 'reports/era-breakdown.csv' (HEADER);
COPY (FROM era_gauge_flags ORDER BY qc) TO 'reports/era-gauge-flags.csv' (HEADER);
COPY (SELECT hours,count(*) AS events,count(DISTINCT id) AS stations,sum(hours) AS missing_h
 FROM gaps JOIN station_screen USING(id) WHERE field='hourly_era' AND era_candidate
 GROUP BY 1 ORDER BY 1) TO 'reports/era-widths.csv' (HEADER);
COPY (SELECT supplemental,duration,requested,returned_jobs,partials,readings,absent_elements FROM acquisition
 ORDER BY 1,2) TO 'reports/acquisition.csv' (HEADER);
