-- Development only. Count keys and support before any feature generation.
ATTACH 'panels.duckdb' AS obs (READ_ONLY);
ATTACH 'development.duckdb' AS dev (READ_ONLY);
CREATE TEMP TABLE targets AS
SELECT station,element FROM read_csv(getvariable('roster')) WHERE fifty=1;
CREATE TEMP VIEW frames AS
SELECT station,element,first_hour,last_hour
FROM obs.quality JOIN targets USING(station,element);
CREATE TEMP TABLE dates AS
SELECT timestamp '2019-01-01 08:00:00' AS starts, timestamp '2022-01-01 08:00:00' AS stops;
SELECT IF(count(*)=100 AND count(DISTINCT station)=50 AND
          bool_and(first_hour<=starts AND last_hour>=stops-interval '1 hour')
          AND bool_and(date_diff('hour',starts,stops)=26304),'ok',error('unexpected axis')) AS clock
FROM frames CROSS JOIN dates;
WITH gaps AS (
  SELECT station,element,sum(date_diff('hour',greatest(g.first_hour,starts),
                       least(g.last_hour+interval '1 hour',stops))) AS missing
  FROM obs.gaps g JOIN targets USING(station,element) CROSS JOIN dates
  WHERE g.first_hour<stops AND g.last_hour>=starts GROUP BY 1,2
), masks AS (
  SELECT station,element,count(*) AS hidden
  FROM dev.answers JOIN targets USING(station,element) CROSS JOIN dates
  WHERE utc>=starts AND utc<stops GROUP BY 1,2
)
SELECT element,count(*) AS sites,count(*)*26304 AS support,sum(coalesce(missing,0)) AS original_gaps,
       sum(coalesce(hidden,0)) AS masked,support-original_gaps-masked AS visible,
       countif(coalesce(hidden,0)=0) AS no_cases
FROM targets LEFT JOIN gaps USING(station,element) LEFT JOIN masks USING(station,element)
GROUP BY element ORDER BY element;
