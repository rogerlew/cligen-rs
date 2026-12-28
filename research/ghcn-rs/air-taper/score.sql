SET threads=1;
SELECT IF(count(*)=(SELECT count(*) FROM expected) AND count(*)=count(DISTINCT (station,idx,element)) AND
count(actual)=count(*) AND bool_and(isfinite(actual) AND IF(element='relative_humidity',actual BETWEEN 0 AND 100,actual BETWEEN -100 AND 65)),
'ok',error('answer values')) FROM actual;
CREATE TEMP TABLE labels AS SELECT * FROM expected JOIN actual USING(station,idx,element);
COPY (SELECT sha256(string_agg(concat_ws('/',station,idx,element,actual), '|' ORDER BY station,idx,element)) AS sha256 FROM labels) TO 'answers.csv' (header);
SELECT IF(count(*)=(SELECT count(*) FROM expected),'ok',error('answer keys')) FROM labels;
CREATE TEMP TABLE hourly AS
SELECT station,idx,day_id,air_off,moisture_off,d,
 CASE WHEN arm='HV16' THEN 'plain' WHEN arm='HV17' THEN 'guarded' WHEN arm='HV14' THEN 'intact'
 WHEN arm='HV13' THEN 'off' ELSE 'hard' END AS model,
 CASE element WHEN 'temperature' THEN 'air' WHEN 'relative_humidity' THEN 'rh' ELSE 'td' END AS metric,
 actual,CASE metric WHEN 'air' THEN t WHEN 'rh' THEN rh ELSE td END AS estimate
FROM labels JOIN predictions USING(station,idx) JOIN schedule USING(station,idx)
JOIN edges USING(station,idx,day_id) WHERE method=13;
SELECT IF(count(*)=5*(40636+40468+40557) AND count(*)=count(DISTINCT (station,idx,model,metric))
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
CREATE TEMP TABLE near_steps AS
WITH changes AS (
 SELECT station,model,metric,idx,d,lag(d) OVER win AS prior_d,lag(idx) OVER win AS prev,
 actual-lag(actual) OVER win AS obs,estimate-lag(estimate) OVER win AS pred
 FROM hourly WINDOW win AS (PARTITION BY station,metric,model ORDER BY idx)
)
SELECT *,least(prior_d,d) AS dist FROM changes WHERE idx=prev+1 AND abs(prior_d-d)=1
AND least(prior_d,d) BETWEEN 1 AND 6;
CREATE TEMP TABLE cases AS
SELECT station,model,metric,'hourly' AS zone,'all' AS direction,idx,actual AS obs,estimate AS pred FROM hourly
UNION ALL SELECT station,model,metric,'hourly',CASE WHEN moisture_off THEN 'both_off'
 WHEN air_off THEN 'air_off' ELSE 'both_on' END,idx,actual,estimate FROM hourly
UNION ALL SELECT station,model,metric,zone,direction,idx,obs,pred FROM steps
UNION ALL SELECT station,model,metric,zone,'all',idx,obs,pred FROM steps
UNION ALL SELECT station,model,metric,'adjoining',side,idx,obs,pred FROM near_steps
 CROSS JOIN LATERAL (VALUES ('all'),(IF(d>prior_d,'return','loss')),('d'||dist)) s(side)
UNION ALL SELECT station,model,metric,'daily','all',day_id,NULL,mean_err FROM complete WHERE metric<>'air'
UNION ALL SELECT station,model,'tmin','daily','all',day_id,NULL,min_err FROM complete WHERE metric='air'
UNION ALL SELECT station,model,'tmax','daily','all',day_id,NULL,max_err FROM complete WHERE metric='air';
SELECT IF(bool_and(n=5 AND k=5 AND lo IS NOT DISTINCT FROM hi),'ok',error('unpaired cases')) FROM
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
 FROM cases WHERE zone IN ('air_switch','moisture_switch','adjoining') GROUP BY ALL
)
SELECT zone,direction,metric,model,sites,pairs AS cases,round(mae,6) mae,round(bias,6) bias,
 round(obs95,6) obs95,round(pred95,6) pred95 FROM totals LEFT JOIN jumps USING(model,metric,zone,direction);
SELECT IF(count(*)=305 AND bool_and(sites>0 AND sites<=48 AND mae IS NOT NULL),'ok',error('coverage')) FROM results;
COPY (FROM results ORDER BY zone,direction,metric,model) TO 'summary.csv' (header);
SELECT IF(count(*)=96 AND bool_and(a.mae=b.mae AND a.bias=b.bias),'ok',error('extrema scores'))
FROM scores a JOIN scores b USING(station,zone,metric,direction,n)
WHERE a.model='guarded' AND b.model='hard' AND zone='daily' AND metric IN ('tmin','tmax');
CREATE TEMP TABLE paired AS
SELECT station,zone,a.model,n,a.mae-b.mae AS delta,
 row_number() OVER (PARTITION BY zone,a.model ORDER BY station)-1 AS pos,
 count(*) OVER (PARTITION BY zone,a.model) AS sites
FROM scores a JOIN scores b USING(station,zone,direction,metric,n)
WHERE a.model IN ('guarded','plain') AND b.model='hard' AND direction='all'
AND zone IN ('air_switch','adjoining') AND metric='air';
CREATE TEMP TABLE draws AS
SELECT zone,model,b,j,('0x'||left(sha256(concat_ws('/',20261228,b,j)),15))::BIGINT%sites AS pos
FROM (SELECT DISTINCT zone,model,sites FROM paired)
CROSS JOIN range(10000) draws(b) CROSS JOIN range(48) slots(j) WHERE j<sites;
CREATE TEMP TABLE uncertainty AS
WITH reps AS (
 SELECT zone,model,b,avg(delta ORDER BY j) AS value,list(pos ORDER BY j) AS sample
 FROM draws JOIN paired USING(zone,model,pos) GROUP BY ALL
)
SELECT zone,model,quantile_cont(value,0.025) lo,quantile_cont(value,0.975) hi,
 count(*) trials,count(DISTINCT sample) distinct_draws FROM reps GROUP BY ALL;
SELECT IF(count(*)=4 AND bool_and(trials=10000 AND distinct_draws>9900),'ok',error('draws')) FROM uncertainty;
COPY (SELECT zone,model,count(*) sites,sum(n) AS pairs,round(avg(delta),6) AS delta,
 round(lo,6) AS lower95,round(hi,6) AS upper95,countif(delta<0) wins,countif(delta=0) ties,countif(delta>0) losses
 FROM paired JOIN uncertainty USING(zone,model) GROUP BY ALL ORDER BY zone,model) TO 'primary.csv' (header);
SELECT IF(count(*)=4 AND bool_and(IF(zone='air_switch',sites=44 AND pairs=305,sites=47 AND pairs=1860)),
 'ok',error('primary support')) FROM
(SELECT zone,model,count(*) sites,sum(n) AS pairs FROM paired GROUP BY zone,model);
