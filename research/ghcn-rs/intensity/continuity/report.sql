.bail on
SET threads=1;
CREATE TABLE p AS SELECT *,peak-actual AS err FROM 'predictions.parquet';
CREATE TABLE control AS FROM '../scores.parquet' WHERE model='multi';
SELECT IF(count(*)=2761 AND max(abs(p.actual-s.p30_100/50.))=0
 AND max(abs(p.crps-s.crps))<1e-10 AND max(abs(p.err-s.bias))<1e-10
 AND max(abs(p.tail_brier-s.brier))<1e-10 AND max(abs(p.coverage::INT-s.coverage))=0,
 'pass',error('I3 forecast mismatch')) AS i3
 FROM p JOIN control s USING(key,station) WHERE p.model='I3';
SELECT IF(count(*)=19327 AND count(DISTINCT (a.model,key))=19327 AND
 max(abs(a.p_burst+a.p_separated+a.p_connected-1))<1e-10 AND
 countif(NOT a.active AND (a.p_burst<>b.p_burst OR a.p_separated<>b.p_separated OR a.crps<>b.crps))=0,
 'pass',error('support')) AS fallback FROM p a JOIN p b USING(key) WHERE b.model='C0';

-- Preserve the I3 forecasts everywhere outside this experiment.
CREATE TABLE panel AS
SELECT s.key,s.station,s.state,m.model,s.p30_100/50. actual,p.truth,p.brier,p.burst_brier,p.unsupported,
 coalesce(p.err,s.bias) err,coalesce(p.crps,s.crps) crps,coalesce(p.tail_brier,s.brier) tail_brier,
 coalesce(p.coverage::INT,s.coverage) coverage
FROM control s CROSS JOIN (SELECT DISTINCT model FROM p) m
 LEFT JOIN p ON s.key=p.key AND m.model=p.model ORDER BY m.model,s.key;
CREATE TABLE stats AS
WITH sets AS (
 SELECT 'pairs' AS cohort,* FROM panel WHERE truth IS NOT NULL
 UNION ALL SELECT 'all',* FROM panel)
SELECT cohort,model,station,any_value(state) state,count(*) n,countif(actual>28) tail_n,
 avg(brier) FILTER(cohort='pairs') brier,avg(burst_brier) FILTER(cohort='pairs') burst_brier,
 avg(unsupported) FILTER(cohort='pairs') unsupported,avg(crps) crps,
 avg(abs(err)) mae,avg(err) bias,avg(coverage) coverage,avg(tail_brier) tail_brier,
 avg(err) FILTER(actual>28) tail_bias,countif(err < -20) under20,countif(err > 20) over20
FROM sets GROUP BY cohort,model,station;
COPY (WITH weights AS (
 SELECT *,unnest(['site','pooled']) AS weighting,unnest([1,n]) w,unnest([1,tail_n]) tw FROM stats)
 SELECT cohort,model,weighting,count(*) sites,sum(n) AS events,sum(tail_n) AS tail_events,
 round(weighted_avg(brier,w),7) brier,round(weighted_avg(burst_brier,w),7) burst_brier,
 round(weighted_avg(unsupported,w),7) unsupported,round(weighted_avg(crps,w),7) crps,
 round(weighted_avg(mae,w),7) mae,round(weighted_avg(bias,w),7) bias,round(weighted_avg(coverage,w),7) coverage,
 round(weighted_avg(tail_brier,w),7) tail_brier,round(weighted_avg(tail_bias,tw),7) tail_bias,
 sum(under20) under20,sum(over20) over20
 FROM weights GROUP BY cohort,model,weighting ORDER BY cohort,weighting,model)
 TO 'metrics.csv' (HEADER);

COPY (WITH paired AS (
 SELECT a.model,a.station,a.key,a.brier,b.brier b0,a.burst_brier,b.burst_brier bb0,a.crps,b.crps c0,
 unnest(['available',if(i.wet_gauges>=2 AND a.model IN ('C3','C5'),'two_wet',NULL)]) AS support
 FROM p a JOIN p b USING(key) JOIN '../inputs.parquet' i USING(key)
 WHERE a.active AND a.model NOT IN ('C0','I3') AND b.model='C0'),
 site AS (SELECT model,support,station,count(*) n,avg(brier) b,avg(b0) b0,avg(burst_brier) bb,avg(bb0) bb0,
 avg(crps) c,avg(c0) c0 FROM paired WHERE support IS NOT NULL GROUP BY ALL)
 SELECT model,support,count(*) sites,sum(n) events,round(100*(1-sum(b)/sum(b0)),5) brier_gain_pct,
 round(100*(1-sum(bb)/sum(bb0)),5) burst_gain_pct,round(100*(1-sum(c)/sum(c0)),5) crps_gain_pct
 FROM site GROUP BY model,support ORDER BY model,support) TO 'support.csv' (HEADER);
COPY (SELECT model,truth,count(*) n,round(avg(p_burst),6) p_burst,round(avg(p_separated),6) p_separated,
 round(avg(actual),5) actual,round(avg(err),5) bias,round(avg(abs(err)),5) mae,
 round(avg(crps),5) crps,countif(err < -20) under20,countif(err > 20) over20
 FROM p GROUP BY model,truth ORDER BY model,truth) TO 'patterns.csv' (HEADER);
COPY (SELECT a.model,g.omit,round(100*(1-sum(a.brier)/sum(b.brier)),6) brier_gain_vs_c0,
 round(100*(1-sum(a.crps)/sum(c.crps)),6) crps_gain_vs_i3
 FROM stats a JOIN stats b USING(cohort,station) JOIN stats c USING(cohort,station)
 CROSS JOIN (SELECT DISTINCT state AS omit FROM stats WHERE cohort='pairs') g
 WHERE a.cohort='pairs' AND b.model='C0' AND c.model='I3' AND a.model<>'I3' AND a.state<>g.omit
 GROUP BY a.model,g.omit ORDER BY a.model,g.omit) TO 'omissions.csv' (HEADER);

-- Exploratory counts only. No thresholded decision in the classifier.
COPY (SELECT a.model,countif(a.p_burst>=0.5) flagged,
 countif(a.truth='burst' AND a.p_burst>=0.5) flagged_bursts,
 countif(a.truth='burst' AND a.err < -20 AND a.p_burst>=0.5) flagged_large_burst_misses,
 countif(a.err < -20 AND i.err < -20) retained_under20,
 countif(a.err >= -20 AND i.err < -20) resolved_under20,
 countif(a.err < -20 AND i.err >= -20) new_under20,
 countif(a.truth='burst' AND i.p_burst=0) no_burst_draw,
 countif(a.truth='burst' AND i.p_burst=0 AND a.err < -20) no_draw_under20
 FROM p a JOIN p i USING(key) WHERE i.model='I3' GROUP BY a.model ORDER BY a.model)
 TO 'misses.csv' (HEADER);
