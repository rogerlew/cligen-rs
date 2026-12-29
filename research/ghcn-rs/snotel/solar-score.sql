.bail on
SET threads=2;
SET memory_limit='1250MB';
-- Forecasts are frozen. Only this stage sees the key and unmasked fault indicators.
CREATE TEMP TABLE days AS SELECT sid,t//24 AS d,
 sum(watts)>12000 OR max(watts)>1350 OR countif(watts>100 AND light=0)>0
 OR (count(*)=24 AND max(watts)=0 AND sum(light)>2500) AS flagged
 FROM (SELECT sid::INT AS sid,t,watts FROM 'source/*/*.parquet') JOIN 'external/*.parquet' USING(sid,t)
 GROUP BY sid,d;
CREATE TEMP TABLE paired AS SELECT p.*,l0,l4,l5,light,peers,k.watts,k.q,d.flagged,
 if(s.state='AK','AK','CONUS') AS region
 FROM 'pred/*.parquet' p JOIN 'key/*.parquet' k USING(sid,t)
 JOIN 'external/*.parquet' e USING(sid,t) JOIN 'stations.parquet' s USING(sid)
 JOIN days d ON d.sid=p.sid AND d.d=p.t//24;
SELECT if(count(*)=141953 AND count(DISTINCT(sid,t))=141953 AND
 (SELECT count(*) FROM 'key/*.parquet')=141953 AND countif(q NOT IN (1,2,3) OR watts IS NULL)=0,
 'pass',error('paired solar support')) AS pairs FROM paired;
COPY (SELECT q,light>0 AS daylight,flagged,count(*) AS hours,count(DISTINCT sid) AS sites FROM paired
 GROUP BY ALL ORDER BY 1,2,3) TO 'reports/labels.csv' (HEADER);
CREATE TEMP TABLE errors AS SELECT sid,t,width,region,peers,flagged,light>0 AS lit,watts,model,pred,
 pred-watts AS err,abs(pred-watts) AS ae,(pred-watts)^2 AS sq
 FROM (UNPIVOT paired ON l0,l1,l2,l3,l4,l5 INTO NAME model VALUE pred) WHERE q=3;
CREATE TEMP TABLE site AS SELECT sid,model,count(*) AS hours,avg(ae) AS mae,sqrt(avg(sq)) AS rmse,
 avg(err) AS bias FROM errors WHERE lit GROUP BY ALL;
CREATE TEMP TABLE metrics AS SELECT model,count(*) AS sites,sum(hours) AS hours,avg(mae) AS mae,avg(rmse) AS rmse,
 avg(bias) AS bias FROM site GROUP BY model;
SELECT if(count(*)=6 AND min(sites)=36 AND min(mae)>0 AND min(rmse)>0 AND min(hours)=max(hours),
 'pass',error('station support')) AS primary_support FROM metrics;
CREATE TEMP TABLE ranked AS SELECT a.*,a.mae/b.mae+a.rmse/b.rmse AS loss,
 a.mae<b.mae AND a.rmse<b.rmse AS improves FROM metrics a CROSS JOIN metrics b WHERE b.model='l0';
COPY (SELECT model,sites,hours,round(mae,5) AS mae,round(rmse,5) AS rmse,round(bias,5) AS bias,
 round(loss,7) AS loss,improves FROM ranked ORDER BY 1) TO 'reports/primary.csv' (HEADER);
COPY (SELECT (SELECT substr(model,2) FROM ranked WHERE model='l0' OR (model IN ('l1','l2','l3') AND improves)
 ORDER BY loss,model LIMIT 1) AS interior,(SELECT substr(model,2) FROM ranked
 WHERE model='l0' OR (model IN ('l4','l5') AND improves) ORDER BY loss,model LIMIT 1) AS external)
 TO 'reports/policy.txt' (HEADER false,DELIMITER ' ');
COPY (SELECT a.model,countif(a.mae<b.mae) AS mae_wins,countif(a.rmse<b.rmse) AS rmse_wins,
 countif(a.mae<b.mae AND a.rmse<b.rmse) AS both_wins FROM site a JOIN site b USING(sid)
 WHERE b.model='l0' GROUP BY 1 ORDER BY 1) TO 'reports/wins.csv' (HEADER);
COPY (SELECT id,model,hours,round(mae,4) AS mae,round(rmse,4) AS rmse,round(bias,4) AS bias FROM site
 JOIN 'stations.parquet' USING(sid) ORDER BY 1,2) TO 'reports/site.csv' (HEADER);
COPY (SELECT model,segment,count(*) AS hours,count(DISTINCT sid) AS sites,round(avg(watts),4) AS observed,
 round(avg(ae),4) AS mae,round(sqrt(avg(sq)),4) AS rmse,round(avg(err),4) AS bias,
 round(quantile_cont(ae,0.95),4) AS p95,countif(ae>300) AS large_errors
 FROM (SELECT *,unnest(['all',if(lit,'lit','dark'),if(lit,region,NULL),if(lit,'width-'||width,NULL),
 if(lit,if(peers>0,'peers','alone'),NULL),if(lit,if(flagged,'flagged','unflagged'),NULL),
 if(watts>=800,'strong',NULL)]) AS segment FROM errors)
 WHERE segment IS NOT NULL GROUP BY ALL ORDER BY 2,1) TO 'reports/pooled.csv' (HEADER);
COPY (WITH daily AS (SELECT sid,t//24 AS d,model,sum(err)*0.0036 AS err_mj
 FROM errors GROUP BY ALL HAVING count(*)=24)
 SELECT model,count(*) AS days,count(DISTINCT sid) AS sites,round(avg(abs(err_mj)),5) AS mae_mj,
 round(sqrt(avg(err_mj^2)),5) AS rmse_mj,round(avg(err_mj),5) AS bias_mj
 FROM daily GROUP BY 1 ORDER BY 1) TO 'reports/daily.csv' (HEADER);
