.bail on
-- Open both prediction sets only after the forecast and decision freeze.
SET threads=2;
SET memory_limit='1200MB';
CREATE TEMP TABLE targets AS SELECT sid,sensor,fold,region,width,unnest(range(a,b))::INT AS t
 FROM 'windows.parquet';
CREATE TEMP TABLE truth AS SELECT k.sid,k.t,k.watts,k.q,sensor,fold,region,width
 FROM 'key/*.parquet' k JOIN targets USING(sid,t);
SELECT if(count(*)=114310 AND count(DISTINCT(sid,t))=114310 AND (SELECT count(*) FROM 'key/*.parquet')=114310
 AND countif(watts IS NULL OR q IS NULL OR q NOT BETWEEN 1 AND 3)=0,
 'pass',error('solar answers')) AS answers FROM truth;

-- Derive review flags after forecasting. Compare both clocks without excluding suspected faults.
CREATE TEMP TABLE obs AS SELECT sid::INT AS sid,t,watts,q FROM 'source/*/*.parquet';
SELECT if(count(*)=114310,'pass',error('source pairing')) AS identical
 FROM obs JOIN truth USING(sid,t,watts,q);
CREATE TEMP TABLE grid AS SELECT sid,t,l0,l5,light,peers,'end' AS stamp
 FROM 'external/*.parquet' SEMI JOIN targets USING(sid,t)
 UNION ALL SELECT sid,t,l0,l5,light,peers,'start' AS stamp
 FROM (SELECT sid,t-1 AS t,l0,l5,light,peers FROM 'shift/external/*.parquet') SEMI JOIN targets USING(sid,t);
CREATE TEMP TABLE flags AS
WITH days AS (SELECT sid,t//24 AS d,'end' AS stamp,watts,light FROM 'external/*.parquet' JOIN obs USING(sid,t)
 UNION ALL SELECT sid,t//24 AS d,'start' AS stamp,watts,light FROM 'shift/external/*.parquet'
 JOIN (SELECT sid,t+1 AS t,watts FROM obs) USING(sid,t))
 SELECT sid,d,stamp,sum(watts)>12000 OR max(watts)>1350 OR countif(watts>100 AND light=0)>0
 OR (count(*)=24 AND max(watts)=0 AND sum(light)>2500) AS flagged FROM days GROUP BY sid,d,stamp;
CREATE TEMP TABLE paired AS
WITH local_pred AS (SELECT sid,t,width,l3,'end' AS stamp FROM 'pred/*.parquet'
 UNION ALL SELECT sid,t-1 AS t,width,l3,'start' AS stamp FROM 'shift/pred/*.parquet'),
 forecast AS (SELECT *,max(light) OVER(PARTITION BY sid,t)>0 AS lit FROM grid JOIN local_pred USING(sid,t,stamp))
 SELECT x.*,p.stamp,p.l0,p.l3,p.l5,p.lit,p.peers,f.flagged FROM truth x JOIN forecast p USING(sid,t,width)
 JOIN flags f ON f.sid=x.sid AND f.stamp=p.stamp AND f.d=(x.t+if(p.stamp='start',1,0))//24;
SELECT if(count(*)=228620 AND count(DISTINCT(sid,t,stamp))=228620 AND countif(least(l0,l3,l5)<0
 OR greatest(l0,l3,l5)>1500 OR l0+l3+l5 IS NULL OR lit IS NULL OR flagged IS NULL)=0,
 'pass',error('solar forecast pairing')) AS matched FROM paired;
COPY (SELECT sensor,fold,q,lit,count(*) AS hours,count(DISTINCT sid) AS sites
 FROM paired WHERE stamp='end' GROUP BY ALL ORDER BY 1,2,3,4) TO 'reports/labels.csv' (HEADER);
CREATE TEMP TABLE errors AS SELECT sid,t,sensor,fold,region,width,peers,flagged,lit,watts,stamp,model,
 pred-watts AS err,abs(pred-watts) AS ae,(pred-watts)^2 AS sq FROM
 (UNPIVOT paired ON l0,l3,l5 INTO NAME model VALUE pred) WHERE q=3;
CREATE TEMP TABLE site AS
 SELECT sid,sensor,fold,stamp,model,sample,count(*) AS n,avg(ae) AS mae,sqrt(avg(sq)) AS rmse,avg(err) AS bias
 FROM (SELECT *,unnest(if(lit,['all','lit'],['all'])) AS sample FROM errors)
 GROUP BY ALL;
CREATE TEMP TABLE metrics AS SELECT sensor,fold,stamp,model,sample,count(*) AS sites,sum(n) AS hours,
 avg(mae) AS mae,avg(rmse) AS rmse,avg(bias) AS bias FROM site GROUP BY ALL;
SELECT if(count(*)=60 AND min(hours)>0 AND min(sites)>0,'pass',error('verified folds')) AS support FROM metrics;
CREATE TEMP TABLE decisions AS SELECT a.*,a.mae<b.mae AND a.rmse<b.rmse AS passed FROM metrics a JOIN metrics b
 USING(sensor,fold,stamp,sample) WHERE b.model='l0' AND a.model<>'l0' AND a.sample='lit';
COPY (SELECT sensor,fold,stamp,model,sample,sites,hours,round(mae,5) AS mae,round(rmse,5) AS rmse,
 round(bias,5) AS bias FROM metrics ORDER BY 1,2,5,3,4) TO 'reports/metrics.csv' (HEADER);
COPY (SELECT sensor,fold,stamp,model,passed FROM decisions ORDER BY 1,2,3,4)
 TO 'reports/decision.csv' (HEADER);
CREATE TEMP TABLE timing AS
 SELECT a.sensor,a.fold,a.sample,a.model,a.mae-b.mae AS delta_mae,a.rmse-b.rmse AS delta_rmse
 FROM metrics a JOIN metrics b USING(sensor,fold,model,sample)
 WHERE a.stamp='start' AND b.stamp='end';
COPY (SELECT sensor,fold,sample,model,round(delta_mae,5) AS start_minus_end_mae,
 round(delta_rmse,5) AS start_minus_end_rmse FROM timing ORDER BY 1,2,3,4) TO 'reports/timing.csv' (HEADER);
COPY (SELECT sensor,CASE WHEN bool_and(delta_mae<0 AND delta_rmse<0) THEN 'start'
 WHEN bool_and(delta_mae>0 AND delta_rmse>0) THEN 'end' ELSE 'mixed' END AS clock
 FROM timing WHERE model IN ('l3','l5') GROUP BY sensor ORDER BY 1) TO 'reports/clock.csv' (HEADER);
COPY (SELECT sensor,fold,stamp,model,sample,id,n,round(mae,5) AS mae,round(rmse,5) AS rmse,round(bias,5) AS bias
 FROM site JOIN 'panel.parquet' USING(sid) ORDER BY 1,2,3,4,5,6) TO 'reports/site.csv' (HEADER);
COPY (SELECT a.sensor,a.fold,a.sample,a.stamp,a.model,count(*) AS sites,
 countif(a.mae<b.mae AND a.rmse<b.rmse) AS beat_grid,
 countif(a.mae<c.mae AND a.rmse<c.rmse) AS beat_other_clock
 FROM site a JOIN site b USING(sensor,fold,sid,sample,stamp)
 JOIN site c ON c.sid=a.sid AND c.sensor=a.sensor AND c.fold=a.fold AND c.sample=a.sample AND c.model=a.model AND c.stamp<>a.stamp
 WHERE b.model='l0' GROUP BY ALL ORDER BY 1,2,3,4,5) TO 'reports/wins.csv' (HEADER);
COPY (SELECT sensor,fold,stamp,model,segment,count(*) AS hours,count(DISTINCT sid) AS sites,round(avg(watts),4) AS observed,
 round(avg(ae),4) AS mae,round(sqrt(avg(sq)),4) AS rmse,round(avg(err),4) AS bias,round(quantile_cont(ae,0.95),4) AS p95
 FROM (SELECT *,unnest(['all',if(lit,'lit','dark'),if(lit,region,NULL),if(lit,'width-'||width,NULL),
 if(lit,if(peers>0,'peers','alone'),NULL),if(lit,if(flagged,'flagged','unflagged'),NULL),
 if(watts>=800,'strong',NULL)]) AS segment FROM errors)
 WHERE segment IS NOT NULL GROUP BY ALL ORDER BY 1,2,5,3,4) TO 'reports/pooled.csv' (HEADER);
COPY (WITH daily AS (SELECT sid,t//24 AS d,sensor,fold,stamp,model,sum(err)*0.0036 AS energy_err
 FROM errors GROUP BY ALL HAVING count(*)=24)
 SELECT sensor,fold,stamp,model,count(*) AS days,count(DISTINCT sid) AS sites,round(avg(abs(energy_err)),5) AS mae_mj,
 round(sqrt(avg(energy_err^2)),5) AS rmse_mj,round(avg(energy_err),5) AS bias_mj
 FROM daily GROUP BY 1,2,3,4 ORDER BY 1,2,3,4) TO 'reports/energy.csv' (HEADER);
