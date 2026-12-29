.bail on
SET threads=2;
SET memory_limit='1300MB';
CREATE TEMP TABLE matched AS SELECT p.*,k.speed,k.bearing,k.qs,k.qd,
 s.s_first IS NULL AS dir_only,if(s.state='AK','AK','CONUS') AS region FROM 'pred/*.parquet' p
 JOIN 'key/*.parquet' k USING(sid,t) JOIN 'stations.parquet' s USING(sid);
SELECT if(count(*)=343237 AND count(DISTINCT (sid,t))=343237 AND (SELECT count(*) FROM 'key/*.parquet')=343237
 AND countif(qd NOT IN (1,2,3) OR bearing IS NULL OR dir_only<>(speed IS NULL) OR dir_only<>(qs=0))=0,
 'pass',error('invalid key')) AS paired FROM matched;
COPY (SELECT dir_only,qs,qd,count(*) AS hours,count(DISTINCT sid) AS sites,countif(speed=0) AS calm
 FROM matched GROUP BY 1,2,3 ORDER BY 1,2,3) TO 'reports/grades.csv' (HEADER);
CREATE TEMP MACRO angle(a,b) AS least(abs(a-b),360-abs(a-b));
CREATE TEMP MACRO m(x) AS round(avg(x),6);
CREATE TEMP TABLE errors AS SELECT sid,region,width,donors,speed,model,pred,
 pred-speed AS err,abs(pred-speed) AS ae,angle(d,bearing) AS ae_dir,
 (pred-speed)^2+4*pred*speed*sin(radians((d-bearing)/2))^2 AS square
 FROM (UNPIVOT matched ON (s0,d0) AS n0,(s1,d1) AS n1,(s2,d2) AS n2,(s3,d3) AS n3,(s4,d4) AS n4
 INTO NAME model VALUE (pred,d)) WHERE qs=3 AND qd=3 AND NOT dir_only;
CREATE TEMP TABLE site AS SELECT model,sid,avg(ae) AS mae,sqrt(avg(square)) AS rmse
 FROM errors GROUP BY ALL;
CREATE TEMP TABLE metrics AS SELECT model,count(*) AS sites,avg(mae) AS station_mae,avg(rmse) AS station_rmse
 FROM site GROUP BY model;
SELECT if(count(*)=5 AND min(sites)=77 AND min(station_mae)>0 AND min(station_rmse)>0,
 'pass',error('verified support')) AS primary_support FROM metrics;
COPY (SELECT model,sites,round(station_mae,6) AS station_mae,round(station_rmse,6) AS station_rmse,
 count(*) AS hours,m(ae) AS pooled_mae,m(err) AS bias,round(sqrt(avg(square)),6) AS pooled_rmse,
 round(quantile_cont(ae,0.95),6) AS p95,countif(ae>5) AS over5,
 countif(speed>0 AND pred>0) AS issued,m(if(speed>0 AND pred>0,ae_dir,NULL)) AS angle_mae,
 countif(pred=0) AS calm,countif((pred=0)<>(speed=0)) AS calm_errors
 FROM metrics JOIN errors USING(model) GROUP BY ALL ORDER BY 1) TO 'reports/primary.csv' (HEADER);
COPY (SELECT a.model,b.model AS reference,countif(a.mae<b.mae) AS speed_wins,countif(a.rmse<b.rmse) AS vector_wins,
 countif(a.mae<b.mae AND a.rmse<b.rmse) AS both,count(*) AS sites FROM site a JOIN site b USING(sid)
 WHERE a.model<>b.model GROUP BY 1,2 ORDER BY 1,2) TO 'reports/wins.csv' (HEADER);
COPY (SELECT model,region,width,donors>0 AS peers,count(*) AS hours,count(DISTINCT sid) AS sites,
 m(ae) AS mae,m(err) AS bias,round(sqrt(avg(square)),6) AS rmse FROM errors GROUP BY ALL ORDER BY 1,2,3,4)
 TO 'reports/width.csv' (HEADER);
COPY (SELECT model,CASE WHEN speed=0 THEN 'calm' WHEN speed<2 THEN 'light' WHEN speed<8 THEN 'moderate'
 ELSE 'strong' END AS band,count(*) AS hours,count(DISTINCT sid) AS sites,m(speed) AS observed,m(pred) AS estimated,
 m(ae) AS mae,m(err) AS bias,round(sqrt(avg(square)),6) AS rmse,countif(pred>0) AS moving,
 m(if(speed>0 AND pred>0,ae_dir,NULL)) AS angle_mae FROM errors GROUP BY ALL ORDER BY 1,2)
 TO 'reports/bands.csv' (HEADER);
CREATE TEMP TABLE angles AS SELECT sid,model,count(*) AS n,avg(angle(pred,bearing)) AS mae FROM
 (UNPIVOT matched ON d0 AS n0,d2 AS n2 INTO NAME model VALUE pred)
 WHERE dir_only AND qd=3 GROUP BY ALL;
SELECT if(count(*)=12,'pass',error('direction support')) AS dir_support FROM angles;
COPY (SELECT model,count(*) AS sites,sum(n) AS hours,m(mae) AS station_mae,
 round(sum(n*mae)/sum(n),6) AS pooled_mae FROM angles GROUP BY 1 ORDER BY 1)
 TO 'reports/direction.csv' (HEADER);
CREATE TEMP TABLE ranked AS SELECT a.model,a.station_mae/b.station_mae+a.station_rmse/b.station_rmse AS loss,
 a.station_mae<b.station_mae AND a.station_rmse<b.station_rmse AS improves FROM metrics a CROSS JOIN metrics b
 WHERE b.model='n0';
COPY (SELECT model,round(loss,7) AS loss,improves FROM ranked ORDER BY 1) TO 'reports/ranking.csv' (HEADER);
COPY (SELECT (SELECT substr(model,2) FROM ranked WHERE model='n0' OR (model<>'n4' AND improves)
 ORDER BY loss,model LIMIT 1) AS interior,(SELECT if(improves,4,0) FROM ranked WHERE model='n4') AS external,
 (SELECT substr(model,2) FROM angles GROUP BY model ORDER BY avg(mae),model LIMIT 1) AS direction)
 TO 'reports/policy.txt' (HEADER false,DELIMITER ' ');
