.bail on
SET threads=1;
-- From D1 scratch only. Every fallback group is a disjoint station subset.
CREATE TABLE daily AS SELECT panel,id,local_day,cohort,x,y,p,q,second_field
 FROM 'keys.csv' JOIN 'native.csv' USING(panel,id,local_day)
 JOIN 'truth.csv' USING(panel,id,local_day) JOIN 'groups.csv' USING(panel,id);
SELECT if(count(*)=35966 AND count(DISTINCT(panel,id,local_day))=count(*)
 AND countif(cohort NOT BETWEEN 1 AND 8 OR x+p IS NULL OR second_field<>(y+q IS NOT NULL))=0,
 'pass',error('membership')) FROM daily;
COPY (WITH errors AS (
 SELECT panel,id,local_day,cohort,CASE panel WHEN 'temperature' THEN 'tmin_c'
 WHEN 'wind' THEN 'wind_ms' ELSE 'solar_mj' END AS field,p-x err FROM daily
 UNION ALL SELECT panel,id,local_day,cohort,'tmax_c',q-y FROM daily WHERE panel='temperature'),
 levels AS (SELECT * REPLACE(unnest([0,cohort]) AS cohort) FROM errors)
 SELECT panel,cohort,field,count(distinct id) sites,count(*) AS days,
 min(local_day) AS first_date,max(local_day) AS last_date,
 avg(abs(err)) mae FROM levels GROUP BY 1,2,3 ORDER BY 1,2,3)
 TO 'samples.json' (FORMAT JSON, ARRAY true);
