.bail on
-- Check the Rust replay against the previously published national QC panels,
-- using an independent SQL transformation for local dates.
SET VARIABLE files=(SELECT list('screen/'||station||'/panels.parquet' ORDER BY station) FROM stations);
CREATE TEMP TABLE by_day AS
 WITH x AS (
 SELECT split_part(filename,'/',-2) station,element,
 a+generate_subscripts(vals,1)-1 AS hr,unnest(vals) AS v
 FROM read_parquet(getvariable('files'),filename=true) WHERE element IN ('precipitation','relative_humidity')),
 local_hours AS (
 SELECT station,element,TIMESTAMP '1980-01-01'+(hr+offset_hours)*INTERVAL 1 HOUR AS stamp,v
 FROM x JOIN stations USING(station) WHERE stamp BETWEEN first_local AND last_local)
 SELECT station,stamp::DATE AS local_date,
 count(v) FILTER(element='relative_humidity') AS rh,
 min(v) FILTER(element='relative_humidity') AS low,
 max(v) FILTER(element='relative_humidity') AS high,
 count(v) FILTER(element='precipitation') AS p,
 sum(v) FILTER(element='precipitation') AS rain
 FROM local_hours GROUP BY station,stamp::DATE;
SELECT if(count(*)=479732 AND countif(rh IS DISTINCT FROM bit_count(rh_mask)
 OR p IS DISTINCT FROM bit_count(p_mask) OR rhmin_pct IS DISTINCT FROM if(rh=24,low,NULL)
 OR rhmax_pct IS DISTINCT FROM if(rh=24,high,NULL) OR (precip_mm IS NULL)<>(p<24)
 OR abs(precip_mm-rain)>1e-9)=0,'pass',error('panel cross-check')) AS replay
 FROM daily FULL JOIN by_day USING(station,local_date);
SELECT if(count(*)=600 AND countif(abs(a-rhmin_pct)>1e-10 OR abs(b-rhmax_pct)>1e-10
 OR abs(sa-sd_rhmin_pct)>1e-9 OR abs(sb-sd_rhmax_pct)>1e-9 OR days<>n)=0,
 'pass',error('monthly humidity')) AS humidity
 FROM (SELECT station,month(local_date) AS month,count(*) AS n,avg(low) a,avg(high) b,
 sqrt(avg(low*low)-avg(low)^2) sa,sqrt(avg(high*high)-avg(high)^2) sb
 FROM by_day WHERE rh=24 GROUP BY station,month(local_date)) JOIN humidity_monthly USING(station,month);
COPY (
 WITH years AS (SELECT station,countif(rh_days=calendar_days) AS complete_rh_years,
 countif(p_days=calendar_days) AS complete_p_years FROM year_support GROUP BY station),
 months AS (SELECT station,sum(rh_days) AS rh_days,sum(t_days) AS t_days,sum(p_days) AS p_days,
 sum(dew_days) AS dew_days,count(complete_max_mm) AS complete_p_months,
 countif(rh_days=calendar_days) AS complete_rh_months FROM month_support GROUP BY station),
 winds AS (SELECT station,sum(matched) AS matched_wind,sum(calm) AS calm_hours FROM wind_support GROUP BY station),
 sparse AS (SELECT station,min(n) AS least_sector_hours,countif(n<30) AS sparse_sectors FROM wind_sectors GROUP BY station)
 SELECT station,first_local,last_local,whole_years_in_span,months.* EXCLUDE(station),years.* EXCLUDE(station),
 direction_screen,matched_wind,calm_hours,least_sector_hours,sparse_sectors
 FROM stations JOIN years USING(station) JOIN months USING(station) JOIN winds USING(station) JOIN sparse USING(station)
 ORDER BY station) TO 'coverage.csv' (HEADER);
COPY (SELECT disposition,count(*) AS slots,count(estimate) AS populated FROM details GROUP BY disposition ORDER BY disposition)
 TO 'dispositions.csv' (HEADER);
