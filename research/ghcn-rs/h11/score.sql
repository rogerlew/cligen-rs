SET threads=1;
SELECT IF(count(*)=(SELECT count(*) FROM expected) AND count(*)=count(DISTINCT (station,idx,element)) AND
count(actual)=count(*) AND bool_and(isfinite(actual) AND IF(element='relative_humidity',actual BETWEEN 0 AND 100,actual BETWEEN -100 AND 65)),
'ok',error('answer values')) FROM actual;
CREATE TEMP TABLE labels AS SELECT * FROM expected JOIN actual USING(station,idx,element);
COPY (SELECT sha256(string_agg(concat_ws('/',station,idx,element,actual), '|' ORDER BY station,idx,element)) AS sha256 FROM labels) TO 'answers.csv' (header);
SELECT IF(count(*)=(SELECT count(*) FROM expected),'ok',error('answer keys')) FROM labels;
CREATE TEMP TABLE losses AS
SELECT CASE WHEN role='dev' THEN 'outside' WHEN arm='HV13' THEN 'outage' ELSE 'covered' END cohort,
station,method,idx,w,IF(element='relative_humidity','rh','td') AS metric,actual,
IF(element='relative_humidity',rh,td)-actual AS err,
floor((idx+8+offset_hours)/24.0)::INT AS local_day,
(rh>=99)::INT-(actual>=99)::INT AS sat_err
FROM labels JOIN predictions USING(station,idx) JOIN sites USING(station)
WHERE arm='HV14' OR role='test';
SELECT IF(count(*)=4*(89286+81921+66596+59250) AND count(*)=count(DISTINCT (cohort,station,method,idx,metric)),
'ok',error('unpaired predictions')) FROM losses;
-- On full reference days, the mean difference equals the sum of hidden
-- errors divided by 24 because every visible report is preserved.
CREATE TEMP TABLE counts AS SELECT station,floor((idx+8+offset_hours)/24.0)::INT local_day,
count(*) AS hours,count(rh) AS vrh,count(td) AS vtd FROM visible JOIN sites USING(station) GROUP BY station,local_day;
CREATE TEMP TABLE daily AS SELECT cohort,station,method,local_day,metric,sum(err)/24.0 AS err
FROM losses JOIN counts USING(station,local_day)
WHERE hours=24 GROUP BY cohort,station,method,local_day,metric
HAVING count(*)+max(IF(metric='rh',vrh,vtd))=24;
CREATE TEMP TABLE samples AS
SELECT cohort,station,method,w,metric,err FROM losses
UNION ALL SELECT cohort,station,method,w,'saturation',sat_err FROM losses WHERE metric='rh'
UNION ALL SELECT cohort,station,method,NULL,'daily_'||metric,err FROM daily;
-- The same 48 test stations enter the two grid scenarios. Outside
-- stations appear once in each combined comparison.
CREATE TEMP TABLE observations AS FROM samples
UNION ALL SELECT 'natural',station,method,w,metric,err FROM samples WHERE cohort<>'outage'
UNION ALL SELECT 'grid_off',station,method,w,metric,err FROM samples WHERE cohort<>'covered'
UNION ALL SELECT IF(returning_site,'outside_repeat','outside_new'),station,method,w,metric,err
FROM samples JOIN roster USING(station) WHERE cohort='outside';
CREATE TEMP TABLE scores AS SELECT cohort,method,coalesce(station,w||'h','all') AS group_id,metric,
count(*) AS n,avg(err) AS bias,avg(abs(err)) AS mae,sqrt(avg(err*err)) AS rmse
FROM observations GROUP BY GROUPING SETS ((cohort,method,station,metric),(cohort,method,w,metric),(cohort,method,metric))
HAVING grouping(w)=1 OR w IS NOT NULL;
COPY (SELECT cohort,method,group_id,metric,n,round(bias,9) bias,round(mae,9) mae,round(rmse,9) rmse
FROM scores ORDER BY cohort,method,group_id,metric) TO 'scores.csv' (header);
CREATE TEMP TABLE paired AS SELECT x.cohort,x.metric,x.group_id station,x.n,x.mae AS h11,
 y.method AS control,y.mae AS baseline,x.mae-y.mae AS delta,
 row_number() OVER (PARTITION BY x.cohort,x.metric,y.method ORDER BY x.group_id)-1 AS idx
FROM scores x JOIN sites ON x.group_id=station
JOIN scores y ON (x.cohort,x.group_id,x.metric,x.n)=(y.cohort,y.group_id,y.metric,y.n)
WHERE x.method=11 AND y.method IN (6,9,10);
CREATE TEMP TABLE estimates AS SELECT cohort,metric,control,count(*) AS sites,sum(n) AS cases,
avg(h11) AS h11,avg(baseline) AS baseline,avg(delta) AS delta,
countif(delta<0) wins,countif(delta=0) ties,countif(delta>0) losses
FROM paired GROUP BY cohort,metric,control;
SELECT IF(count(*)=105 AND bool_and(sites=CASE cohort
 WHEN 'outside' THEN 16 WHEN 'outside_repeat' THEN 10 WHEN 'outside_new' THEN 6
 WHEN 'natural' THEN IF(metric LIKE '%td',59,64) WHEN 'grid_off' THEN IF(metric LIKE '%td',59,64)
 ELSE IF(metric LIKE '%td',43,48) END
 AND cases=(SELECT n FROM scores s WHERE s.cohort=e.cohort AND s.metric=e.metric AND method=11 AND group_id='all')
 AND (control<>10 OR cohort IN ('outage','grid_off') OR ties=sites)),
 'ok',error('incomplete pairing or unexpected policy change')) FROM estimates e;
-- Resample whole stations and share identical draws across controls.
CREATE TEMP TABLE draws AS SELECT cohort,metric,b,j,('0x'||left(sha256(concat_ws('/',20261228,b,j)),15))::BIGINT%sites AS idx
FROM estimates CROSS JOIN range(10000) r(b) CROSS JOIN range(64) s(j)
WHERE control=10 AND j<sites AND metric IN ('rh','td');
SELECT IF(count(*)=14 AND bool_and(n>IF(cohort='outside_new',8000,9900)),'ok',error('repeated bootstrap')) FROM
(SELECT cohort,metric,count(DISTINCT positions) n FROM
(SELECT cohort,metric,b,list(idx ORDER BY j) positions FROM draws GROUP BY cohort,metric,b) GROUP BY cohort,metric);
CREATE TEMP TABLE limits AS
SELECT cohort,metric,control,quantile_cont(d,0.025) AS lower95,quantile_cont(d,0.975) AS upper95
FROM (SELECT cohort,metric,control,b,avg(delta) AS d FROM draws JOIN paired USING(cohort,metric,idx)
GROUP BY cohort,metric,control,b) GROUP BY cohort,metric,control;
COPY (SELECT cohort,metric,sites,cases,control,round(baseline,6) AS baseline,round(h11,6) AS h11,
round(delta,6) delta,round(lower95,6) lower95,round(upper95,6) upper95,wins,ties,losses
FROM estimates LEFT JOIN limits USING(cohort,metric,control) ORDER BY cohort,metric,control)
TO 'summary.csv' (header);
