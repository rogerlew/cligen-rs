-- Missingness metadata only. A clipped gap does not acquire a new length.
SET threads=1;
ATTACH '@N@/panels.duckdb' AS panel (READ_ONLY);
CREATE TEMP TABLE gaps AS
SELECT station,IF(role='dev','outside','continental') region,
date_diff('hour',TIMESTAMP '2007-01-01 08:00',first_hour) AS i,n_hours
FROM panel.gaps JOIN '@A@/sites.csv' USING(station)
WHERE element='relative_humidity' AND first_hour<TIMESTAMP '2010-01-01 08:00' AND last_hour>=TIMESTAMP '2007-01-01 08:00';
CREATE TEMP TABLE bins AS
SELECT region,CASE WHEN i<=0 OR i+n_hours>=26304 THEN 'censored' WHEN n_hours<=6 THEN '01-06'
 WHEN n_hours<=24 THEN '07-24' WHEN n_hours<=168 THEN '025-168' ELSE '169+' END AS band,
count(*) AS gaps,sum(least(i+n_hours,26304)-greatest(i,0)) AS hours
FROM gaps GROUP BY region,band;
SELECT IF(sum(hours)=(SELECT sum(natural_gaps) FROM '@A@/audit.csv' WHERE element='relative_humidity'),
'ok',error('natural gap count')) FROM bins;
COPY (FROM bins ORDER BY region,band) TO 'natural.csv' (header);
