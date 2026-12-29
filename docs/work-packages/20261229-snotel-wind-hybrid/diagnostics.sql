.bail on
-- Supplemental checks. Run from artifacts/ with the original wind.duckdb open read-only.
SET threads=2;
SET memory_limit='1200MB';
CREATE TEMP TABLE width AS SELECT 'check' AS cohort,* FROM 'check/width.csv'
 UNION ALL SELECT 'select' AS cohort,* FROM 'select/width.csv';
CREATE TEMP TABLE pooled AS SELECT 'check' AS cohort,* FROM 'check/pooled.csv'
 UNION ALL SELECT 'select' AS cohort,* FROM 'select/pooled.csv';
WITH t AS (SELECT cohort,budget,model,sum(hours) AS n,weighted_avg(mae,hours) AS speed,
 sqrt(weighted_avg(rmse^2,hours)) AS vector FROM width GROUP BY ALL)
 SELECT if(count(*)=80 AND countif(hours<>n OR abs(speed-mae)>0.000002 OR abs(vector-rmse)>0.000002)=0,
 'pass',error('score reconciliation')) AS pooled FROM t JOIN pooled USING(cohort,budget,model);
COPY (WITH groups AS (SELECT cohort,budget,model,region AS category,hours,mae,rmse FROM width
 UNION ALL SELECT cohort,budget,model,if(peers,'peers','alone'),hours,mae,rmse FROM width)
 SELECT cohort,budget,model,category,sum(hours) AS hours,round(weighted_avg(mae,hours),5) AS mae,
 round(sqrt(weighted_avg(rmse^2,hours)),5) AS rmse FROM groups GROUP BY ALL ORDER BY 1,2,3,4)
 TO 'strata.csv' (HEADER);
-- Actual interior speed gaps. Estimate opportunity, never imputation accuracy.
CREATE TEMP TABLE x AS SELECT sid,t,qs,qd,qs>0 AND (speed=0 OR qd>0) AS usable,
 countif(usable) OVER(PARTITION BY sid ORDER BY t ROWS BETWEEN UNBOUNDED PRECEDING AND CURRENT ROW) AS n
 FROM samples JOIN stations USING(sid) WHERE t>=s_first AND t<s_stop;
CREATE TEMP TABLE gaps AS WITH missing AS (
 SELECT sid,t,qd,t-row_number() OVER(PARTITION BY sid ORDER BY t) AS grp FROM x WHERE qs=0),
 blocks AS (SELECT sid,grp,min(t) AS a,max(t)+1 AS b,countif(qd>0) AS reported_dirs FROM missing GROUP BY sid,grp)
 SELECT g.sid,g.a,g.b,g.reported_dirs,b-a AS width,l.n-1 AS budget,l.usable AND r.usable AS anchored,reported_dirs=0 AS both_missing
 FROM blocks g JOIN x l ON l.sid=g.sid AND l.t=g.a-1 JOIN x r ON r.sid=g.sid AND r.t=g.b;
SELECT if(sum(width)=524270,'pass',error('incomplete archive gap inventory')) AS gap_hours FROM gaps;
COPY (SELECT CASE WHEN NOT anchored THEN 'unanchored' WHEN budget=0 THEN '0'
 WHEN budget<6 THEN '1-5' WHEN budget=6 THEN '6' WHEN budget<24 THEN '7-23' ELSE '24+' END AS history,
 both_missing,count(DISTINCT sid) AS sites,count(*) AS gaps,sum(width) AS hours,countif(width>24) AS multiday
 FROM gaps GROUP BY 1,2 ORDER BY 1,2) TO 'opportunity.csv' (HEADER);
COPY (SELECT id,a AS first_t,b AS stop_t,width,budget,reported_dirs
 FROM gaps JOIN stations USING(sid) WHERE anchored AND budget<24 AND width>24 ORDER BY id,a)
 TO 'early_multiday.csv' (HEADER);
