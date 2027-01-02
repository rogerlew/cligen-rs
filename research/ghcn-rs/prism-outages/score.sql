SET threads=1;
SELECT IF(count(*)=(SELECT count(*) FROM expected) AND count(*)=count(DISTINCT (station,idx,element)) AND
count(actual)=count(*) AND bool_and(isfinite(actual) AND IF(element='relative_humidity',actual BETWEEN 0 AND 100,actual BETWEEN -100 AND 65)),
'ok',error('answer values')) FROM actual;
CREATE TEMP TABLE labels AS SELECT * FROM expected JOIN actual USING(station,idx,element);
COPY (SELECT sha256(string_agg(concat_ws('/',station,idx,element,actual), '|' ORDER BY station,idx,element)) AS sha256 FROM labels) TO 'answers.csv' (header);
SELECT IF(count(*)=(SELECT count(*) FROM expected),'ok',error('answer keys')) FROM labels;
CREATE TEMP TABLE hourly AS
SELECT station,idx,day_id,air_off,moisture_off,
 CASE WHEN method=11 THEN 'partial11' WHEN arm='HV14' THEN 'intact'
 WHEN arm='HV13' THEN 'off' ELSE 'partial' END AS model,
 CASE element WHEN 'temperature' THEN 'air' WHEN 'relative_humidity' THEN 'rh' ELSE 'td' END AS metric,
 actual,CASE metric WHEN 'air' THEN t WHEN 'rh' THEN rh ELSE td END AS estimate
FROM labels JOIN predictions USING(station,idx) JOIN schedule USING(station,idx)
WHERE method=13 OR (arm='HV15' AND method=11);
SELECT IF(count(*)=4*(39922+39922+39908) AND count(*)=count(DISTINCT (station,idx,model,metric))
 AND count(estimate)=count(*),'ok',error('forecast keys')) FROM hourly;
-- Only consecutive hidden pairs. The direction is from earlier to later.
CREATE TEMP TABLE steps AS
WITH ordered AS (
 SELECT *,lag(idx) OVER win AS prev,lag(air_off) OVER win AS old_air,
 lag(moisture_off) OVER win AS old_dew,actual-lag(actual) OVER win AS obs,
 estimate-lag(estimate) OVER win AS pred
 FROM hourly WINDOW win AS (PARTITION BY station,metric,model ORDER BY idx)
)
SELECT station,metric,model,idx,IF(air_off<>old_air,'air_switch','moisture_switch') AS zone,
 IF(IF(air_off<>old_air,air_off,moisture_off),'loss','return') AS direction,obs,pred,
 air_off<>old_air AND moisture_off<>old_dew AS overlap
FROM ordered WHERE idx=prev+1 AND (air_off<>old_air OR moisture_off<>old_dew);
SELECT IF(count(*)>0 AND countif(overlap)=0 AND bool_and(isfinite(obs) AND isfinite(pred)),
 'ok',error('ambiguous switch')) FROM steps;
CREATE TEMP TABLE reports AS
SELECT station,(idx+8+offset_hours)//24 AS day_id,count(*) AS hours,
 count(t) nt,count(rh) nrh,count(td) ntd,min(t) lo,max(t) hi
FROM visible JOIN sites USING(station) GROUP BY ALL;
CREATE TEMP TABLE complete AS
SELECT station,day_id,model,metric,avg(estimate-actual)*count(*)/24 AS mean_err,
 least(min(estimate),min(lo))-least(min(actual),min(lo)) AS min_err,
 greatest(max(estimate),max(hi))-greatest(max(actual),max(hi)) AS max_err
FROM hourly JOIN reports USING(station,day_id)
WHERE hours=24 GROUP BY station,day_id,model,metric
HAVING count(*)+max(CASE metric WHEN 'air' THEN nt WHEN 'rh' THEN nrh ELSE ntd END)=24;
CREATE TEMP TABLE cases AS
SELECT station,model,metric,'hourly' AS zone,'all' AS direction,idx,actual AS obs,estimate AS pred FROM hourly
UNION ALL SELECT station,model,metric,'hourly',CASE WHEN moisture_off THEN 'both_off'
 WHEN air_off THEN 'air_off' ELSE 'both_on' END,idx,actual,estimate FROM hourly
UNION ALL SELECT station,model,metric,zone,direction,idx,obs,pred FROM steps
UNION ALL SELECT station,model,metric,zone,'all',idx,obs,pred FROM steps
UNION ALL SELECT station,model,metric,'daily','all',day_id,NULL,mean_err FROM complete WHERE metric<>'air'
UNION ALL SELECT station,model,'tmin','daily','all',day_id,NULL,min_err FROM complete WHERE metric='air'
UNION ALL SELECT station,model,'tmax','daily','all',day_id,NULL,max_err FROM complete WHERE metric='air';
SELECT IF(bool_and(n=4 AND k=4 AND lo IS NOT DISTINCT FROM hi),'ok',error('unpaired cases')) FROM
 (SELECT station,metric,zone,direction,idx,count(*) n,count(DISTINCT model) k,min(obs) lo,max(obs) hi FROM cases GROUP BY ALL);
CREATE TEMP TABLE scores AS SELECT station,model,metric,zone,direction,count(*) AS n,
 avg(abs(pred-coalesce(obs,0)) ORDER BY idx) AS mae,avg(pred-coalesce(obs,0) ORDER BY idx) AS bias
FROM cases GROUP BY ALL;
COPY (SELECT * EXCLUDE(mae,bias),round(mae,9) mae,round(bias,9) bias
 FROM scores ORDER BY zone,direction,metric,model,station) TO 'scores.csv' (header);
CREATE TEMP TABLE results AS
WITH totals AS (
 SELECT model,metric,zone,direction,count(*) sites,sum(n) pairs,avg(mae) AS mae,avg(bias) AS bias
 FROM scores GROUP BY ALL
), jumps AS (
 SELECT model,metric,zone,direction,quantile_cont(abs(obs),0.95) obs95,quantile_cont(abs(pred),0.95) pred95
 FROM cases WHERE zone IN ('air_switch','moisture_switch') GROUP BY ALL
)
SELECT zone,direction,metric,model,sites,pairs AS cases,round(mae,6) mae,round(bias,6) bias,
 round(obs95,6) obs95,round(pred95,6) pred95 FROM totals LEFT JOIN jumps USING(model,metric,zone,direction);
SELECT IF(count(*)=136 AND bool_and(sites>0 AND sites<=48 AND mae IS NOT NULL),'ok',error('coverage')) FROM results;
COPY (FROM results ORDER BY zone,direction,metric,model) TO 'summary.csv' (header);
-- Both primary endpoints compare the same hidden pairs against all-off.
CREATE TEMP TABLE paired AS
SELECT station,zone,metric,n,a.mae-b.mae AS delta,
 row_number() OVER (PARTITION BY zone,metric ORDER BY station)-1 AS pos,
 count(*) OVER (PARTITION BY zone,metric) AS sites
FROM scores a JOIN scores b USING(station,zone,direction,metric,n)
WHERE a.model='partial' AND b.model='off' AND direction='all'
 AND ((zone='air_switch' AND metric='air') OR (zone='moisture_switch' AND metric='rh'));
CREATE TEMP TABLE draws AS
SELECT zone,metric,b,j,('0x'||left(sha256(concat_ws('/',20261228,b,j)),15))::BIGINT%sites AS pos
FROM (SELECT DISTINCT zone,metric,sites FROM paired)
CROSS JOIN range(10000) draws(b) CROSS JOIN range(48) slots(j) WHERE j<sites;
CREATE TEMP TABLE uncertainty AS
WITH reps AS (
 SELECT zone,metric,b,avg(delta ORDER BY j) AS value,list(pos ORDER BY j) AS sample
 FROM draws JOIN paired USING(zone,metric,pos) GROUP BY ALL
)
SELECT zone,metric,quantile_cont(value,0.025) lo,quantile_cont(value,0.975) hi,
 count(*) trials,count(DISTINCT sample) distinct_draws FROM reps GROUP BY ALL;
SELECT IF(count(*)=2 AND bool_and(trials=10000 AND distinct_draws>9900),'ok',error('draws')) FROM uncertainty;
COPY (SELECT zone,metric,count(*) sites,sum(n) AS pairs,round(avg(delta),6) AS delta,
 round(lo,6) AS lower95,round(hi,6) AS upper95,countif(delta<0) wins,countif(delta=0) ties,countif(delta>0) losses
 FROM paired JOIN uncertainty USING(zone,metric) GROUP BY ALL ORDER BY zone) TO 'primary.csv' (header);
SELECT IF(count(*)=2 AND bool_and(IF(metric='air',sites=44 AND pairs=299,sites=46 AND pairs=312)),
 'ok',error('primary pair counts')) FROM
(SELECT metric,count(*) AS sites,sum(n) AS pairs FROM paired GROUP BY metric);
