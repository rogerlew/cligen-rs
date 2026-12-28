-- Run in a new replay directory, with the frozen preflight and diagnostic scores.
SET threads=1;
CREATE TEMP TABLE s AS FROM read_csv('hybrid-score.csv');
CREATE TEMP TABLE cases AS FROM read_csv('temperature-preflight.csv');
CREATE TEMP TABLE sites AS
SELECT station, covered, method, avg(mae) AS loss,
       max(mae) FILTER(metric='tmin') AS low, max(mae) FILTER(metric='tmax') AS high
FROM s JOIN cases ON group_id=station
WHERE metric IN ('tmin','tmax') AND n=scored_days
GROUP BY station, covered, method HAVING count(*)=2 AND count(DISTINCT metric)=2;
CREATE TEMP TABLE pairs AS
SELECT cohort, x.method, baseline, count(*) AS sites, avg(x.low) AS tmin,
       avg(x.high) AS tmax, avg(x.loss) AS joint, avg(x.loss-y.loss) AS delta,
       countif(x.loss<y.loss) AS wins, countif(x.loss=y.loss) AS ties,
       countif(x.loss>y.loss) AS losses
FROM sites x CROSS JOIN (VALUES ('all','T13'),('covered','T8'),('outside','T7')) AS g(cohort,baseline)
JOIN sites y ON x.station=y.station AND y.method=baseline
WHERE (cohort='all' AND x.method IN ('T6','T7','T12','T13'))
   OR (cohort='covered' AND x.covered) OR (cohort='outside' AND NOT x.covered)
GROUP BY cohort,x.method,baseline;
SELECT IF(count(*)=17 AND bool_and(sites=CASE cohort WHEN 'all' THEN 50 WHEN 'covered' THEN 41 ELSE 9 END),
          'ok',error('unpaired stations')) AS paired FROM pairs;
SELECT IF(count(*)=16 AND bool_and(n=CASE group_id WHEN 'covered' THEN 48367 WHEN 'outside' THEN 9352 ELSE 57719 END),
          'ok',error('wrong hourly population')) AS hours
FROM s WHERE group_id IN ('all','covered','outside') AND metric='hourly';
COPY (SELECT cohort,method,baseline,sites,round(tmin,7) AS tmin, round(tmax,7) AS tmax,
             round(joint,7) AS joint,round(delta,7) AS delta,wins,ties,losses
FROM pairs ORDER BY cohort, joint, method) TO 'hybrid-summary.csv' (header);
