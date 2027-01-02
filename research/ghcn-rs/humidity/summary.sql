SET threads=1;
CREATE TEMP TABLE scores AS FROM 'scores.csv';
CREATE TEMP TABLE sites AS FROM 'sites.csv';
SELECT IF(count(*)=20 AND bool_and(rh=53578 AND td=21418 AND vp=21418 AND wet=3461 AND paired=53576),
'ok',error('unmatched hours')) AS audit FROM
(SELECT mask,method,max(n) FILTER(metric='rh') rh,max(n) FILTER(metric='td') td,
max(n) FILTER(metric='vpd') vp,max(n) FILTER(metric='wet_rh') wet,max(n) FILTER(metric='paired_rh') paired
FROM scores WHERE group_id='all' AND mask IN ('C','D') GROUP BY mask,method);
CREATE TEMP TABLE losses AS
SELECT mask,method,station,state NOT IN ('AK','HI') covered,
 max(mae) FILTER(metric=IF(mask='C','paired_rh','rh')) AS rh,
 max(mae) FILTER(metric='td') AS td, max(mae) FILTER(metric='daily_td') AS daily_td,
 max(mae) FILTER(metric='vpd') AS vpd, max(mae) FILTER(metric='rh_range') AS rh_range,
 max(mae) FILTER(metric='t') AS t,max(mae) FILTER(metric='tmin') AS tmin,max(mae) FILTER(metric='tmax') AS tmax
FROM scores JOIN sites ON group_id=station WHERE mask IN ('C','D') GROUP BY mask,method,station,state;
CREATE TEMP TABLE summary AS
SELECT x.mask,cohort,x.method,count(x.rh) AS stations,count(x.td) AS td_sites,
round(avg(x.rh),6) rh,round(avg(x.td),6) td,round(avg(x.daily_td),6) daily_td,
round(avg(x.vpd),6) vpd,round(avg(x.rh_range),6) rh_range,round(avg(x.t),6) air,
round(avg(x.tmin),6) tmin,round(avg(x.tmax),6) tmax,
countif(x.rh<y.rh) wins_vs_h6,countif(x.rh=y.rh) ties_vs_h6
FROM losses x JOIN losses y ON x.mask=y.mask AND x.station=y.station AND y.method='H6'
CROSS JOIN (VALUES ('all'),('covered'),('outside')) AS g(cohort)
WHERE cohort='all' OR (cohort='covered')=x.covered
GROUP BY x.mask,x.method,cohort;
SELECT IF(count(*)=60 AND bool_and(stations=CASE cohort WHEN 'covered' THEN 38 WHEN 'outside' THEN 9 ELSE 47 END AND
td_sites=CASE cohort WHEN 'covered' THEN 15 WHEN 'outside' THEN 3 ELSE 18 END),'ok',error('unmatched sites')) AS paired FROM summary;
COPY (FROM summary ORDER BY mask,cohort,method) TO 'summary.csv' (HEADER);
