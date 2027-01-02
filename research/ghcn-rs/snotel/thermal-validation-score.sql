.bail on
-- Single aggregate evaluation with the sealed Parquet key. No per-site or per-event outputs.
SET threads=3;
SET memory_limit='1600MB';
CREATE TEMP TABLE labels AS FROM 'sealed/*.parquet';
CREATE TEMP TABLE cases AS SELECT sid,unnest(range(a,b))::INT AS t,b-a AS duration,
 if(a<368184,'station',if(reserved_site,'joint','time')) AS fold,if(state='AK','AK','CONUS') AS region
 FROM 'targets/*.parquet' JOIN 'stations.parquet' USING(sid);
CREATE TEMP TABLE bounds AS SELECT split_part(parse_filename(filename),'.',1)::INT AS sid,
 day,CASE WHEN low IS NULL OR high IS NULL OR low>high THEN 'absent_or_inverted'
 WHEN ql=1 OR qh=1 THEN 'estimated' ELSE 'ordered_VC' END AS control
 FROM read_parquet('controls/*.parquet',filename=true);
CREATE TEMP TABLE matched AS SELECT * FROM
 (SELECT *,t//24 AS day FROM labels JOIN cases USING(sid,t) JOIN 'pred/*.parquet' USING(sid,t))
 JOIN bounds USING(sid,day);
SELECT if(count(*)=1552862 AND count(*)=(SELECT count(*) FROM labels)
 AND count(DISTINCT (sid,t))=count(*) AND countif(width<>duration OR grade NOT IN (1,2,3)
 OR grade IS NULL OR truth IS NULL OR NOT isfinite(truth))=0,'pass',error('label support')) AS support FROM matched;
CREATE TEMP TABLE h AS SELECT sid,t,day,grade,width,fold,region,control,model,truth,pred,pred-truth AS err
 FROM (UNPIVOT matched ON s2,s3,s4,s6,s7,outage INTO NAME model VALUE pred);
SELECT if(count(*)=1552862*6,'pass',error('unpaired')) AS paired FROM h;
CREATE TEMP MACRO avg6(x) AS round(avg(x),6);
COPY (WITH stations AS (SELECT fold,grade,model,sid,count(*) n,sum(abs(err)) ae,sum(err) se,
 sum(err*err) sse,countif(abs(err)>5) large FROM h GROUP BY ALL)
 SELECT fold,grade,model,count(*) AS sites,sum(n) AS hours,round(sum(ae)/sum(n),6) AS mae,
 avg6(ae/n) AS station_mae,round(sqrt(sum(sse)/sum(n)),6) AS rmse,round(sum(se)/sum(n),6) AS bias,
 sum(large) AS errors_over_5 FROM stations GROUP BY ALL ORDER BY 1,2,3) TO 'reports/hourly.csv' (HEADER);
COPY (SELECT fold,grade,model,region,width,count(*) AS hours,avg6(abs(err)) AS mae,
 round(sqrt(avg(err*err)),6) AS rmse,avg6(err) AS bias FROM h GROUP BY ALL ORDER BY 1,2,3,4,5)
 TO 'reports/width.csv' (HEADER);
COPY (SELECT fold,grade,model,if(truth<=-20,'cold','warm') AS tail,count(*) AS hours,
 avg6(abs(err)) AS mae,avg6(err) AS bias FROM h WHERE truth<=-20 OR truth>=30
 GROUP BY ALL ORDER BY 1,2,3,4) TO 'reports/tails.csv' (HEADER);
COPY (SELECT fold,grade,control,count(*) AS hours,countif(s7<>s6) AS fallback_hours,
 countif(s7<>outage) AS adjusted_hours,avg6(abs(s7-truth)) AS s7_mae,avg6(abs(outage-truth)) AS outage_mae,
 avg6(if(s7<>s6,abs(s7-truth),NULL)) AS changed_s7_mae,
 avg6(if(s7<>s6,abs(s6-truth),NULL)) AS changed_s6_mae
 FROM matched GROUP BY ALL ORDER BY 1,2,3) TO 'reports/controls.csv' (HEADER);
CREATE TEMP TABLE d AS SELECT sid,day,model,fold,region,control,width,
 if(min(grade)=max(grade),min(grade),0) AS qc,min(truth) AS a,max(truth) AS b,
 min(pred) AS l,max(pred) AS u,count(*) AS n FROM h WHERE width>=24
 GROUP BY sid,day,model,fold,region,control,width;
SELECT if(count(*)=57461*6 AND countif(n<>24)=0,'pass',error('daily support')) AS daily_check FROM d;
CREATE TEMP MACRO crossing(x,y) AS (x<=0 AND y>0);
CREATE TEMP TABLE sites AS SELECT sid,fold,qc,model,count(*) AS days,sum(abs(l-a)) AS lo,
 sum(abs(u-b)) AS hi,sum(l-a) AS lb,sum(u-b) AS hb,countif(crossing(a,b)<>crossing(l,u)) AS missed,
 (lo+hi)/(2*days) AS mae FROM d GROUP BY sid,fold,qc,model;
COPY (SELECT fold,qc,model,count(*) AS sites,sum(days) AS days,round(sum(lo)/sum(days),6) AS tmin_mae,
 round(sum(hi)/sum(days),6) AS tmax_mae,round(sum(lb)/sum(days),6) AS tmin_bias,
 round(sum(hb)/sum(days),6) AS tmax_bias,avg6(mae) AS station_mae,sum(missed) AS crossing_errors
 FROM sites GROUP BY ALL ORDER BY 1,2,3) TO 'reports/extrema.csv' (HEADER);
COPY (WITH pairs AS (SELECT a.fold,a.qc,a.model,b.model AS reference,a.mae-b.mae AS delta FROM sites a
 JOIN sites b USING(sid,fold,qc) WHERE (a.model,b.model) IN (('s7','s4'),('s7','s6'),('outage','s2')))
 SELECT fold,qc,model,reference,count(*) AS sites,countif(delta< -1e-8) AS wins,
 countif(delta>1e-8) AS losses,countif(abs(delta)<=1e-8) AS ties,avg6(delta) AS delta_mae,
 round(median(delta),6) AS median_delta FROM pairs GROUP BY ALL ORDER BY 1,2,3,4) TO 'reports/wins.csv' (HEADER);
COPY (SELECT fold,qc,model,region,control,width,count(*) AS days,avg6(abs(l-a)) AS tmin_mae,
 avg6(abs(u-b)) AS tmax_mae,countif(crossing(a,b)<>crossing(l,u)) AS crossing_errors
 FROM d GROUP BY ALL ORDER BY 1,2,3,4,5,6) TO 'reports/daily.csv' (HEADER);
COPY (SELECT fold,qc,model,count(*) AS days,avg6(abs(l-a)) AS tmin_mae,avg6(l-a) AS tmin_bias,
 avg6(abs(u-b)) AS tmax_mae FROM d WHERE a<=0 AND b-a>=15 GROUP BY ALL ORDER BY 1,2,3)
 TO 'reports/cold-range.csv' (HEADER);
-- Apply the frozen criteria before display rounding. Missing support never passes.
COPY (WITH hours AS (
 SELECT fold,grade,avg(abs(s7-truth))-avg(abs(s4-truth)) AS dh FROM matched GROUP BY ALL),
 days AS (
 SELECT a.fold,a.qc AS grade,avg(a.mae-b.mae) AS dd FROM sites a JOIN sites b USING(fold,qc,sid)
 WHERE a.model='s7' AND b.model='s4' GROUP BY a.fold,a.qc)
 SELECT fold,grade,round(dd,7) AS daily_delta,round(dh,7) AS hourly_delta,
 coalesce(dd<0,false) AS daily_pass,coalesce(dh<=0.05,false) AS hourly_pass
 FROM (VALUES ('station'),('time'),('joint')) folds(fold) CROSS JOIN (VALUES (3),(2)) grades(grade)
 LEFT JOIN hours USING(fold,grade) LEFT JOIN days USING(fold,grade) ORDER BY 1,2)
 TO 'reports/decision.csv' (HEADER);
