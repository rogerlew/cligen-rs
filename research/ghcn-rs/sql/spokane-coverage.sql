-- Invoke against national/panels.duckdb from the fixture directory.
-- Development sites and gap metadata only. No target panel or answers.
CREATE TEMP TABLE candidates AS
SELECT split_part(column1,'.',1) AS station,column2::INTEGER AS meters
FROM read_csv('inputs/graph.csv',header=false,auto_detect=false,columns={
  'column0':'VARCHAR','column1':'VARCHAR','column2':'INTEGER'})
WHERE column0='USW00004136.temperature' AND column2<=150000
ORDER BY meters LIMIT 8;
WITH bounds AS (
  SELECT station, meters, eligible,
    greatest(first_hour, TIMESTAMP '2019-01-01 08:00:00') AS a,
    least(last_hour+interval '1 hour', TIMESTAMP '2022-01-01 08:00:00') AS b
  FROM candidates LEFT JOIN (FROM quality WHERE element='precipitation') q USING(station)
  WHERE q.first_hour IS NOT NULL
), gaps_in_window AS (
  SELECT b.station,sum(date_diff('hour',greatest(b.a,g.first_hour),
                   least(b.b,g.last_hour+interval '1 hour'))) AS missing
  FROM bounds b JOIN gaps g ON g.station=b.station AND g.element='precipitation'
   AND g.first_hour<b.b AND g.last_hour>=b.a AND b.a<b.b
  GROUP BY b.station
), usable AS (
 SELECT station,eligible,greatest(0,date_diff('hour',a,b))-coalesce(missing,0) AS valid
 FROM bounds LEFT JOIN gaps_in_window USING(station)
)
SELECT station,meters,coalesce(eligible,false) AS eligible_full_record,coalesce(valid,0) AS accepted_hours,
       round(100*coalesce(valid,0)/26304,2) AS pct_of_pilot
FROM candidates LEFT JOIN usable USING(station)
ORDER BY meters;
