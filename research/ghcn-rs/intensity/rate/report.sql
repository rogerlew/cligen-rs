.bail on
SET threads=1;
CREATE TABLE ctrl AS SELECT * FROM 'predictions.parquet' WHERE model IN ('I3','C0','C1');
CREATE TABLE r AS FROM 'rate.parquet';
SELECT IF(count(*)=11044 AND count(DISTINCT (key,model))=11044 AND countif(NOT weather)=240
 AND bool_and(isfinite(crps) AND crps>=0 AND tail BETWEEN 0 AND 1 AND
 lower_bound<=low AND low<=peak AND peak<=high AND high<=upper_bound),
 'pass',error('distribution')) AS bounds FROM r;
SELECT IF(count(*)=120 AND bool_and((a.peak,a.low,a.high,a.tail,a.crps)=(b.peak,b.low,b.high,b.tail,b.crps)),
 'pass',error('weather fallback')) AS fallback_check FROM r a JOIN r b USING(key)
 WHERE NOT a.weather AND (a.model,b.model) IN (('R2','R0'),('R3','R1'));

CREATE TABLE paired AS
WITH scores AS (
 SELECT key,model,peak,crps,coverage::INT coverage,tail_brier FROM ctrl
 UNION ALL
 SELECT key,r.model,r.peak,r.crps,(actual BETWEEN low AND high)::INT,(tail-(actual>28)::INT)^2
 FROM r JOIN ctrl c USING(key) WHERE c.model='I3')
SELECT s.*,c.truth,c.station,i.state,c.actual,s.peak-c.actual AS err,c.peak-c.actual AS orig_error,
 i.peak_t IS NOT NULL AS supported
 FROM scores s JOIN ctrl c USING(key) JOIN 'inputs.parquet' i USING(key)
 WHERE c.model='I3' ORDER BY s.model,key;
SELECT IF(count(*)=19327 AND count(DISTINCT (key,model))=19327 AND countif(orig_error < -20)=287,
 'pass',error('pairs')) AS roster FROM paired;

-- Report the scope of any benefit when the unmodified events keep I3.
CREATE TABLE population AS
SELECT key,model,station,state,actual,err,crps,coverage,tail_brier,true AS changed_group FROM paired
UNION ALL SELECT key,m.model,station,state,p30_100/50.,bias,crps,coverage,brier,false
 FROM 'scores.parquet' s ANTI JOIN paired USING(key)
 CROSS JOIN (SELECT DISTINCT model FROM paired) m WHERE s.model='multi';
SELECT IF(count(*)=7*31818 AND count(DISTINCT (key,model))=7*31818,'pass',error('population')) AS population_size FROM population;
CREATE TABLE site AS
WITH subsets AS (SELECT *,unnest(['all',if(changed_group,'pairs',NULL)]) cohort FROM population)
SELECT cohort,model,station,state,count(*) n,countif(actual>28) tail_n,
 avg(crps) crps,avg(abs(err)) mae,avg(err) bias,avg(coverage) coverage,
 avg(tail_brier) brier,avg(err) FILTER(actual>28) tail_bias,
 countif(err < -20) under20,countif(err>20) over20
 FROM subsets WHERE cohort IS NOT NULL GROUP BY cohort,model,station,state;
COPY (WITH weighted AS (
 SELECT *,unnest(['site','pooled']) AS weighting,unnest([1,n]) w,unnest([1,tail_n]) tw FROM site)
 SELECT cohort,model,weighting,count(*) sites,sum(n) AS events,sum(tail_n) AS tail_events,
 round(weighted_avg(crps,w),7) crps,round(weighted_avg(mae,w),7) mae,
 round(weighted_avg(bias,w),7) bias,round(weighted_avg(coverage,w),7) coverage,
 round(weighted_avg(brier,w),7) tail_brier,round(weighted_avg(tail_bias,tw),7) tail_bias,
 sum(under20) under20,sum(over20) over20
 FROM weighted GROUP BY cohort,model,weighting ORDER BY cohort,weighting,model)
 TO 'metrics.csv' (HEADER);

COPY (WITH groups0 AS (
 SELECT *,unnest(['all',truth,if(orig_error < -20 AND truth='burst','original_40',NULL),
 if(supported,'weather','missing'),if(actual>28,'tail','non_tail')]) AS cohort FROM paired)
 SELECT cohort,model,count(*) n,count(DISTINCT station) sites,round(avg(actual),4) actual,
 round(avg(err),4) bias,round(avg(abs(err)),4) mae,round(avg(crps),4) crps,
 countif(err < -20) under20,countif(err>20) over20,
 countif(err < -20 AND orig_error>=-20) new_under20,countif(err>=-20 AND orig_error < -20) resolved_under20,
 countif(err>20 AND orig_error<=20) new_over20,countif(err<=20 AND orig_error>20) resolved_over20
 FROM groups0 WHERE cohort IS NOT NULL GROUP BY cohort,model ORDER BY cohort,model)
 TO 'errors.csv' (HEADER);
COPY (SELECT a.model,b.model AS control,g.omit,round(100*(1-sum(a.crps)/sum(b.crps)),6) crps_gain_pct,
 round(100*(1-sum(a.mae)/sum(b.mae)),6) mae_gain_pct
 FROM site a JOIN site b USING(cohort,station)
 CROSS JOIN (SELECT DISTINCT state AS omit FROM site WHERE cohort='pairs') g
 WHERE a.cohort='pairs' AND a.model LIKE 'R%' AND b.model IN ('I3','C1','R0','R2')
 AND a.model<>b.model AND a.state<>g.omit
 GROUP BY a.model,b.model,g.omit ORDER BY a.model,b.model,g.omit) TO 'omissions.csv' (HEADER);

-- Descriptive only. These strata use the measured rate, unavailable at prediction.
COPY (WITH bands AS (
 SELECT *,floor(least(actual,80)/20)::INT*20 AS lower_mm_h,
 unnest(['pairs',if(truth='burst','burst',NULL)]) cohort FROM paired)
 SELECT cohort,lower_mm_h,model,count(*) events,count(DISTINCT station) sites,
 round(avg(actual),4) observed,round(avg(peak),4) predicted,round(avg(err),4) bias,
 round(avg(abs(err)),4) mae,countif(err < -20) under20,countif(err>20) over20
 FROM bands WHERE cohort IS NOT NULL GROUP BY cohort,lower_mm_h,model ORDER BY cohort,lower_mm_h,model)
 TO 'rates.csv' (HEADER);
