-- Pinned Q0 calendar and Q1 full-span channel inventory precede classification.
SET threads=2;
SELECT IF(sum(hours_total)=325427975 AND sum(stations)=1729
  AND sum(complete_days)=13558354 AND sum(leap_days)=9446,
  'pass',error('calendar')) AS axis
FROM read_csv_auto('source/artifacts/axis.csv');
SELECT IF(countif(local_date='2024-02-29' AND hours_in_span=24)=3
  AND countif(station='USW00014732' AND local_date='1996-04-26' AND hours_in_span=1)=1
  AND countif(station='USW00014732' AND local_date='2025-12-29' AND hours_in_span=15)=1
  AND countif(station='308:AZ:SNTL' AND local_date='1996-01-01' AND hours_in_span=24)=1
  AND countif(station='308:AZ:SNTL' AND local_date='2025-12-31' AND hours_in_span=24)=1,
  'pass',error('boundaries')) AS boundaries
FROM read_csv_auto('source/artifacts/boundaries.csv');

CREATE TEMP TABLE inventory AS
SELECT network,bit_value,sum(span_hours) AS hours,sum(raw_hours) AS raw,
       sum(unmarked_hours) AS unmarked,sum(filled_hours) AS filled,
       sum(outside_hours) AS supplemental,sum(reviewed_hours)::BIGINT AS reviewed
FROM 'source/raw/q1/channels.parquet' GROUP BY 1,2;
COPY (FROM inventory ORDER BY 1,2) TO 'channel_totals.csv' (HEADER);
SELECT IF(count(*)=12 AND bool_and(hours=hours_total AND hours=unmarked+filled+supplemental)
  AND bool_and(filled=CASE bit_value WHEN 1 THEN t_fills WHEN 2 THEN rh_fills
   WHEN 4 THEN dew_fills WHEN 8 THEN rain_fills WHEN 16 THEN wind_fills WHEN 32 THEN solar_fills END)
  AND bool_and(supplemental=CASE bit_value WHEN 2 THEN rh_outside WHEN 4 THEN dew_outside
   WHEN 16 THEN wind_outside WHEN 32 THEN solar_outside ELSE 0 END),
  'pass',error('hour partitions')) AS partitions
FROM inventory JOIN read_csv_auto('source/artifacts/axis.csv') USING(network);

CREATE TEMP VIEW evidence AS FROM 'source/raw/q1/evidence.parquet';
CREATE TEMP VIEW links AS FROM 'source/raw/q2/links.parquet';
CREATE TEMP TABLE receipts AS FROM read_json_auto('source/raw/q2/receipts.json');
SELECT IF((SELECT count(*) FROM evidence)=435708 AND (SELECT count(*) FROM links)=435708
  AND count(*)=435708 AND count(DISTINCT (network,station,month,parameter))=435708
  AND count(DISTINCT (network,station,month))=20748 AND count(DISTINCT parameter)=21
  AND bool_and(release_id='ghcn-v4-snotel-v3' AND month BETWEEN 1 AND 12)
  AND bool_and(eligible_hours=eligible_days*24 AND eligible_hours=unmarked_hours+filled_hours+outside_hours)
  AND countif(control_grades IS NOT NULL AND list_sum(control_grades)<>eligible_days)=0
  AND countif((estimate IS NULL)<>(unavailable IS NOT NULL) OR sample_n=0 AND estimate IS NOT NULL)=0,
  'pass',error('cell inventory')) AS cells
FROM evidence JOIN links USING(network,station,month,parameter);

-- Classify the actual error target. Fail if any new receipt needs review.
CREATE TEMP TABLE refs AS SELECT network,unnest(receipt_ids) AS id FROM links;
SELECT IF((SELECT count(*) FROM refs)=290930 AND count(*)=24 AND count(DISTINCT id)=24
  AND NOT EXISTS (FROM refs ANTI JOIN receipts USING(network,id))
  AND NOT EXISTS (FROM receipts ANTI JOIN refs USING(network,id)),
  'pass',error('receipt references')) AS scope
FROM receipts;
COPY (
  SELECT network,id,variable,metric,unit,
    CASE metric WHEN 'Pooled 24-hour energy MAE' THEN '24-hour energy'
                WHEN 'Station-average daily MAE' THEN 'daily'
                WHEN 'Pooled daily MAE' THEN 'daily'
                WHEN 'Station-average hourly MAE' THEN 'hourly'
                ELSE error('unaudited metric') END AS target,
    sample,uses
  FROM receipts JOIN (SELECT network,id,count(*) AS uses FROM refs GROUP BY 1,2) USING(network,id)
  ORDER BY 1,2
) TO 'scope.csv' (HEADER);

-- Daily controls can overlap the unmarked days. Use the larger count.
-- The array slots in DuckDB are 1=absent/rejected, 2=estimated,
-- 3=corrected and 4=verified. Q1 never supplies GHCN control grades.
CREATE TEMP TABLE inputs AS
WITH base AS (
 SELECT network,station,month,parameter,status,family,sample_n,contributing_years,
        wet_peak_months,local_readings_in_span,reviewed_hours,unavailable,
        CASE family WHEN 'solar' THEN daylight_hours WHEN 'wind' THEN eligible_hours
          WHEN 'peak' THEN wet_peak_months ELSE eligible_days END AS source_n,
        CASE family WHEN 'solar' THEN daylight_unmarked WHEN 'wind' THEN unmarked_hours
          WHEN 'peak' THEN unmarked_wet_peaks ELSE unchanged_days END AS unmarked_n,
        IF(family IN ('air','rain','wet'),control_grades,NULL) AS grades,
        CASE WHEN family='peak' THEN 10 WHEN parameter='wet_skew' THEN 100
          WHEN family IN ('wet','prev_wet','prev_dry') THEN 50 ELSE 200 END AS required_n
 FROM evidence JOIN links USING(network,station,month,parameter)
)
SELECT *,
       greatest(unmarked_n,grades[2]+grades[3]+grades[4]) AS supported_n,
       greatest(unmarked_n,grades[3]+grades[4]) AS no_estimates_n
FROM base;
SELECT IF(countif(source_n IS NULL OR unmarked_n IS NULL OR unmarked_n<0
  OR unmarked_n>no_estimates_n OR no_estimates_n>supported_n OR supported_n>source_n)=0,
  'pass',error('incompatible support counts')) AS support
FROM inputs;

-- Scale all count cutoffs in units of years. Products stay in integer space.
CREATE MACRO sufficient(r,years) AS (
  r.contributing_years>=years AND 10*r.sample_n>=r.required_n*years
  AND (r.family<>'peak' OR r.wet_peak_months>=years)
);
CREATE MACRO meets(r,years,numerator,pct) AS (
  r.unavailable IS NULL AND sufficient(r,years) AND r.source_n>0
  AND numerator*100>=pct*r.source_n
);
-- Probe the inclusive cutoff, year and sample shortfalls, a missing estimate,
-- a dry peak denominator, and peak months with insufficient wet events.
SELECT IF(bool_and(meets(r,10,n,90)=expected),'pass',error('cutoff fixture')) AS probe
FROM (VALUES
 ('air',10,200,200,NULL,180,200,NULL,true),
 ('air',10,200,200,NULL,179,200,NULL,false),
 ('air',9,200,200,NULL,180,200,NULL,false),
 ('air',10,199,200,NULL,180,199,NULL,false),
 ('wet',10,100,100,NULL,100,100,'undefined_statistic',false),
 ('peak',10,10,10,0,0,0,NULL,false),
 ('peak',10,10,10,9,9,9,NULL,false),
 ('peak',10,10,10,10,9,10,NULL,true)
) r(family,contributing_years,sample_n,required_n,wet_peak_months,n,source_n,unavailable,expected);
CREATE TEMP TABLE trials AS
SELECT *,meets(r,10,supported_n,90) AS central,
  meets(r,5,supported_n,80) AS relaxed,meets(r,20,supported_n,95) AS strict,
  meets(r,5,supported_n,90) AS small_sample,meets(r,20,supported_n,90) AS large_sample,
  meets(r,10,supported_n,80) AS share80,meets(r,10,supported_n,95) AS share95,
  meets(r,10,unmarked_n,90) AS no_controls,meets(r,10,no_estimates_n,90) AS no_estimated_controls
FROM inputs r;
SELECT IF(countif(central IS NULL OR relaxed IS NULL OR strict IS NULL
  OR strict AND NOT (large_sample AND share95)
  OR (large_sample OR share95 OR no_estimated_controls) AND NOT central
  OR no_controls AND NOT no_estimated_controls
  OR central AND NOT (small_sample AND share80)
  OR (small_sample OR share80) AND NOT relaxed
  OR relaxed AND (unavailable IS NOT NULL OR contributing_years<5 OR source_n=0))=0,
  'pass',error('support nesting or unavailable')) AS thresholds
FROM trials;
COPY (
 SELECT network,coalesce(parameter,'ALL') AS parameter,count(*) AS cells,
   count(*) FILTER (unavailable='no_eligible_sample') AS no_sample,
   count(*) FILTER (unavailable='undefined_statistic') AS undefined,
   countif(unavailable IS NULL AND source_n=0) AS zero_source_denominator,
   countif(relaxed) AS relaxed,countif(central) AS central,countif(strict) AS strict,
   countif(small_sample) AS small_sample,countif(large_sample) AS large_sample,
   countif(share80) AS share80,countif(share95) AS share95,
   countif(no_estimated_controls) AS no_estimated_controls,countif(no_controls) AS no_controls
 FROM trials GROUP BY GROUPING SETS ((network),(network,parameter)) ORDER BY 1,2
) TO 'sensitivity.csv' (HEADER);
COPY (
 SELECT network,coalesce(parameter,'ALL') AS parameter,
   coalesce(unavailable,IF(central,'met','missed')) AS support_class,
   count(*) AS cells,countif(status='linked') AS linked,countif(status='partial') AS partial,
   countif(status='unavailable') AS no_link,countif(status='observed') AS observed,
   countif(reviewed_hours>0) AS review_overlap,countif(NOT local_readings_in_span) AS no_local_history
 FROM trials GROUP BY GROUPING SETS ((network,support_class),(network,parameter,support_class))
 ORDER BY 1,2,3
) TO 'distribution.csv' (HEADER);
COPY (
 SELECT network,station,month,parameter,sample_n,contributing_years,
   unmarked_n,grades AS applicable_control_grades,supported_n,source_n,
   local_readings_in_span,reviewed_hours,status,
   coalesce(unavailable,IF(central,'met','missed')) AS support_class
 FROM trials WHERE (station='USW00093205' AND month=7 AND parameter IN ('wet_mm','wet_after_wet'))
   OR (station IN ('2170:NV:SNTL','308:AZ:SNTL','USW00014732','USW00023234') AND month=7
       AND parameter IN ('daily_precip_mm','mx1_mm_h','tmax_c','solar_mj_m2'))
   OR (station='727:MT:SNTL' AND month=10 AND parameter='wind_ms')
   OR (station='734:WA:SNTL' AND month=12 AND parameter='daily_precip_mm')
 ORDER BY 1,2,3,4
) TO 'examples.csv' (HEADER);
