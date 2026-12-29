.bail on
SET threads=2;
SET memory_limit='1450MB';
CREATE TEMP TABLE estimated AS SELECT split_part(parse_filename(filename),'.',1)::INT AS sid,day
 FROM read_parquet('controls/*.parquet',filename=true) WHERE low<=high AND (ql=1 OR qh=1);
CREATE TEMP TABLE forecasts AS SELECT sid,t,t//24 AS day,s4,s5,s7,s8,route
 FROM 'pred/*.parquet' FULL JOIN 's8/*.parquet' USING(sid,t);
SELECT if(count(*)=3951288+if(getvariable('challenge'),42576,0)
 AND count(DISTINCT (sid,t))=count(*) AND countif(s4+s5+s7+s8+route IS NULL
 OR NOT isfinite(s4+s5+s7+s8) OR s8 NOT BETWEEN -65 AND 60
 OR route NOT BETWEEN 0 AND 5 OR (route<4 AND s7<>s8)
 OR (route>0)<>(e.day IS NOT NULL) OR abs(s8-s7)>10)=0,
 'pass',error('S8 forecast support')) AS covered
 FROM forecasts f LEFT JOIN estimated e USING(sid,day);
CREATE TEMP TABLE paired AS SELECT sid,t,day,grade,truth,route,s4,s5,s7,s8,
 if(state='AK','AK','CONUS') AS region
 FROM 'key/*.parquet' JOIN forecasts USING(sid,t) JOIN 'stations.parquet' USING(sid);
SELECT if(count(*)=if(getvariable('challenge'),42576,3237123)
 AND count(*)=(SELECT count(*) FROM 'key/*.parquet') AND count(DISTINCT (sid,t))=count(*)
 AND countif(truth IS NULL OR NOT isfinite(truth) OR grade NOT BETWEEN 1 AND 3
 OR (getvariable('challenge') AND route=0))=0,'pass',error('S8 key coverage')) AS paired_check FROM paired;
COPY (SELECT route,count(DISTINCT sid) AS sites,count(DISTINCT (sid,day)) AS dates,
 count(*) AS hours,countif(s8<>s7) AS changed FROM paired GROUP BY 1 ORDER BY 1)
 TO 'reports/routes.csv' (HEADER);
CREATE TEMP TABLE hourly AS FROM (UNPIVOT (FROM paired WHERE route>0)
 ON s4,s5,s7,s8 INTO NAME model VALUE pred);
CREATE TEMP TABLE days AS SELECT sid,day,region,model,if(min(grade)=max(grade),min(grade),0) AS grade,
 min(truth) AS low,max(truth) AS high,min(pred) AS lo,max(pred) AS hi,
 (abs(lo-low)+abs(hi-high))/2 AS ae FROM hourly GROUP BY sid,day,region,model HAVING count(*)=24;
CREATE TEMP TABLE sites AS SELECT sid,grade,model,avg(ae) AS mae,count(*) AS n
 FROM days GROUP BY sid,grade,model;
CREATE TEMP TABLE daily AS SELECT grade,model,count(*) AS stations,sum(n) AS dates,avg(mae) AS station_mae,
 countif(mae<baseline) AS wins,countif(mae=baseline) AS ties,countif(mae>baseline) AS losses
 FROM sites JOIN (SELECT sid,grade,mae AS baseline FROM sites WHERE model='s7') USING(sid,grade)
 GROUP BY grade,model;
CREATE TEMP TABLE pooled AS SELECT grade,model,count(DISTINCT sid) AS stations,count(*) AS hours,
 avg(abs(pred-truth)) AS mae,avg(pred-truth) AS bias,countif(abs(pred-truth)>5) AS over5,
 countif(abs(pred-truth)>10) AS over10,countif((pred<=0)<>(truth<=0)) AS freeze_errors
 FROM hourly GROUP BY grade,model;
COPY (SELECT * REPLACE(round(mae,6) AS mae,round(bias,6) AS bias) FROM pooled ORDER BY grade DESC,model)
 TO 'reports/hourly.csv' (HEADER);
COPY (SELECT * REPLACE(round(station_mae,6) AS station_mae) FROM daily ORDER BY grade DESC,model)
 TO 'reports/daily.csv' (HEADER);
COPY (SELECT grade,region,model,count(*) AS dates,count(DISTINCT sid) AS stations,
 round(avg(abs(lo-low)),6) AS tmin_mae,round(avg(abs(hi-high)),6) AS tmax_mae,
 countif((lo<=0)<>(low<=0)) AS freeze_errors FROM days GROUP BY grade,region,model ORDER BY grade DESC,region,model)
 TO 'reports/extrema.csv' (HEADER);
COPY (WITH scores AS (SELECT model,station_mae,mae FROM daily JOIN pooled USING(grade,model) WHERE grade=3)
 SELECT round(b.station_mae-a.station_mae,6) AS delta_daily,round(b.mae-a.mae,6) AS delta_hourly,
 b.station_mae<a.station_mae AND b.mae<=a.mae+0.05 AS advance FROM scores a,scores b
 WHERE a.model='s7' AND b.model='s8') TO 'reports/decision.csv' (HEADER);
