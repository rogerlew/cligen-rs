.bail on
SET threads=6;
SET memory_limit='5GB';
SET max_temp_directory_size='0B';
CREATE TEMP VIEW signed AS FROM read_csv('@stations@');
SELECT if(count(*)=0,'pass',error('support bounds')) AS bounds
FROM signed h FULL JOIN stations s USING(station)
WHERE h.station IS NULL OR s.station IS NULL OR hours<>span_hours
   OR first_utc+offset_hours*interval 1 hour<>first_local
   OR last_utc+offset_hours*interval 1 hour<>last_local
   OR years<>year(last_local)-year(first_local)+1
   OR first_local<'1996-01-01' OR last_local>='2026-01-01';
SELECT if(count(*)=(SELECT sum(hours) FROM signed)
  AND countif(s.station IS NULL OR utc_start IS NULL OR local_date IS NULL
    OR utc_start<>date_trunc('hour',utc_start)
    OR (utc_start+offset_hours*interval 1 hour)::DATE<>local_date)=0,
  'pass',error('clock')) AS utc_keys FROM hourly h LEFT JOIN stations s USING(station);
WITH days AS (
 SELECT station,year(local_date) y,month(local_date) m,sum(hours_in_span) n,
   countif(hours_in_span=24) complete,count(*) dates,
   countif(month(local_date)=2 AND day(local_date)=29) leap,
   countif(hours_in_span NOT BETWEEN 1 AND 24 OR hours_in_span IS NULL) bad
 FROM daily GROUP BY ALL)
SELECT if(countif(d.station IS NULL OR s.station IS NULL OR n<>span_hours
 OR complete<>complete_days OR bad>0)=0,'pass',error('daily span')) AS coverage,
 sum(dates) dates,sum(leap) leap_dates,sum(dates-complete) partial_dates,
 countif(complete=calendar_days) whole_months
FROM days d FULL JOIN support s USING(station,y,m);
WITH months AS (SELECT station,y,sum(span_hours) n,sum(complete_days) full_days
 FROM support GROUP BY ALL)
SELECT if(countif(m.station IS NULL OR a.station IS NULL OR n<>span_hours OR full_days<>days)=0,
 'pass',error('annual span')) AS coverage,countif(days=calendar_days) whole_years
 FROM months m FULL JOIN annual a USING(station,y);
SELECT sum(obs_temp_c) temperature,sum(obs_rh_pct) rh,sum(obs_dew_c) dew,
 sum(obs_precip_mm) rain,sum(obs_wind_ms) speed,sum(obs_wind_deg) bearing,
 sum(obs_solar_j_m2) solar FROM signed;
SELECT sum(fill_temp) temperature,sum(fill_rh) rh,sum(fill_dew) dew,sum(fill_rain) rain,
 sum(fill_wind) wind,sum(fill_solar) solar FROM signed;
