.bail on
SET threads=1;
CREATE TABLE cells AS SELECT * FROM 'parameters.parquet';
SELECT IF(count(*)=count(DISTINCT (station,parameter,omit,coord))
 AND countif(support>0 AND observed>=0 AND lo>=0 AND lo<=estimate AND estimate<=hi
 AND coord BETWEEN 1 AND 12 AND
 CASE WHEN parameter IN ('mx','matched') THEN
   support<=7 AND observed+1e-10>=hourly AND abs(mx_in_h*25.4-estimate)<1e-10
 ELSE hourly IS NULL AND control BETWEEN 0 AND 1 AND hi<=1 AND observed<=1 AND
   (coord!=12 OR (lo=1 AND observed=1 AND control=1)) END)=count(*),
 'pass',error('invalid parameter')) AS bounds FROM cells;
WITH c AS (SELECT *,lag(estimate) OVER w AS prev,lag(observed) OVER w AS prior_obs,
 lag(control) OVER w AS prior_control,lag(lo) OVER w AS prior_lo,lag(hi) OVER w AS prior_hi
 FROM cells WHERE parameter IN ('timepk','ties')
 WINDOW w AS (PARTITION BY station,parameter,omit ORDER BY coord))
SELECT IF(countif(coord=1)*12=count(*) AND countif(estimate<prev OR observed<prior_obs OR
 control<prior_control OR lo<prior_lo OR hi<prior_hi)=0,'pass',error('invalid CDF')) AS timing FROM c;
WITH g AS (SELECT station,count(*) AS n,sum(support) AS years,max(support) AS longest
 FROM cells WHERE parameter='mx' AND omit=0 GROUP BY station),
 t AS (SELECT station,count(*) AS n,min(support) AS few,max(support) AS many
 FROM cells WHERE parameter IN ('timepk','ties') AND omit=0 GROUP BY station)
SELECT IF(count(*)=164 AND countif(coalesce(g.n,0)=i.cells AND coalesce(g.years,0)=i.months AND
 coalesce(g.longest,0)=i.max_years AND t.n=24 AND t.few=i.events AND t.many=i.events)=164,
 'pass',error('coverage')) AS support
 FROM 'inventory.csv' i LEFT JOIN g USING(station) LEFT JOIN t USING(station);
SELECT IF(count(*)=188 AND countif(a.observed>=b.observed AND a.estimate=b.estimate
 AND a.support=b.support AND a.hourly=b.hourly)=188,'pass',error('German grid')) AS matched
 FROM cells a JOIN cells b USING(station,omit,coord)
 WHERE a.parameter='mx' AND b.parameter='matched' AND a.omit=0;

-- Use matched Fullhart support. Also compare all MX cells to unadjusted hourly rain.
CREATE TABLE pairs AS
 SELECT *, 'paired' AS cohort FROM cells WHERE control IS NOT NULL
 UNION ALL SELECT * REPLACE(hourly AS control),'hourly' FROM cells
 WHERE hourly IS NOT NULL AND omit=0
 UNION ALL SELECT *,'years3' FROM cells WHERE hourly IS NOT NULL AND control IS NOT NULL AND support>=3 AND omit=0;
CREATE TABLE points AS SELECT panel,parameter,cohort,omit,station,state,class,coord,support,observed,
 abs(estimate-observed) AS mae,abs(control-observed) AS base_mae,
 estimate-observed AS bias,control-observed AS base_bias,
 (estimate-observed)^2 AS mse,(control-observed)^2 AS base_mse,
 (observed BETWEEN lo AND hi)::INT AS coverage,hi-lo AS width
 FROM pairs;
CREATE TABLE sites AS SELECT panel,parameter,cohort,omit,station,state,class,count(*) AS n,
 avg(COLUMNS('^(mae|base_mae|bias|base_bias|mse|base_mse|coverage|width)$'))
 FROM points GROUP BY ALL;
CREATE TABLE totals AS
 SELECT panel,parameter,cohort,omit,'site' AS weight,count(*) AS gauges,sum(n) AS entries,
 avg(COLUMNS('^(mae|base_mae|bias|base_bias|mse|base_mse|coverage|width)$')) FROM sites GROUP BY ALL
 UNION ALL
 SELECT panel,parameter,cohort,omit,'pooled',count(DISTINCT station),count(*),
 avg(COLUMNS('^(mae|base_mae|bias|base_bias|mse|base_mse|coverage|width)$')) FROM points GROUP BY ALL;
CREATE VIEW results AS SELECT * EXCLUDE(mse,base_mse),sqrt(mse) AS rmse,sqrt(base_mse) AS base_rmse,
 100*(1-mae/nullif(base_mae,0)) AS gain_pct FROM totals;
COPY (SELECT * EXCLUDE(omit) FROM results WHERE omit=0 ORDER BY panel,parameter,cohort,weight)
 TO 'metrics.csv' (HEADER);
COPY (SELECT panel,parameter,omit,gauges,entries,mae,base_mae,gain_pct FROM results
 WHERE omit!=0 AND weight='site' ORDER BY panel,parameter,omit) TO 'omit.csv' (HEADER);
CREATE TABLE gates AS
 SELECT a.panel,a.parameter,a.gauges,a.entries,a.gain_pct,b.gain_pct AS pooled_pct,
  i.low_pct,i.high_pct,a.bias,a.base_bias,abs(a.bias)<=abs(a.base_bias) AS bias_ok,
  a.gain_pct>=5 AND b.gain_pct>=0 AND i.low_pct>0 AND bias_ok AS rule_pass
 FROM results a JOIN results b USING(panel,parameter,cohort,omit)
 JOIN 'intervals.csv' i ON i.panel=a.panel AND i.parameter=a.parameter AND i.sites=a.gauges
 WHERE a.omit=0 AND a.cohort='paired' AND a.weight='site' AND b.weight='pooled';
SELECT IF(count(*)=10 AND count(rule_pass)=10,'pass',error('incomplete decisions')) AS decisions FROM gates;
COPY (SELECT *,CASE WHEN parameter IN ('timepk','ties') THEN
 bool_and(rule_pass) FILTER(parameter IN ('timepk','ties')) OVER(PARTITION BY panel)
 ELSE rule_pass END AS advance FROM gates ORDER BY panel,parameter) TO 'decisions.csv' (HEADER);
COPY (WITH sub AS (
 SELECT panel,parameter,'state' AS kind,state AS region,count(*) AS gauges,sum(n) AS entries,
 sum(mae) AS a,sum(base_mae) AS b FROM sites WHERE omit=0 AND cohort='paired' AND state!='DE' GROUP BY ALL
 UNION ALL
 SELECT panel,parameter,'class',class,count(*),sum(n),sum(mae),sum(base_mae)
 FROM sites WHERE omit=0 AND cohort='paired' GROUP BY ALL)
 SELECT panel,parameter,kind,region,gauges,entries,a/gauges AS mae,b/gauges AS base_mae,
 100*(1-a/nullif(b,0)) AS gain_pct,
 100*(1-(sum(a) OVER w-a)/nullif(sum(b) OVER w-b,0)) AS omit_gain_pct
 FROM sub WINDOW w AS (PARTITION BY panel,parameter,kind)
 ORDER BY panel,parameter,kind,region) TO 'regions.csv' (HEADER);
COPY (SELECT panel,parameter,coord,count(*) AS gauges,avg(observed) AS observed,avg(control) AS control,
 avg(estimate) AS estimate,avg(abs(estimate-observed)) AS mae,avg(abs(control-observed)) AS base_mae
 FROM cells WHERE omit=0 AND control IS NOT NULL GROUP BY ALL ORDER BY panel,parameter,coord)
 TO 'coordinates.csv' (HEADER);
