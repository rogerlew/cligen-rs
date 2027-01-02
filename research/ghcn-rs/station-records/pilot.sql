.bail on
SET threads=4;
CREATE TEMP TABLE pool AS
WITH dev AS (SELECT station FROM 'dev.parquet'),
span AS (
 SELECT station,max(first_hour) lo,min(last_hour) hi,
 bool_or(element='wind_direction' AND eligible) direction_pass
 FROM quality SEMI JOIN dev USING(station)
 GROUP BY station HAVING count(DISTINCT element)=6
 AND countif(eligible AND element<>'wind_direction')=5)
SELECT s.station,s.name,s.state,s.offset_hours,s.first_local AS core_first,s.last_local AS core_last,
 s.whole_years_in_span AS core_years,s.joint_observed_hours,s.span_hours,
 greatest(s.first_local,lo+offset_hours*INTERVAL 1 HOUR) AS first_local,
 least(s.last_local,hi+offset_hours*INTERVAL 1 HOUR) AS last_local,direction_pass
 FROM span JOIN 'station-records.csv' s USING(station);
SELECT IF(count(*)=64 AND bool_and(first_local<=last_local),'pass',error('pool')) AS candidates FROM pool;
CREATE TEMP TABLE windows AS
WITH years AS (
 SELECT station,count(*) AS whole_years FROM pool,range(1996,2026) r(y)
 WHERE make_date(y,1,1)>=first_local AND make_date(y+1,1,1)-INTERVAL 1 HOUR<=last_local
 GROUP BY station)
SELECT *,date_diff('hour',first_local,last_local)+1 AS hours,
 first_local-offset_hours*INTERVAL 1 HOUR AS start_utc,last_local-offset_hours*INTERVAL 1 HOUR AS stop_utc
 FROM pool JOIN years USING(station) WHERE whole_years>=20;
CREATE TEMP TABLE paired AS
WITH lost AS (
 SELECT station,unnest(generate_series(greatest(first_hour,start_utc),least(last_hour,stop_utc),INTERVAL 1 HOUR)) AS hr
 FROM gaps JOIN windows USING(station)
 WHERE element IN ('wind_speed','wind_direction') AND first_hour<=stop_utc AND last_hour>=start_utc),
missing AS (SELECT station,count(DISTINCT hr) AS n FROM lost GROUP BY station)
SELECT *,hours-coalesce(n,0) AS shared FROM windows LEFT JOIN missing USING(station);
CREATE TEMP TABLE ranked AS
SELECT row_number() OVER(ORDER BY direction_pass DESC,shared/hours DESC,hours DESC,
 joint_observed_hours/span_hours DESC,station) AS pilot_rank,
 station,name,state,offset_hours,core_first,core_last,core_years,first_local AS six_first,last_local AS six_last,
 whole_years AS six_years,round(100*joint_observed_hours/span_hours,3) AS core_observed_pct,
 hours AS six_span_hours,shared AS wind_pair_hours,round(100*shared/hours,3) AS wind_pair_pct,
 if(direction_pass,'eligible','review') AS direction_screen
 FROM paired;
SELECT IF(count(*)=50 AND count(DISTINCT station)=50 AND countif(direction_screen='eligible')=14
 AND bool_and(wind_pair_hours BETWEEN 0 AND six_span_hours AND six_years>=20),
 'pass',error('pilot')) AS roster FROM ranked WHERE pilot_rank<=50;
COPY (FROM ranked WHERE pilot_rank<=50 ORDER BY pilot_rank) TO 'pilot.csv' (HEADER);
SELECT count(DISTINCT state) states,min(six_years) shortest,max(six_years) longest,
 min(wind_pair_pct) min_wind,median(wind_pair_pct) median_wind,min(core_observed_pct) min_core
 FROM ranked WHERE pilot_rank<=50;

-- Do not promote a failed element. Confirm that the sole failure at
-- review sites is the original all-hours direction coverage threshold.
SELECT IF(count(*)=50 AND count(factor)=50 AND bool_and(core_first=six_first
 AND core_last=six_last AND (direction_screen='eligible' OR
 (valid_hours>=87660 AND valid_hours/q.span_hours<0.9 AND max_gap<=2160
 AND long_gap_hours/q.span_hours<=0.05))), 'pass',error('support changed')) AS review
 FROM ranked JOIN quality q USING(station) JOIN 'factors.parquet' USING(station)
 WHERE pilot_rank<=50 AND element='wind_direction';
