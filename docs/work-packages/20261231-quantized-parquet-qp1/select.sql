.bail on
SET threads=1;
CREATE TEMP VIEW roster AS
 SELECT key AS site,hours,years,('0x'||substr(sha256(key),1,2))::INTEGER%5=0 AS reserved
 FROM read_json('catalog.json');
CREATE TEMP TABLE dev AS FROM 'dev/files.csv';
CREATE TEMP TABLE accuracy AS FROM 'dev/scores.csv';
SELECT if(count(*)=0,'pass',error('development split')) split_check FROM (
 SELECT site,arm,years FROM roster CROSS JOIN
 (VALUES ('bounded-linear'),('bounded-root'),('depression-linear'),('depression-root')) t(arm) WHERE NOT reserved
 ) expected FULL JOIN dev USING(site,arm,years) WHERE dev.site IS NULL OR expected.site IS NULL;
SELECT if(count(*)=count(DISTINCT (site,arm)) AND countif(rain_closure>1e-9 OR solar_closure>1e-9)=0,
 'pass',error('totals')) closure FROM dev;
SELECT if(count(*)=7*(SELECT count(*) FROM dev) AND count(DISTINCT (site,arm,channel))=count(*)
 AND countif(max_abs>CASE channel WHEN 'temp_c' THEN .1 WHEN 'dew_c' THEN .1 WHEN 'rh_pct' THEN .2
 WHEN 'precip_mm' THEN .05 WHEN 'wind_ms' THEN .1 WHEN 'solar_j_m2' THEN 18000 WHEN 'wind_deg' THEN .704 ELSE -1 END)=0,
 'pass',error('development errors')) budgets FROM accuracy;
CREATE TEMP TABLE ranked AS WITH totals AS (
 SELECT arm,count(*) stations,sum(days) AS dates,sum(bytes) AS file_bytes,
 sum(compressed_overrides) AS override_bytes,sum(any_exact) AS override_days,
 sum(thermo_days) AS thermo_days,sum(rain_days) AS rain_days,sum(solar_days) AS solar_days,
 sum(speed_days) AS speed_days, sum(changed_peak) pre_changed_peak,
 max(rain_before) pre_rain_max,max(solar_before) pre_solar_max FROM dev GROUP BY arm)
SELECT *,file_bytes*1000<=min(file_bytes) OVER ()*1005 AS eligible FROM totals;
COPY (FROM ranked ORDER BY file_bytes) TO 'development.csv' (HEADER);
COPY (SELECT arm FROM ranked WHERE eligible ORDER BY arm LIMIT 1) TO 'choice.txt' (FORMAT CSV, HEADER false);
COPY (SELECT arm,channel,sum(n) valid_hours,sum(over_budget) before_over_budget,
 sum(abs_sum)/sum(n) AS mae,max(max_abs) AS max_error FROM accuracy GROUP BY 1,2 ORDER BY 1,2)
 TO 'dev_errors.csv' (HEADER);
