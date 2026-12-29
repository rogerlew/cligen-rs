.bail on
SET threads=2;
SET memory_limit='1450MB';
-- Review flags are from the restored run. Use them for descriptive summaries only.
CREATE TEMP TABLE scores AS SELECT sid,t,grade,truth,route,s7,s8
 FROM 'key/*.parquet' JOIN 's8/*.parquet' USING(sid,t)
 JOIN (SELECT sid,t,s7 FROM 'pred/*.parquet') USING(sid,t);
COPY (SELECT grade,count(*) AS hours,countif(s7<>s8) AS changed,
 round(avg(abs(s7-truth)),6) AS s7_mae,round(avg(abs(s8-truth)),6) AS s8_mae
 FROM scores GROUP BY grade ORDER BY grade DESC) TO 'reports/all-hours.csv' (HEADER);
CREATE TEMP TABLE tagged AS SELECT sid,t//24 AS day,grade,route,truth,review,
 abs(s7-truth) AS a,abs(s8-truth) AS b,if(state='AK','AK','CONUS') AS region
 FROM (FROM scores WHERE route>0) JOIN 'stations.parquet' USING(sid)
 JOIN (SELECT sid,t,temp,review FROM read_parquet(getvariable('filled'))) USING(sid,t)
 WHERE temp=truth;
SELECT if(count(*)=(SELECT count(*) FROM scores WHERE route>0),'pass',error('restored review join')) AS checked FROM tagged;
COPY (SELECT grade,region,route>=4 AS admitted,review,count(*) AS hours,
 count(DISTINCT sid) AS sites,count(DISTINCT (sid,day)) AS dates,
 round(avg(a),6) AS s7_mae,round(avg(b),6) AS s8_mae,
 countif(a>10) AS s7_over10,countif(b>10) AS s8_over10,
 count(DISTINCT sid) FILTER(b>10) AS sites_over10,count(DISTINCT (sid,day)) FILTER(b>10) AS dates_over10,
 countif(a<=10 AND b>10) AS new_over10,countif(a>10 AND b<=10) AS resolved_over10,
 round(max(b),4) AS worst FROM tagged GROUP BY 1,2,3,4 ORDER BY 1 DESC,2,3,4)
 TO 'reports/tails.csv' (HEADER);
