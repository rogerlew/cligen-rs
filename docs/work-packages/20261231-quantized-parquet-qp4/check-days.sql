SET threads=8;
SET memory_limit='5GB';
CREATE TEMP TABLE days AS FROM weather_days;
CREATE TEMP TABLE stations AS
 SELECT network,station,count(*) AS dates,sum(hours) AS hours,countif(hours<24) AS partial,
 sum(precip_total_mm ORDER BY date) AS precip_mm,sum(solar_mj_m2 ORDER BY date) AS solar_mj_m2
 FROM days GROUP BY 1,2;
SELECT if(count(*)=1729 AND countif(a.network IS NULL OR b.network IS NULL OR a.dates<>b.dates OR
 a.hours<>b.hours OR a.partial<>b.partial OR abs(a.precip_mm-b.precip_mm)>1e-7 OR
 abs(a.solar_mj_m2-b.solar_mj_m2)>1e-7)=0,'pass',error('Rust daily mismatch')) daily_match
 FROM stations a FULL JOIN read_json_auto('daily.json') b USING(network,station);
SELECT if(count(*)=13560476 AND sum(hours)=325427975 AND countif(hours<24)=2122 AND
 countif(month(date)=2 AND day(date)=29)=9446,'pass',error('calendar')) AS calendar FROM days;
SELECT if(count(*)=6 AND countif(day(date)=29)=2,'pass',error('leap sample')) AS leap_sample FROM 'days.parquet';
CREATE TEMP TABLE comparison AS
 SELECT d.network,d.station,d.date,d.hours,b.hours_in_span,
 d.precip_total_mm-b.precip_mm AS rain_delta,d.solar_mj_m2-b.solar_mj_m2 AS energy_delta,
 d.tmin_c IS DISTINCT FROM b.tmin_c::FLOAT OR d.tmax_c IS DISTINCT FROM b.tmax_c::FLOAT OR
 d.rhmin_pct IS DISTINCT FROM b.rhmin_pct::FLOAT OR d.rhmax_pct IS DISTINCT FROM b.rhmax_pct::FLOAT OR
 d.wind_mean_ms IS DISTINCT FROM b.wind_ms::FLOAT AS extrema_diff
 FROM days d FULL JOIN q0_daily b ON d.network=b.network AND d.station=b.station AND d.date=b.local_date;
SELECT if(count(*)=13560476 AND countif(hours IS DISTINCT FROM hours_in_span OR
 (hours=24 AND (extrema_diff OR rain_delta IS DISTINCT FROM 0 OR energy_delta IS DISTINCT FROM 0)))=0,
 'pass',error('B5 daily mismatch')) AS daily_controls FROM comparison;
COPY (SELECT network,count(DISTINCT station) AS stations,count(*) AS dates,
  countif(hours=24) AS complete_dates,countif(hours<24) AS partial_dates,
  countif(month(date)=2 AND day(date)=29) AS leap_dates,sum(hours) AS hours
  FROM days GROUP BY 1 ORDER BY 1) TO 'daily-summary.csv' (HEADER);
