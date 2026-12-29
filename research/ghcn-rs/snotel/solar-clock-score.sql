.bail on
SET threads=2;
SET memory_limit='1150MB';
CREATE TEMP TABLE compared AS WITH x AS (SELECT sid,t,l0,l3,l5,light FROM 'pred/*.parquet' JOIN 'external/*.parquet' USING(sid,t)),
 y AS (SELECT sid,t-1 AS t,l0 AS f0,l3 AS f3,l5 AS f5,light AS later FROM 'shift/pred/*.parquet'
 JOIN 'shift/external/*.parquet' USING(sid,t))
 SELECT * FROM x JOIN y USING(sid,t) JOIN 'key/*.parquet' USING(sid,t);
SELECT if(count(*)=141953 AND count(DISTINCT(sid,t))=141953 AND countif(q=3)=141821,
 'pass',error('unmatched clock comparisons')) AS support FROM compared;
COPY (WITH obs AS (SELECT sid,model,unnest(if(light>0 OR later>0,['all','lit_union'],['all'])) AS cohort,
 a-watts AS nominal,b-watts AS shifted FROM (UNPIVOT compared ON (l0,f0) AS l0,(l3,f3) AS l3,(l5,f5) AS l5
 INTO NAME model VALUE (a,b)) WHERE q=3),
 site AS (SELECT sid,model,cohort,count(*) AS n,avg(abs(nominal)) AS mae0,avg(abs(shifted)) AS mae1,
 sqrt(avg(nominal^2)) AS rmse0,sqrt(avg(shifted^2)) AS rmse1,avg(nominal) AS bias0,avg(shifted) AS bias1
 FROM obs GROUP BY ALL)
 SELECT model,cohort,count(*) AS sites,sum(n) AS hours,round(avg(mae0),4) AS nominal_mae,
 round(avg(mae1),4) AS shifted_mae,round(avg(rmse0),4) AS nominal_rmse,round(avg(rmse1),4) AS shifted_rmse,
 round(avg(bias0),4) AS nominal_bias,round(avg(bias1),4) AS shifted_bias,
 countif(mae1<mae0 AND rmse1<rmse0) AS both_wins FROM site GROUP BY ALL ORDER BY 2,1)
 TO 'reports/clock.csv' (HEADER);
