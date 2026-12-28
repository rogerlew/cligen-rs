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
SELECT IF(count(*)=6*(70008+69972+52478+52445) AND count(*)=count(DISTINCT (cohort,station,method,idx,metric)),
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
UNION ALL SELECT IF(returning_site,'outage_return','primary'),station,method,w,metric,err FROM samples JOIN roster USING(station) WHERE cohort='outage'
UNION ALL SELECT 'natural',station,method,w,metric,err FROM samples WHERE cohort<>'outage'
UNION ALL SELECT 'grid_off',station,method,w,metric,err FROM samples WHERE cohort<>'covered';
CREATE TEMP TABLE scores AS SELECT cohort,method,coalesce(station,w||'h','all') AS group_id,metric,
count(*) AS n,avg(err) AS bias,avg(abs(err)) AS mae,sqrt(avg(err*err)) AS rmse
FROM observations GROUP BY GROUPING SETS ((cohort,method,station,metric),(cohort,method,w,metric),(cohort,method,metric))
HAVING grouping(w)=1 OR w IS NOT NULL;
COPY (SELECT cohort,method,group_id,metric,n,round(bias,9) bias,round(mae,9) mae,round(rmse,9) rmse
FROM scores ORDER BY cohort,method,group_id,metric) TO 'scores.csv' (header);
CREATE TEMP TABLE paired AS SELECT x.cohort,x.metric,x.group_id station,x.n,x.mae AS h13,
 y.method AS control,y.mae AS baseline,x.mae-y.mae AS delta,
 row_number() OVER (PARTITION BY x.cohort,x.metric,y.method ORDER BY x.group_id)-1 AS idx
FROM scores x JOIN sites ON x.group_id=station
JOIN scores y ON (x.cohort,x.group_id,x.metric,x.n)=(y.cohort,y.group_id,y.metric,y.n)
WHERE x.method=13 AND y.method IN (6,9,10,11,12);
CREATE TEMP TABLE estimates AS SELECT cohort,metric,control,count(*) AS sites,sum(n) AS cases,
avg(h13) AS h13,avg(baseline) AS baseline,avg(delta) AS delta,
countif(delta<0) wins,countif(delta=0) ties,countif(delta>0) losses
FROM paired GROUP BY cohort,metric,control;
SELECT IF(count(*)=175 AND bool_and(sites=CASE cohort WHEN 'primary' THEN 18 WHEN 'outage_return' THEN 30 WHEN 'outside' THEN 16
 WHEN 'natural' THEN 64 WHEN 'grid_off' THEN 64 ELSE 48 END
 AND cases=(SELECT n FROM scores s WHERE s.cohort=e.cohort AND s.metric=e.metric AND method=13 AND group_id='all')
 AND (cohort<>'covered' OR control=6 OR ties=sites)),
 'ok',error('incomplete pairing or changed covered policy')) FROM estimates e;
-- Resample whole stations and share identical draws across controls.
CREATE TEMP TABLE draws AS SELECT cohort,metric,b,j,('0x'||left(sha256(concat_ws('/',20261228,b,j)),15))::BIGINT%sites AS idx
FROM estimates CROSS JOIN range(10000) r(b) CROSS JOIN range(64) s(j)
WHERE control=10 AND j<sites AND metric IN ('rh','td');
SELECT IF(count(*)=14 AND min(n)>9900,'ok',error('repeated bootstrap')) FROM
(SELECT cohort,metric,count(DISTINCT positions) n FROM
(SELECT cohort,metric,b,list(idx ORDER BY j) positions FROM draws GROUP BY cohort,metric,b) GROUP BY cohort,metric);
CREATE TEMP TABLE limits AS
SELECT cohort,metric,control,quantile_cont(d,0.025) AS lower95,quantile_cont(d,0.975) AS upper95
FROM (SELECT cohort,metric,control,b,avg(delta) AS d FROM draws JOIN paired USING(cohort,metric,idx)
GROUP BY cohort,metric,control,b) GROUP BY cohort,metric,control;
COPY (SELECT cohort,metric,sites,cases,control,round(baseline,6) AS baseline,round(h13,6) AS h13,
round(delta,6) delta,round(lower95,6) lower95,round(upper95,6) upper95,wins,ties,losses
FROM estimates LEFT JOIN limits USING(cohort,metric,control) ORDER BY cohort,metric,control)
TO 'summary.csv' (header);

-- Separate nominal width, observable duration and distance to either
-- visible anchor. Censored runs have only one observed boundary at most.
CREATE TEMP TABLE split_losses AS FROM losses
UNION ALL SELECT IF(returning_site,'outage_return','primary'),x.* EXCLUDE(cohort) FROM losses x JOIN roster USING(station) WHERE cohort='outage';
CREATE TEMP TABLE durations AS SELECT cohort,station,method,metric,w,abs(err) ae,short,
 CASE WHEN span IS NULL THEN 'censored' WHEN short THEN '01-06'
 WHEN span<=24 THEN '07-24' WHEN span<=168 THEN '025-168' ELSE '169+' END AS length_bin,
 CASE WHEN span IS NULL THEN 'censored' WHEN short THEN 'short'
 WHEN distance<=6 THEN 'long_edge' ELSE 'long_interior' END AS position
FROM split_losses JOIN runs USING(station,idx);
CREATE TEMP TABLE groups_by_site AS
SELECT cohort,station,method,metric,kind,band,count(*) AS n,sum(ae) AS total,avg(ae) AS mae,countif(short) AS short_hours
FROM durations CROSS JOIN LATERAL (VALUES ('width',w||'h'),('length',length_bin),('position',position)) g(kind,band)
GROUP BY cohort,station,method,metric,kind,band;
CREATE TEMP TABLE bins AS SELECT x.cohort,x.metric,x.kind,x.band,x.method,count(*) AS sites,sum(x.n) AS hours,
 sum(x.short_hours) AS short_hours,round(sum(x.total)/sum(x.n),6) AS pooled,
 round(avg(x.mae),6) AS station_mae,countif(x.mae<y.mae) AS wins_vs_h6,countif(x.mae=y.mae) AS ties_vs_h6
FROM groups_by_site x JOIN groups_by_site y USING(cohort,metric,kind,band,station,n)
WHERE y.method=6 GROUP BY x.cohort,x.metric,x.kind,x.band,x.method;
SELECT IF(count(*)=180 AND bool_and(n=(SELECT s.n FROM scores s
WHERE s.cohort=b.cohort AND s.metric=b.metric AND s.method=b.method AND group_id='all')),
'ok',error('gap diagnostics')) FROM
(SELECT cohort,metric,method,kind,sum(hours) AS n FROM bins GROUP BY cohort,metric,method,kind) b;
COPY (FROM bins ORDER BY cohort,metric,kind,band,method) TO 'duration.csv' (header);

-- Interior pairs must be consecutive hidden reports in the same run.
-- At each observed endpoint the measured report has zero prediction error.
CREATE TEMP TABLE path AS
SELECT x.*,wt,l,r FROM split_losses x JOIN weights USING(station,idx)
WHERE cohort<>'covered' AND arm=IF(cohort='outside','HV14','HV13') AND span>0;
CREATE TEMP TABLE steps AS
SELECT cohort,station,method,metric,'transition' AS zone,a.idx AS first_idx,
 b.actual-a.actual AS observed,b.err-a.err AS diff
FROM (SELECT *,idx+1 AS next_idx FROM path) a JOIN (SELECT *,idx AS next_idx FROM path) b USING(cohort,station,method,metric,l,r,next_idx)
WHERE b.idx=a.idx+1 AND a.wt<>b.wt
UNION ALL
SELECT cohort,x.station,method,metric,'boundary',least(x.idx,v.idx),
 sign(x.idx-v.idx)*(actual-IF(metric='rh',v.rh,v.td)),sign(x.idx-v.idx)*err
FROM path x CROSS JOIN LATERAL (VALUES (x.l),(x.r)) endpoint(j) JOIN visible v ON x.station=v.station AND v.idx=j AND abs(v.idx-x.idx)=1
WHERE IF(metric='rh',v.rh,v.td) IS NOT NULL;
SELECT IF(count(*)>0 AND bool_and(n=6 AND k=6 AND lo=hi AND finite),'ok',error('unpaired steps')) FROM
(SELECT cohort,station,metric,zone,first_idx,count(*) n,count(DISTINCT method) k,min(observed) lo,max(observed) hi,
 bool_and(isfinite(diff)) finite FROM steps GROUP BY ALL);
CREATE TEMP TABLE changes AS
SELECT cohort,station,method,metric,zone,count(*) n,avg(abs(diff)) AS mae FROM steps GROUP BY ALL;
COPY (SELECT * EXCLUDE(mae),round(mae,9) mae FROM changes ORDER BY cohort,metric,zone,station,method) TO 'changes.csv' (header);
CREATE TEMP TABLE continuity AS
WITH pooled AS (
 SELECT cohort,metric,zone,method,count(*) AS pairs,avg(abs(diff)) AS pooled_mae,
 quantile_cont(abs(observed),0.95) AS observed_p95,quantile_cont(abs(observed+diff),0.95) AS predicted_p95
 FROM steps GROUP BY ALL
), grouped AS (
 SELECT cohort,metric,zone,x.method,count(*) AS sites,avg(x.mae) AS station_mae,
 countif(x.mae<y.mae) wins_vs_h12,countif(x.mae=y.mae) ties_vs_h12
 FROM changes x JOIN changes y USING(cohort,metric,zone,station,n) WHERE y.method=12 GROUP BY ALL
)
SELECT cohort,metric,zone,method,sites,pairs,round(station_mae,6) AS station_mae,round(pooled_mae,6) AS pooled_mae,
 round(observed_p95,6) observed_p95,round(predicted_p95,6) predicted_p95,wins_vs_h12,ties_vs_h12
FROM pooled JOIN grouped USING(cohort,metric,zone,method);
SELECT IF(count(*)=96 AND bool_and(pairs>=sites),'ok',error('continuity coverage')) FROM continuity;
COPY (FROM continuity ORDER BY cohort,metric,zone,method) TO 'continuity.csv' (header);
