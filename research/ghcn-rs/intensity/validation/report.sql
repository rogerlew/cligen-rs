.bail on
SET threads=1;
CREATE TABLE events AS
 SELECT *,peak-actual AS err FROM read_csv('observed.csv',types={'key':'UBIGINT'});
SELECT IF(count(*)=2445 AND count(DISTINCT (key,model))=2445 AND
 count(DISTINCT station)=89 AND count(DISTINCT state)=36 AND bool_and(crps>=0 AND isfinite(crps)
 AND brier BETWEEN 0 AND 1),'pass',error('scores')) AS panel FROM events;
CREATE TABLE sites AS SELECT station,state,model,count(*) n,countif(actual>28) tail_n,
 avg(crps) crps,avg(abs(err)) mae,avg(err) bias,avg(coverage) coverage,avg(brier) brier,
 avg(err) FILTER(actual>28) tail_bias,countif(err < -20) under20,countif(err>20) over20
 FROM events GROUP BY station,state,model;
COPY (WITH weights AS (SELECT *,unnest(['site','pooled']) weighting,
 unnest([1,n]) w,unnest([1,tail_n]) tw FROM sites)
 SELECT weighting,model,count(*) gauges,sum(n) events,sum(tail_n) tail_n,countif(tail_n>0) tail_sites,
 round(weighted_avg(crps,w),7) crps,round(weighted_avg(mae,w),7) mae,
 round(weighted_avg(bias,w),7) bias,round(weighted_avg(coverage,w),7) coverage,
 round(weighted_avg(brier,w),7) tail_brier,round(weighted_avg(tail_bias,tw),7) tail_bias,
 sum(under20) under20,sum(over20) over20 FROM weights GROUP BY weighting,model ORDER BY weighting,model)
 TO 'metrics.csv' (HEADER);
COPY (SELECT b.model AS control,g.omit,round(100*(1-sum(a.crps)/sum(b.crps)),6) crps_gain_pct,
 round(100*(1-sum(a.mae)/sum(b.mae)),6) mae_gain_pct
 FROM sites a JOIN sites b USING(station)
 CROSS JOIN (SELECT DISTINCT state AS omit FROM sites) g
 WHERE a.model='R2' AND b.model<>'R2' AND a.state<>g.omit
 GROUP BY b.model,g.omit ORDER BY b.model,g.omit) TO 'omissions.csv' (HEADER);
COPY (SELECT a.model,countif(a.err < -20 AND i.err>=-20) new_under,
 countif(a.err>=-20 AND i.err < -20) removed_under,countif(a.err>20 AND i.err<=20) new_over,
 countif(a.err<=20 AND i.err>20) removed_over,
 countif(a.weather) weather,countif(abs(a.err)<abs(i.err)) smaller_error
 FROM events a JOIN events i USING(key) WHERE i.model='I3' AND a.model<>'I3'
 GROUP BY a.model ORDER BY a.model) TO 'errors.csv' (HEADER);
