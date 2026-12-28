-- Run inside the work-package artifacts directory.
CREATE TEMP TABLE s AS FROM read_csv('temperature-score.csv');
CREATE TEMP TABLE cases AS FROM read_csv('temperature-preflight.csv');
CREATE TEMP TABLE by_site AS
SELECT station, covered, method, avg(mae) AS loss,
       max(mae) FILTER(metric='tmin') AS low, max(mae) FILTER(metric='tmax') AS high
FROM s JOIN cases ON group_id=station WHERE metric IN ('tmin','tmax')
GROUP BY station, covered, method HAVING count(*)=2;
CREATE TEMP TABLE pairs AS
SELECT cohort, x.method, count(*) AS sites, avg(x.low) AS tmin, avg(x.high) AS tmax,
       avg(x.loss) AS joint, avg(x.loss-y.loss) AS delta_t3, countif(x.loss<y.loss) AS wins_t3,
       avg(x.loss-z.loss) AS delta_t6, countif(x.loss<z.loss) AS wins_t6
FROM by_site x JOIN by_site y ON x.station=y.station AND y.method='T3'
JOIN by_site z ON x.station=z.station AND z.method='T6'
CROSS JOIN (VALUES ('all'),('covered')) AS g(cohort)
WHERE (cohort='all' AND x.method<'T8') OR (cohort='covered' AND x.covered)
GROUP BY cohort,x.method;
SELECT IF(count(*)=18 AND bool_and(sites=IF(cohort='all',50,41)), 'ok',error('unpaired scores')) AS paired FROM pairs;
COPY (SELECT cohort,method,sites,round(tmin,7) AS tmin,round(tmax,7) AS tmax,round(joint,7) AS joint,
             round(delta_t3,7) AS delta_t3,wins_t3,round(delta_t6,7) AS delta_t6,wins_t6
FROM pairs ORDER BY cohort, joint) TO 'temperature-summary.csv' (header);
