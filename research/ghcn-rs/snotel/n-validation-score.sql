.bail on
-- One evaluation after the forecast commit. No exports below aggregate level.
SET threads=2;
SET memory_limit='1300MB';
CREATE TEMP TABLE expected AS SELECT sid,unnest(range(a,b))::INT AS t,b-a AS width,
 CASE WHEN reserved_site THEN if(a<368184,'station','joint') WHEN donor THEN 'time' ELSE 'new_sensor' END AS fold,s_first IS NULL AS dir_only,if(state='AK','AK','CONUS') AS region
 FROM 'blocks/*.parquet' JOIN 'panel.parquet' USING(sid);
CREATE TEMP TABLE matched AS SELECT p.*,k.speed,k.bearing,k.qs,k.qd,e.fold,e.dir_only,e.region,m.peak
 FROM 'pred/*.parquet' p JOIN 'key/*.parquet' k USING(sid,t) JOIN expected e USING(sid,t,width)
 LEFT JOIN 'peaks.parquet' m USING(sid,t);
SELECT if(count(*)=211347 AND count(DISTINCT (sid,t))=211347 AND (SELECT count(*) FROM 'key/*.parquet')=211347
 AND countif(dir_only)=9278 AND countif(qd NOT IN (1,2,3) OR bearing IS NULL OR dir_only<>(speed IS NULL)
 OR dir_only<>(qs=0) OR qs IS NULL OR qd IS NULL OR qs NOT BETWEEN 0 AND 3)=0,'pass',error('wind answers')) AS paired FROM matched;
COPY (SELECT fold,dir_only,qs,qd,count(*) AS hours,count(DISTINCT sid) AS sites,countif(speed=0) AS calm
 FROM matched GROUP BY ALL ORDER BY 1,2,3,4) TO 'reports/grades.csv' (HEADER);
-- Reconstitute observed calm runs across mask boundaries for sensitivity only.
CREATE TEMP TABLE long_zeros AS WITH zeros AS (
 SELECT sid,t FROM matched WHERE speed=0 UNION ALL
 SELECT split_part(parse_filename(filename),'.',1)::INT AS sid,t
 FROM read_parquet('masked/*.parquet',filename=true) WHERE speed=0),
 seq AS (SELECT sid,t,t-row_number() OVER(PARTITION BY sid ORDER BY t) AS grp FROM zeros)
 SELECT sid,t,true AS prolonged FROM seq QUALIFY count(*) OVER(PARTITION BY sid,grp)>=24;
CREATE TEMP MACRO angle(a,b) AS least(abs(a-b),360-abs(a-b));
CREATE TEMP MACRO m(x) AS round(avg(x),6);
CREATE TEMP TABLE verified AS SELECT *,coalesce(speed>peak+5,false) AS conflict,
 speed>=30 OR conflict OR coalesce(prolonged,false) AS review FROM matched LEFT JOIN long_zeros USING(sid,t)
 WHERE qs=3 AND qd=3 AND NOT dir_only;
CREATE TEMP TABLE errors AS SELECT sid,t,fold,region,width,donors,speed,peak,conflict,review,model,pred,
 pred-speed AS err,abs(pred-speed) AS ae,angle(d,bearing) AS ae_dir,
 (pred-speed)^2+4*pred*speed*sin(radians((d-bearing)/2))^2 AS square
 FROM (UNPIVOT verified ON (s0,d0) AS n0,(s1,d1) AS n1,(s2,d2) AS n2,(s4,d4) AS n4
 INTO NAME model VALUE (pred,d));
SELECT if(count(*)=4*(SELECT count(*) FROM verified) AND countif(pred NOT BETWEEN 0 AND 65 OR
 ae_dir NOT BETWEEN 0 AND 180 OR NOT isfinite(square))=0,'pass',error('invalid prediction')) AS scored FROM errors;
CREATE TEMP TABLE site AS SELECT fold,model,sid,count(*) AS n,avg(ae) AS mae,sqrt(avg(square)) AS rmse
 FROM errors GROUP BY ALL;
CREATE TEMP TABLE metrics AS SELECT fold,model,count(*) AS sites,sum(n) AS hours,
 avg(mae) AS station_mae,avg(rmse) AS station_rmse FROM site GROUP BY ALL;
COPY (SELECT * REPLACE(round(station_mae,6) AS station_mae,round(station_rmse,6) AS station_rmse)
 FROM metrics ORDER BY 1,2) TO 'reports/primary.csv' (HEADER);
COPY (WITH plan AS (SELECT * FROM (VALUES ('station'),('joint'),('time'),('new_sensor')) f(fold)
 CROSS JOIN (VALUES ('n2'),('n4')) m(model))
 SELECT p.*,round(a.station_mae-b.station_mae,7) AS delta_speed,round(a.station_rmse-b.station_rmse,7) AS delta_vector,
 coalesce(a.station_mae<b.station_mae AND a.station_rmse<b.station_rmse AND a.hours=b.hours AND a.hours>0,false) AS pass
 FROM plan p LEFT JOIN metrics a USING(fold,model)
 LEFT JOIN metrics b ON b.fold=p.fold AND b.model='n0' ORDER BY 1,2)
 TO 'reports/decision.csv' (HEADER);
COPY (SELECT a.fold,a.model,b.model AS reference,count(*) AS sites,countif(a.mae<b.mae) AS speed_wins,
 countif(a.rmse<b.rmse) AS vector_wins,countif(a.mae<b.mae AND a.rmse<b.rmse) AS both_wins,
 countif(a.mae=b.mae AND a.rmse=b.rmse) AS both_tied,
 round(median(a.mae-b.mae),6) AS median_speed,round(median(a.rmse-b.rmse),6) AS median_vector
 FROM site a JOIN site b USING(fold,sid) WHERE a.model IN ('n2','n4') AND
 (b.model='n0' OR (a.model='n2' AND b.model='n1')) GROUP BY 1,2,3 ORDER BY 1,2,3)
 TO 'reports/wins.csv' (HEADER);
COPY (SELECT coalesce(fold,'all') AS sample,model,count(*) AS hours,count(DISTINCT sid) AS sites,
 m(ae) AS mae,m(err) AS bias,round(sqrt(avg(square)),6) AS rmse,round(quantile_cont(ae,0.95),6) AS p95,
 countif(ae>5) AS over5,countif(speed=0) AS calm,countif(pred=0) AS predicted_calm,
 countif((pred=0)<>(speed=0)) AS calm_errors,countif(speed>0 AND pred>0) AS issued,
 m(if(speed>0 AND pred>0,ae_dir,NULL)) AS angle_mae
 FROM errors GROUP BY GROUPING SETS ((fold,model),(model)) ORDER BY 1,2) TO 'reports/pooled.csv' (HEADER);
COPY (WITH bands AS (SELECT *,CASE WHEN speed=0 THEN 'calm' WHEN speed<2 THEN 'light' WHEN speed<8 THEN 'moderate'
 ELSE 'strong' END AS band FROM errors)
 SELECT coalesce(fold,'all') AS sample,model,band,count(*) AS hours,count(DISTINCT sid) AS sites,
 m(speed) AS observed,m(pred) AS estimated,m(ae) AS mae,m(err) AS bias,round(sqrt(avg(square)),6) AS rmse,
 countif(pred>0 AND speed>0) AS issued,m(if(speed>0 AND pred>0,ae_dir,NULL)) AS angle_mae,
 countif(conflict) AS conflicts,countif(review) AS warnings FROM bands
 GROUP BY GROUPING SETS ((fold,model,band),(model,band)) ORDER BY 1,2,3) TO 'reports/bands.csv' (HEADER);
COPY (SELECT fold,model,region,width,donors>0 AS peers,count(*) AS hours,count(DISTINCT sid) AS sites,
 m(ae) AS mae,m(err) AS bias,round(sqrt(avg(square)),6) AS rmse FROM errors GROUP BY ALL ORDER BY 1,2,3,4,5)
 TO 'reports/width.csv' (HEADER);
COPY (SELECT coalesce(fold,'all') AS sample,model,count(*) AS hours,count(peak) AS with_max,countif(conflict) AS conflicts,
 countif(speed>=30) AS high,countif(review) AS warnings,countif(pred>peak+5) AS predicted_conflicts,
 countif(pred>peak+5 AND NOT conflict) AS added_conflicts,m(if(conflict,ae,NULL)) AS conflict_mae,
 m(if(NOT conflict AND peak IS NOT NULL,ae,NULL)) AS other_matched_mae,m(if(peak IS NULL,ae,NULL)) AS unmatched_mae,
 m(if(NOT review,ae,NULL)) AS unflagged_mae,m(if(NOT review AND speed>=8,err,NULL)) AS unflagged_strong_bias
 FROM errors GROUP BY GROUPING SETS ((fold,model),(model)) ORDER BY 1,2) TO 'reports/review.csv' (HEADER);
COPY (WITH clean AS (SELECT fold,model,sid,count(*) AS n,avg(ae) AS mae,sqrt(avg(square)) AS rmse
 FROM errors WHERE NOT review GROUP BY ALL)
 SELECT fold,model,count(*) AS sites,sum(n) AS hours,m(mae) AS station_mae,m(rmse) AS station_rmse
 FROM clean GROUP BY ALL ORDER BY 1,2) TO 'reports/unflagged.csv' (HEADER);
COPY (WITH angles AS (SELECT fold,sid,model,count(*) AS n,avg(angle(pred,bearing)) AS mae FROM
 (UNPIVOT matched ON d0 AS n0,d2 AS n2 INTO NAME model VALUE pred)
 WHERE dir_only AND qd=3 GROUP BY ALL)
 SELECT fold,model,count(*) AS sites,sum(n) AS hours,m(mae) AS station_mae,round(sum(n*mae)/sum(n),6) AS pooled_mae
 FROM angles GROUP BY 1,2 ORDER BY 1,2) TO 'reports/direction.csv' (HEADER);
