-- Descriptive post-lock diagnostic. No observation values are needed.
-- Compare partial and all-off temperature steps on the primary switch keys.
SET threads=1;
CREATE TEMP TABLE path AS
SELECT station,idx,air_off,p.t-b.t AS spread
FROM predictions p JOIN predictions b USING(station,idx,method)
JOIN schedule USING(station,idx) JOIN expected USING(station,idx)
WHERE p.arm='HV15' AND b.arm='HV13' AND p.method=13 AND element='temperature';
CREATE TEMP TABLE jumps AS
SELECT station,IF(air_off,'loss','return') AS direction,abs(spread-last_spread) AS change
FROM (SELECT *,lag(idx) OVER win AS prior_idx,lag(air_off) OVER win AS prior_off,
 lag(spread) OVER win AS last_spread FROM path WINDOW win AS (PARTITION BY station ORDER BY idx))
WHERE idx=prior_idx+1 AND air_off<>prior_off;
SELECT IF(count(*)=299 AND count(DISTINCT station)=44,'ok',error('switch pairs')) FROM jumps;
COPY (SELECT coalesce(direction,'all') AS direction,count(*) pairs,
 round(median(change),6) AS p50_c,round(quantile_cont(change,0.95),6) AS p95_c,
 countif(change>=1) AS at_least_one_c,countif(change>=2) AS at_least_two_c
FROM jumps GROUP BY GROUPING SETS ((direction),()) ORDER BY 1) TO 'disagreement.csv' (header);
