.bail on
-- Run inside one cohort. Only its answers and matched warnings are projected.
SET threads=2;
SET memory_limit='1300MB';
ATTACH 'wind.duckdb' AS dev (READ_ONLY);
CREATE TEMP TABLE targets AS SELECT sid,cohort,if(state='AK','AK','CONUS') AS region,
 unnest(range(a,b))::INT AS t,b-a AS width FROM '../blocks/*.parquet' JOIN '../stations.parquet' USING(sid)
 WHERE cohort=getvariable('cohort');
CREATE TEMP TABLE labels AS SELECT g.*,k.speed,k.bearing,k.qs,k.qd,coalesce(w.flags,0) AS flags
 FROM targets g JOIN 'key/*.parquet' k USING(sid,t) LEFT JOIN dev.wind_review w USING(sid,t);
SELECT if(count(*)=if(getvariable('cohort')='select',115807,69405) AND count(*)=count(DISTINCT(sid,t))
 AND count(*)=(SELECT count(*) FROM 'key/*.parquet') AND count(*)=(SELECT count(*) FROM targets)
 AND countif(speed+bearing+qs+qd IS NULL OR qs NOT IN (1,2,3) OR qd NOT IN (1,2,3))=0,
 'pass',error('cohort labels')) AS paired FROM labels;
COPY (SELECT qs,qd,count(*) AS hours,count(DISTINCT sid) AS sites,countif(flags>0) AS flagged,
 countif(speed=0) AS calm FROM labels GROUP BY 1,2 ORDER BY 1,2) TO 'reports/grades.csv' (HEADER);
CREATE TEMP MACRO m(x) AS round(avg(x),6);
CREATE TEMP MACRO rms(x) AS round(sqrt(avg(x)),6);
CREATE TEMP TABLE errors AS SELECT sid,hours AS budget,width,donors>0 AS peers,region,flags,model,
 speed,pred,abs(pred-speed) AS ae,pred-speed AS err,
 least(abs(d-bearing),360-abs(d-bearing)) AS angle_error,
 (pred-speed)^2+4*pred*speed*sin(radians((d-bearing)/2))^2 AS square
 FROM (UNPIVOT (SELECT * FROM '../pred/*.parquet' JOIN labels USING(sid,t,width) WHERE qs=3 AND qd=3)
 ON (s2,d2) AS n2,(s4,d4) AS n4,(s5,d5) AS n5,(s6,d6) AS n6,(s7,d7) AS n7
 INTO NAME model VALUE (pred,d));
SELECT if(count(*)=(SELECT 40*count(*) FROM labels WHERE qs=3 AND qd=3)
 AND countif(NOT isfinite(square) OR angle_error NOT BETWEEN 0 AND 180)=0,'pass',error('incomplete score'))
 AS coverage FROM errors;
CREATE TEMP TABLE site AS SELECT budget,model,sid,count(*) AS hours,avg(ae) AS mae,sqrt(avg(square)) AS rmse
 FROM errors GROUP BY ALL;
CREATE TEMP TABLE metrics AS SELECT budget,model,count(*) AS sites,sum(hours) AS hours,avg(mae) AS mae,
 avg(rmse) AS rmse FROM site GROUP BY ALL;
SELECT if(count(*)=40 AND min(sites)=max(sites) AND min(hours)=max(hours) AND min(mae)>0 AND min(rmse)>0,
 'pass',error('missing support')) AS comparable FROM metrics;
COPY (SELECT * REPLACE(round(mae,7) AS mae,round(rmse,7) AS rmse) FROM metrics ORDER BY 1,2)
 TO 'reports/primary.csv' (HEADER);
CREATE TEMP TABLE comparison AS WITH best AS (
 SELECT budget,min(mae) AS speed,min(rmse) AS vector FROM metrics WHERE model IN ('n2','n4') GROUP BY 1)
 SELECT a.budget,model,mae-speed AS delta_mae,rmse-vector AS delta_rmse,mae/speed+rmse/vector AS loss,
 mae<speed AND rmse<vector AS pass,bool_and(mae<speed AND rmse<vector)
 OVER(PARTITION BY model ORDER BY a.budget) AS prefix
 FROM metrics a JOIN best USING(budget) WHERE model IN ('n5','n6','n7');
COPY (SELECT budget,model,round(delta_mae,8) AS delta_mae,round(delta_rmse,8) AS delta_rmse,
 round(loss,8) AS loss,pass,prefix FROM comparison ORDER BY 1,2) TO 'reports/comparison.csv' (HEADER);
COPY (SELECT a.budget,a.model,b.model AS reference,count(*) AS sites,countif(a.mae<b.mae) AS speed_wins,
 countif(a.rmse<b.rmse) AS vector_wins,countif(a.mae<b.mae AND a.rmse<b.rmse) AS both,
 countif(a.mae=b.mae AND a.rmse=b.rmse) AS ties FROM site a JOIN site b USING(sid,budget)
 WHERE a.model<>b.model AND b.model IN ('n2','n4') GROUP BY 1,2,3 ORDER BY 1,2,3)
 TO 'reports/wins.csv' (HEADER);
COPY (SELECT budget,model,count(*) AS hours,m(ae) AS mae,rms(square) AS rmse,m(err) AS bias,
 countif(ae>5) AS over5,countif(speed>0 AND pred>0) AS issued,m(if(speed>0 AND pred>0,angle_error,NULL)) AS angle_mae,
 countif(speed>=8) AS strong,m(if(speed>=8,err,NULL)) AS strong_bias,m(if(speed>=8,ae,NULL)) AS strong_mae,
 countif(flags<>0) AS flagged,m(if(flags=0,ae,NULL)) AS clean_mae,rms(if(flags=0,square,NULL)) AS clean_rmse
 FROM errors GROUP BY ALL ORDER BY 1,2) TO 'reports/pooled.csv' (HEADER);
COPY (SELECT budget,model,region,peers,width,count(*) AS hours,m(ae) AS mae,rms(square) AS rmse,m(err) AS bias
 FROM errors GROUP BY ALL ORDER BY 1,2,3,4,5) TO 'reports/width.csv' (HEADER);
COPY (SELECT budget,model,width>24 AS multiday,count(*) AS hours,m(ae) AS mae,rms(square) AS rmse,
 m(err) AS bias FROM errors GROUP BY ALL ORDER BY 1,2,3) TO 'reports/duration.csv' (HEADER);
COPY (WITH clean AS (SELECT budget,model,sid,count(*) AS n,avg(ae) AS mae,sqrt(avg(square)) AS rmse
 FROM errors WHERE flags=0 GROUP BY ALL)
 SELECT budget,model,count(*) AS sites,sum(n) AS hours,m(mae) AS mae,m(rmse) AS rmse FROM clean
 GROUP BY 1,2 ORDER BY 1,2) TO 'reports/unflagged.csv' (HEADER);
