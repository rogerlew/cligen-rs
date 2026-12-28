-- Paired daily losses, station resampling within each comparison.
SET threads=1;
CREATE TEMP TABLE scores AS FROM 'scores.csv';
CREATE TEMP TABLE station_loss AS
SELECT station,covered,method,avg(mae) AS loss,max(mae) FILTER(metric='tmin') AS low,
       max(mae) FILTER(metric='tmax') AS high
FROM scores JOIN 'audit.csv' ON group_id=station
WHERE metric IN ('tmin','tmax') AND n=days
GROUP BY station,covered,method HAVING count(*)=2 AND count(DISTINCT metric)=2;
SELECT IF(count(*)=384,'ok',error('incomplete site pairing')) FROM station_loss;
CREATE TEMP TABLE paired AS
SELECT cohort,x.station,x.method,x.low,x.high,x.loss,x.loss-y.loss AS delta,
       row_number() OVER (PARTITION BY cohort,x.method ORDER BY x.station)-1 AS idx
FROM station_loss x JOIN station_loss y ON x.station=y.station AND y.method='V8'
CROSS JOIN (VALUES ('covered'),('outside'),('all')) g(cohort)
WHERE cohort='all' OR (cohort='covered' AND x.covered) OR (cohort='outside' AND NOT x.covered);
CREATE TEMP TABLE hourly AS
SELECT a.group_id cohort,a.method,a.n AS hours,a.mae AS hourly,a.mae-b.mae AS h_delta
FROM scores a JOIN scores b USING(group_id,metric,n)
WHERE a.metric='hourly' AND a.group_id IN ('covered','outside','all') AND b.method='V8';
CREATE TEMP TABLE estimates AS
SELECT cohort,method,count(*) AS sites,avg(low) AS tmin,avg(high) AS tmax,avg(loss) AS joint,avg(delta) AS delta,
       countif(delta<0) AS wins,countif(delta=0) AS ties,countif(delta>0) AS losses
FROM paired GROUP BY cohort,method;
-- Fixed seed 20261228, sample station pairs with replacement. The same
-- station draws are used for all methods within a cohort.
CREATE TEMP TABLE draws AS SELECT cohort,b,j,('0x'||left(sha256(concat_ws('/',20261228,b,j)),15))::BIGINT%sites AS idx
FROM (SELECT DISTINCT cohort,sites FROM estimates) g CROSS JOIN range(10000) r(b)
CROSS JOIN range(64) s(j) WHERE j<sites;
SELECT IF(count(*)=3 AND min(n)>9900,'ok',error('repeated station draws')) FROM
(SELECT cohort,count(DISTINCT positions) n FROM
 (SELECT cohort,b,list(idx ORDER BY idx) positions FROM draws GROUP BY cohort,b) GROUP BY cohort);
CREATE TEMP TABLE intervals AS
SELECT cohort,method,quantile_cont(d,0.025) AS lower95,quantile_cont(d,0.975) AS upper95
FROM (SELECT cohort,method,b,avg(delta) AS d FROM draws JOIN paired USING(cohort,idx)
      GROUP BY cohort,method,b)
GROUP BY cohort,method;
CREATE TEMP TABLE result AS
SELECT cohort,method,sites,hours,round(tmin,6) AS tmin,round(tmax,6) AS tmax,round(joint,6) AS joint,
       round(delta,6) AS delta,round(lower95,6) AS lower95,round(upper95,6) AS upper95,wins,ties,losses,
       round(hourly,6) AS hourly,round(h_delta,6) AS hourly_delta
FROM estimates JOIN intervals USING(cohort,method) JOIN hourly USING(cohort,method);
SELECT IF(count(*)=18 AND bool_and(sites=CASE cohort WHEN 'all' THEN 64 WHEN 'covered' THEN 48 ELSE 16 END)
AND bool_and(hours=(SELECT sum(hidden) FROM 'audit.csv' WHERE cohort='all' OR (cohort='covered')=covered)),
'ok',error('score coverage')) FROM result;
COPY (FROM result ORDER BY cohort,method) TO 'summary.csv' (header);
