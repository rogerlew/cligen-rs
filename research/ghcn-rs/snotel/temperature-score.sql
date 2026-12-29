.bail on
SET threads=3;
SET memory_limit='1800MB';
CREATE TEMP TABLE p AS FROM 'pred/*.parquet';
CREATE TEMP TABLE labels AS FROM 'key/*.parquet';
CREATE TEMP TABLE bounds AS SELECT split_part(parse_filename(filename),'.',1)::INT AS sid,
 day,low,high FROM read_parquet('controls/*.parquet',filename=true);
CREATE TEMP TABLE paired AS SELECT sid,t,grade,truth,width,if(state='AK','AK','CONUS') AS region,
 coalesce(low<=high,false) AS controls,s0,s1,s2,s3,s4,s5,s6,s7
 FROM (SELECT *,t//24 AS day FROM labels) JOIN p USING(sid,t) JOIN 'stations.parquet' USING(sid)
 JOIN bounds USING(sid,day);
SELECT if(count(*)=3237123 AND count(*)=(SELECT count(*) FROM labels)
 AND count(DISTINCT (sid,t))=count(*) AND count(DISTINCT sid)=534
 AND countif(truth IS NULL OR NOT isfinite(truth) OR grade NOT IN (1,2,3)
 OR (region='AK' AND (s3<>s2 OR s5<>s4)) OR (NOT controls AND (s4<>s2 OR s5<>s3 OR s6<>least(greatest(s3,-65),60))))=0,
 'pass',error('label support or fallback')) AS paired_check FROM paired;
CREATE TEMP TABLE hourly AS
 SELECT sid,t,width,region,controls,grade,truth,model,pred,pred-truth AS err
 FROM (UNPIVOT paired ON s0,s1,s2,s3,s4,s5,s6,s7 INTO NAME model VALUE pred);
SELECT if(count(*)=3237123*8 AND countif(NOT isfinite(pred))=0,'pass',error('prediction support')) AS coverage FROM hourly;
CREATE TEMP MACRO mean6(x) AS round(avg(x),6);
COPY (WITH sites AS (
 SELECT sid,grade,model,sum(abs(err)) AS ae,sum(err) AS se,sum(err*err) AS sse,count(*) AS n,
 countif(abs(err)>5) AS large FROM hourly GROUP BY ALL)
 SELECT grade,model,count(*) AS sites,sum(n) AS hours,round(sum(ae)/sum(n),6) AS mae,
 mean6(ae/n) AS station_mae,round(sum(se)/sum(n),6) AS bias,round(sqrt(sum(sse)/sum(n)),6) AS rmse,
 sum(large) AS error_over_5 FROM sites GROUP BY ALL ORDER BY 1,2) TO 'reports/hourly.csv' (HEADER);
COPY (SELECT region,grade,width,model,count(*) AS hours,mean6(abs(err)) AS mae,mean6(err) AS bias,
 round(sqrt(avg(err*err)),6) AS rmse FROM hourly GROUP BY ALL ORDER BY 1,2,3,4)
 TO 'reports/width.csv' (HEADER);
COPY (SELECT grade,model,CASE WHEN truth<=-20 THEN 'cold' ELSE 'warm' END AS class,
 count(*) AS hours,mean6(abs(err)) AS mae,mean6(err) AS bias FROM hourly
 WHERE truth<=-20 OR truth>=30 GROUP BY ALL ORDER BY 1,2,3) TO 'reports/tails.csv' (HEADER);
CREATE TEMP TABLE daily AS SELECT sid,t//24 AS day,model,width,region,controls,
 if(min(grade)=max(grade),min(grade),0) AS grade,min(truth) AS a,max(truth) AS b,
 min(pred) AS l,max(pred) AS h,avg(abs(err)) AS hmae,count(*) AS n
 FROM hourly WHERE width>=24 GROUP BY sid,day,model,width,region,controls;
SELECT if(countif(n<>24)=0,'pass',error('incomplete day')) AS complete FROM daily;
CREATE TEMP MACRO crossing(l,h) AS (l<=0 AND h>0);
COPY (SELECT grade,model,count(*) AS days,mean6(abs(l-a)) AS tmin_mae,mean6(abs(h-b)) AS tmax_mae,
 mean6(l-a) AS tmin_bias,mean6(h-b) AS tmax_bias,mean6(hmae) AS hourly_mae,
 countif(crossing(a,b)<>crossing(l,h)) AS freeze_errors FROM daily GROUP BY ALL ORDER BY 1,2)
 TO 'reports/extrema.csv' (HEADER);
COPY (SELECT grade,region,controls,width,model,count(*) AS days,mean6(abs(l-a)) AS tmin_mae,
 mean6(abs(h-b)) AS tmax_mae,mean6(hmae) AS hourly_mae,countif(crossing(a,b)<>crossing(l,h)) AS freeze_errors
 FROM daily GROUP BY ALL ORDER BY 1,2,3,4,5) TO 'reports/daily.csv' (HEADER);
