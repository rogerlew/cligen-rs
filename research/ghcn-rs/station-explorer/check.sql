SELECT if(count(*)=1729 AND countif(network='GHCN')=1077 AND count(DISTINCT (network,station))=1729
 AND countif(station IS NULL OR name IS NULL OR trim(name)='' OR state IS NULL
 OR latitude IS NULL OR longitude IS NULL OR NOT isfinite(elevation_m) OR elevation_m IS NULL
 OR latitude NOT BETWEEN -90 AND 90 OR longitude NOT BETWEEN -180 AND 180
 OR first_local<timestamp '1996-01-01' OR last_local>=timestamp '2026-01-01'
 OR first_local<>date_trunc('hour',first_local) OR last_local<>date_trunc('hour',last_local)
 OR span_hours<>date_diff('hour',first_local,last_local)+1 OR mx30_factor IS NULL
 OR NOT isfinite(mx30_factor) OR mx30_factor<=0 OR mx30_method NOT IN ('I7','Fullhart'))=0,
 'pass',error('Q0 duplicate station or invalid metadata')) AS stations_check FROM q0_stations;

CREATE TEMP TABLE expected_axis AS FROM read_csv('axis.csv',header=true);
SELECT if(count(*)=0,'pass',error('Q0 calendar, station or missingness inventory drift')) AS inventory_check
FROM (FROM expected_axis EXCEPT ALL
 SELECT network,count(DISTINCT station),count(*),countif(hours_in_span=24),
 countif(month(local_date)=2 AND day(local_date)=29),sum(hours_in_span),
 sum(t_fills),sum(rh_fills),sum(dew_fills),sum(rain_fills),sum(wind_fills),sum(solar_fills),
 sum(rh_outside),sum(dew_outside),sum(wind_outside),sum(solar_outside),sum(reviewed)
 FROM q0_daily GROUP BY network);

-- Compare daily dates to a consecutive sequence, including clipped days.
CREATE TEMP TABLE cal AS WITH dates AS (
 SELECT network,station,local_date,hours_in_span,max_hour_mm,precip_mm,first_local,last_local,
 row_number() OVER(PARTITION BY network,station ORDER BY local_date) AS seq
 FROM q0_daily LEFT JOIN q0_stations USING(network,station))
 SELECT network,station,year(local_date) y,month(local_date) m,count(*) n,
 countif(hours_in_span=24) complete_days,sum(hours_in_span) span_hours,max(max_hour_mm) peak,
 countif(local_date IS NULL OR first_local IS NULL OR local_date>last_local::DATE
 OR date_diff('day',first_local::DATE,local_date)<>seq-1
 OR hours_in_span IS DISTINCT FROM 24-if(local_date=first_local::DATE,hour(first_local),0)
 -if(local_date=last_local::DATE,23-hour(last_local),0)
 OR (hours_in_span=24)<>(precip_mm IS NOT NULL) OR (hours_in_span=24)<>(max_hour_mm IS NOT NULL)) bad
 FROM dates GROUP BY 1,2,3,4;
SELECT if(count(*)=446127 AND countif(d.bad IS DISTINCT FROM 0 OR b.station IS NULL
 OR b.span_hours IS DISTINCT FROM d.span_hours OR b.complete_days IS DISTINCT FROM d.complete_days
 OR b.calendar_days IS DISTINCT FROM day(last_day(make_date(y,m,1)))
 OR b.month_peak_mm IS DISTINCT FROM if(d.complete_days=b.calendar_days,d.peak,NULL))=0,
 'pass',error('Q0 daily calendar or support keys')) AS calendar_check
FROM cal d FULL JOIN q0_support b USING(network,station,y,m);

WITH years AS (SELECT network,station,y,sum(complete_days) AS days,sum(span_hours) span_hours
 FROM cal GROUP BY 1,2,3),
 totals AS (SELECT network,station,countif(a.days=a.calendar_days) whole,sum(a.span_hours) n,
 countif(a.calendar_days IS DISTINCT FROM dayofyear(make_date(y,12,31))
 OR a.days IS DISTINCT FROM d.days OR a.span_hours IS DISTINCT FROM d.span_hours) bad
 FROM years d FULL JOIN q0_annual a USING(network,station,y) GROUP BY 1,2)
SELECT if(count(*)=1729 AND countif(bad IS DISTINCT FROM 0 OR whole IS DISTINCT FROM whole_years_in_span
 OR n IS DISTINCT FROM span_hours)=0,'pass',error('Q0 annual coverage')) AS annual_check
FROM totals FULL JOIN q0_stations USING(network,station);

CREATE TEMP TABLE profiles AS FROM q0_monthly;
SELECT if(count(*)=20748 AND count(DISTINCT (network,station,month))=20748
 AND countif(month IS NULL OR month NOT BETWEEN 1 AND 12)=0,
 'pass',error('Q0 duplicate or missing monthly key')) AS monthly_keys FROM profiles;

WITH reference AS (SELECT network,station,m AS month,sum(complete_days) AS days,countif(complete_days>0) AS years,
 count(month_peak_mm) complete_months,avg(month_peak_mm ORDER BY y) mx1 FROM q0_support GROUP BY 1,2,3)
SELECT if(count(*)=20748 AND countif(p.days IS DISTINCT FROM r.days OR p.years IS DISTINCT FROM r.years
 OR p.complete_months IS DISTINCT FROM r.complete_months OR p.mx1_mm_h IS NULL OR r.mx1 IS NULL
 OR NOT isfinite(p.mx1_mm_h) OR abs(p.mx1_mm_h-r.mx1)>1e-10
 OR p.mx30_mm_h IS NULL OR abs(p.mx1_mm_h*mx30_factor-p.mx30_mm_h)>1e-10)=0,
 'pass',error('Q0 monthly coverage or peak lineage')) AS monthly_check
FROM reference r FULL JOIN profiles p USING(network,station,month) JOIN q0_stations USING(network,station);
SELECT if(count(*)=20748 AND countif(o.station IS NULL OR p.station IS NULL)=0,
 'pass',error('Q0 baseline keys')) AS baseline_check
FROM profiles p FULL JOIN q0_observed_monthly o USING(network,station,month);
SELECT if(count(*)=0,'pass',error('Q0 incomplete field dictionary')) AS dictionary_check
 FROM (SELECT name FROM pragma_table_info('profiles') WHERE name NOT IN ('network','station','month')) cols
 FULL JOIN (SELECT unnest(json_keys(monthly)) AS name FROM read_json_auto('fields.json')) dict USING(name)
 WHERE cols.name IS NULL OR dict.name IS NULL;
