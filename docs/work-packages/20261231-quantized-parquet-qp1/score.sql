.bail on
SET threads=1;
CREATE TEMP TABLE native AS FROM 'pinned.csv';
CREATE TEMP VIEW roster AS
 SELECT key AS site,hours,years,('0x'||substr(sha256(key),1,2))::INTEGER%5=0 AS reserved FROM read_json('catalog.json');
CREATE TEMP TABLE selected AS
 SELECT 'development' phase,* FROM 'dev/files.csv' WHERE arm=trim((SELECT rtrim(content,chr(10)) FROM read_text('choice.txt')))
 UNION ALL SELECT 'confirmation',* FROM 'confirm/files.csv';
CREATE TEMP TABLE errors AS
 SELECT 'development' phase,* FROM 'dev/scores.csv' WHERE arm=trim((SELECT rtrim(content,chr(10)) FROM read_text('choice.txt')))
 UNION ALL SELECT 'confirmation',* FROM 'confirm/scores.csv';
SELECT if(count(*)=1729 AND count(DISTINCT site)=1729 AND countif(
 selected.site IS NULL OR roster.site IS NULL OR (phase='confirmation')<>reserved
 OR arm<>trim((SELECT rtrim(content,chr(10)) FROM read_text('choice.txt'))) OR selected.years<>roster.years
 OR greatest(rain_closure,solar_closure)>1e-9)=0 AND sum(days)=13560476,
 'pass',error('split, coverage or closure')) AS sites FROM selected FULL JOIN roster USING(site);
SELECT if(count(*)=12103 AND count(DISTINCT (site,channel))=12103 AND countif(
 errors.site IS NULL OR roster.site IS NULL OR (phase='confirmation')<>reserved OR
 arm<>trim((SELECT rtrim(content,chr(10)) FROM read_text('choice.txt'))) OR
 (channel<>'wind_deg' AND n<>hours) OR max_abs>CASE channel WHEN 'temp_c' THEN .1
 WHEN 'dew_c' THEN .1 WHEN 'rh_pct' THEN .2 WHEN 'precip_mm' THEN .05 WHEN 'wind_ms' THEN .1
 WHEN 'solar_j_m2' THEN 18000 WHEN 'wind_deg' THEN .704 ELSE -1 END)=0,'pass',error('channels')) AS budgets
 FROM errors FULL JOIN roster USING(site);
WITH src AS (SELECT network,sum(n) FILTER(channel='temp_c') hours_total,
 sum(n) FILTER(channel='wind_deg') bearings,sum(raw_n) FILTER(channel='temp_c') raw_t,
 sum(raw_n) FILTER(channel='rh_pct') raw_rh,sum(raw_n) FILTER(channel='dew_c') raw_dew,
 sum(raw_n) FILTER(channel='precip_mm') raw_rain,sum(raw_n) FILTER(channel='solar_j_m2') raw_solar,
 sum(raw_n) FILTER(channel='wind_ms') raw_speed,sum(raw_n) FILTER(channel='wind_deg') raw_direction FROM errors GROUP BY network)
SELECT if(count(*)=2,'pass',error('availability')) AS source_reports FROM src JOIN native
 USING(network,hours_total,raw_t,raw_rh,raw_dew,raw_rain,raw_solar,raw_speed,raw_direction) WHERE bearings=hours_total-no_direction;
CREATE TEMP TABLE costs AS
 SELECT coalesce(phase,'both') phase,coalesce(network,'both') network,count(*) sites,
 sum(years) station_years,sum(days) station_days,sum(bytes) file_bytes,sum(compressed_overrides) exception_column_bytes,
 sum(raw_overrides) exception_payload_bytes,sum(any_exact) exception_days,
 sum(thermo_days) thermo_days,sum(rain_days) rain_days,sum(speed_days) speed_days,sum(solar_days) solar_days
 FROM selected GROUP BY CUBE(phase,network);
COPY (FROM costs ORDER BY 1,2) TO 'costs.csv' (HEADER);
COPY (SELECT c.network,c.file_bytes AS qp1_bytes,b.file_bytes AS qp0_fixed_bytes,e.file_bytes AS exact_bytes,
 c.file_bytes-b.file_bytes AS overhead,round(e.file_bytes/c.file_bytes,5) AS exact_ratio
 FROM costs c JOIN 'prior_sizes.csv' b ON if(c.network='both','All',c.network)=b.network
 JOIN 'prior_sizes.csv' e ON b.network=e.network WHERE c.phase='both' AND b.layout='fixed' AND e.layout='exact'
 ORDER BY c.network) TO 'comparison.csv' (HEADER);
COPY (SELECT coalesce(phase,'both') phase,coalesce(network,'both') network,sum(near_n) near_zero,
 max(near_max) max_near_error,sum(zero_n) zeros,sum(conflict_hours) source_excess_hours,
 sum(conflict_days) source_excess_days,sum(wet_n) wet_hours,sum(tied) tied_wet_days,
 sum(changed_peak) pre_peak_set_changes,sum(new_ties) pre_new_ties,sum(lost_ties) pre_lost_ties,
 max(rain_before) pre_rain_max,max(solar_before) pre_solar_max,max(rain_closure) rain_closure,
 max(solar_closure) solar_closure FROM selected GROUP BY CUBE(phase,network) ORDER BY 1,2)
 TO 'invariants.csv' (HEADER);
COPY (SELECT coalesce(phase,'both') phase,coalesce(network,'both') network,channel,
 sum(n) valid_hours,sum(raw_n) raw_hours,sum(over_budget) pre_over_budget,sum(overrides) override_days,
 sum(abs_sum)/sum(n) mae,max(max_abs) max_error,if(channel='precip_mm',sum(abs_sum)/sum(wet_n),NULL) wet_mae
 FROM errors JOIN selected USING(phase,network,site,arm) GROUP BY channel,CUBE(phase,network) ORDER BY 1,2,3)
 TO 'errors.csv' (HEADER);
