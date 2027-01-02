.bail on
ATTACH 'national.duckdb' AS nat (READ_ONLY);
ATTACH 'roster.duckdb' AS inventory (READ_ONLY);
CREATE TEMP TABLE bounds AS
SELECT s.station,e.element,q.eligible,first_hour,last_hour,
 greatest(first_hour,first_local-offset_hours*INTERVAL 1 HOUR) AS lo,
 least(last_hour,last_local-offset_hours*INTERVAL 1 HOUR) AS hi
 FROM inventory.stations s CROSS JOIN (VALUES ('temperature'),('precipitation'),('relative_humidity'),
 ('dew_point_temperature'),('wind_speed'),('wind_direction')) e(element)
 LEFT JOIN nat.quality q ON s.station=q.station AND q.element=e.element;
CREATE TEMP TABLE expected AS SELECT b.station,b.element,eligible,b.first_hour,b.last_hour,
 if(b.first_hour IS NULL,NULL,lo) AS first_utc,if(b.last_hour IS NULL,NULL,hi) AS last_utc,
 if(b.first_hour IS NULL,0,greatest(0,date_diff('hour',lo,hi)+1))::INT AS span_hours,
 coalesce(sum(date_diff('hour',greatest(lo,g.first_hour),least(hi,g.last_hour))+1) FILTER(g.first_hour IS NOT NULL),0)::INT AS gaps
 FROM bounds b LEFT JOIN nat.gaps g ON b.station=g.station AND b.element=g.element
 AND g.first_hour<=hi AND g.last_hour>=lo
 GROUP BY b.station,b.element,eligible,b.first_hour,b.last_hour,lo,hi;
CREATE TEMP TABLE totals AS
 UNPIVOT (SELECT station,count(temperature) temperature,count(precipitation) precipitation,
 count(relative_humidity) relative_humidity,count(dew_point_temperature) dew_point_temperature,
 count(wind_speed) wind_speed,count(wind_direction) wind_direction FROM 'obs/*.parquet' GROUP BY station)
 ON COLUMNS(* EXCLUDE(station)) INTO NAME element VALUE n;
SELECT if(count(*)=1212 AND countif(n IS DISTINCT FROM span_hours-gaps)=0,
 'pass',error('element masks')) AS masks FROM totals FULL JOIN expected USING(station,element);
COPY (SELECT *,span_hours-gaps AS measured FROM expected ORDER BY station,element)
 TO 'spans.parquet' (FORMAT parquet);
COPY (SELECT element,countif(first_hour IS NOT NULL) AS with_record,countif(eligible) AS screened,
 sum(span_hours) AS hours_in_span,sum(span_hours-gaps) AS measured,sum(gaps) AS internal_gaps
 FROM expected GROUP BY element ORDER BY element) TO 'inventory.csv' (HEADER);
CREATE TEMP TABLE axis AS
 SELECT station,hr,temperature IS NOT NULL AND precipitation IS NOT NULL AS joint,
 TIMESTAMP '1980-01-01'+(hr+offset_hours)*INTERVAL 1 HOUR AS stamp
 FROM 'obs/*.parquet' JOIN inventory.stations USING(station);
SELECT if(count(*)=202 AND bool_and(n=span_hours AND unique_hours=span_hours
 AND min_hour=first_local AND max_hour=last_local AND observed=joint_observed_hours)
 AND sum(n)=39857321 AND sum(observed)=38569472 AND sum(dates)=1660896,'pass',error('axis')) AS calendar
 FROM (SELECT station,count(*) n,count(DISTINCT hr) unique_hours,min(stamp) min_hour,max(stamp) max_hour,
 countif(joint) observed,count(DISTINCT stamp::DATE) dates FROM axis GROUP BY station)
 JOIN inventory.stations USING(station);
SELECT count(*) AS dates,countif(n=24) AS full_days,countif(month(d)=2 AND day(d)=29) AS leap_days
 FROM (SELECT station,stamp::DATE d,count(*) n FROM axis GROUP BY ALL);
SELECT if(count(*)=14764016 AND count(DISTINCT(station,hr))=14764016 AND countif(speed=0)=2467172,
 'pass',error('vectors')) AS pairs FROM 'matched.parquet';
