-- Read native daily and station summaries independently of the Q0 adapters.
.bail on
CREATE TEMP TABLE native_days AS
 SELECT 'GHCN' network,* FROM g.daily UNION ALL BY NAME SELECT 'SNOTEL' network,* FROM s.daily;
CREATE TEMP TABLE roster AS
 SELECT 'GHCN' network,station,first_local,last_local,offset_hours,whole_years_in_span,span_hours FROM g.stations
 UNION ALL SELECT 'SNOTEL',station,first_local,last_local,offset_hours,whole_years_in_span,span_hours FROM s.stations;
SELECT if(count(*)=1729 AND countif(n<>date_diff('day',first_local::DATE,last_local::DATE)+1 OR h<>span_hours
 OR span_hours<>date_diff('hour',first_local,last_local)+1 OR first_local<timestamp '1996-01-01'
 OR last_local>=timestamp '2026-01-01' OR n<>nd OR bad<>0)=0,'pass',error('calendar')) AS endpoints
 FROM (SELECT network,station,count(*) n,count(DISTINCT local_date) nd,sum(hours_in_span) h,
 countif(hours_in_span<>24-if(local_date=first_local::DATE,hour(first_local),0)
 -if(local_date=last_local::DATE,23-hour(last_local),0) OR local_date NOT BETWEEN first_local::DATE AND last_local::DATE
 OR (hours_in_span=24)<>(precip_mm IS NOT NULL)) bad FROM native_days JOIN roster USING(network,station)
 GROUP BY 1,2) JOIN roster USING(network,station);
COPY (SELECT network,count(distinct station) stations,count(*) AS dates,countif(hours_in_span=24) AS complete_days,
 countif(month(local_date)=2 AND day(local_date)=29) leap_days,sum(hours_in_span) hours_total,
 sum(t_fills) t_fills,sum(rh_fills) rh_fills,sum(dew_fills) dew_fills,sum(rain_fills) rain_fills,
 sum(wind_fills) wind_fills,sum(solar_fills) solar_fills,sum(rh_outside) rh_outside,sum(dew_outside) dew_outside,
 sum(wind_outside) wind_outside,sum(solar_outside) solar_outside,sum(reviewed) reviewed
 FROM native_days GROUP BY network ORDER BY network) TO 'axis.csv' (HEADER);
COPY (SELECT network,station,local_date,hours_in_span,t_fills,rain_fills,solar_outside FROM native_days
 WHERE (station IN ('USW00014732','308:AZ:SNTL','2170:NV:SNTL') AND local_date IN
 (date '1996-01-01',date '1996-04-26',date '2000-02-29',date '2024-02-29',date '2025-12-29',date '2025-12-31'))
 ORDER BY 1,2,3) TO 'boundaries.csv' (HEADER);
COPY (WITH columns AS (
 SELECT database_name AS db,table_name AS relation,string_agg(column_name||':'||data_type,',' ORDER BY column_index) layout
 FROM duckdb_columns() WHERE database_name IN ('g','s') AND NOT internal GROUP BY 1,2)
 SELECT db,relation,sha256(layout) AS layout_sha256 FROM columns ORDER BY 1,2) TO 'schema.csv' (HEADER);
