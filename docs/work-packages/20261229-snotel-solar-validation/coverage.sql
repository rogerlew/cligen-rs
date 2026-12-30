.bail on
-- Run in forecast staging before disposal. Only coordinates, the development donor roster
-- and the published site scores enter this attribution. No held values or grades.
SET threads=2;
SET memory_limit='500MB';
CREATE TEMP TABLE stations AS SELECT id,lat,lon,cell,donor FROM 'panel.parquet';
WITH eligible AS (SELECT s.id,d.id AS peer,12742*asin(sqrt(least(1,
 sin(radians(s.lat-d.lat)/2)^2+cos(radians(s.lat))*cos(radians(d.lat))*sin(radians(s.lon-d.lon)/2)^2))) AS km
 FROM stations s CROSS JOIN stations d WHERE d.donor AND s.id<>d.id AND s.cell<>d.cell),
 support AS (SELECT id,count(*) AS n FROM eligible WHERE km BETWEEN 25 AND 500 GROUP BY id),
 x AS (SELECT sensor,id,model,weighted_avg(mae,n) AS mae,sqrt(weighted_avg(rmse^2,n)) AS rmse
 FROM 'reports/site.csv' WHERE sample='lit' AND stamp='start' GROUP BY sensor,id,model)
 SELECT a.sensor,coalesce(n,0)>0 AS eligible,count(*) AS sites,
 countif(a.mae=b.mae AND a.rmse=b.rmse) AS tied_grid,
 countif(a.mae<b.mae AND a.rmse<b.rmse) AS beat_grid,
 round(avg(a.mae),3) AS l5_mae,round(avg(b.mae),3) AS era_mae,
 round(avg(a.rmse),3) AS l5_rmse,round(avg(b.rmse),3) AS era_rmse
 FROM x a JOIN x b USING(sensor,id) LEFT JOIN support USING(id)
 WHERE a.model='l5' AND b.model='l0' GROUP BY ALL ORDER BY 1,2;
