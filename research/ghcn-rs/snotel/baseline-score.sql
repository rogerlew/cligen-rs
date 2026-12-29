.bail on
SET threads=8;
SET memory_limit='10GB';
ATTACH 'fixture.duckdb' AS f (READ_ONLY);
CREATE TEMP TABLE b AS SELECT * FROM f.development_blocks;
CREATE TEMP TABLE p AS FROM read_parquet('pred/*.parquet');
CREATE TEMP MACRO bad(x) AS (x IS NULL OR NOT isfinite(x) OR x<0);
SELECT if(count(*)=5497128 AND count(DISTINCT (block,t))=5497128
 AND countif(id IS NULL OR t<core_start OR t>=core_end OR bad(p0) OR bad(p1) OR bad(p2)
 OR CASE WHEN t>=gauge_start AND t<gauge_end THEN bad(g0) OR bad(g1) OR bad(g2)
 ELSE g0 IS NOT NULL OR g1 IS NOT NULL OR g2 IS NOT NULL END)=0,
 'pass',error('invalid predictions')) AS predictions FROM p LEFT JOIN b USING(block);
CREATE TEMP TABLE d AS SELECT block,t//24*24 AS t,sum(p0) AS p0,sum(p1) AS p1,sum(p2) AS p2,
 min(donors) donors,min(timed) timed,bool_and(bounded) bounded,bool_and(flat) flat
 FROM p GROUP BY 1,2;
CREATE TEMP TABLE controls AS SELECT d.*,kind,daily_mm,daily_qc FROM d JOIN b USING(block)
 JOIN f.training_daily c ON c.id=b.id AND c.t=d.t;
SELECT if(count(*)=229047 AND count(daily_mm)=116772 AND countif(
 (daily_mm IS NULL)<>(kind='outage') OR abs(p0-daily_mm)>1e-7 OR abs(p1-daily_mm)>1e-7
 OR abs(p2-daily_mm)>1e-7)=0,'pass',error('daily conservation')) AS conservation FROM controls;
COPY (SELECT kind,count(*) AS days,countif(donors=0) AS no_peer_days,countif(timed>0) AS donor_shape_days,
 countif(daily_mm>0) AS wet_controls,countif(daily_mm>0 AND timed>0) AS wet_with_shape,
 count(DISTINCT block) FILTER(bounded) AS constrained_blocks,count(DISTINCT block) FILTER(flat) AS zero_weight_blocks
 FROM controls GROUP BY 1 ORDER BY 1) TO 'reports/coverage.csv' (HEADER);

CREATE TEMP TABLE matches AS
 SELECT a.*,CASE WHEN field='gauge' THEN g0 ELSE p0 END AS x0,
 CASE WHEN field='gauge' THEN g1 ELSE p1 END AS x1,
 CASE WHEN field='gauge' THEN g2 ELSE p2 END AS x2
 FROM answers a JOIN p USING(block,t) WHERE field IN ('gauge','direct')
 UNION ALL
 SELECT a.*,p0,p1,p2 FROM answers a JOIN d USING(block,t) WHERE field='daily';
SELECT if(count(*)=4791272 AND countif(qc='V')=4662070 AND countif(qc='E')=129202
 AND countif(bad(x0) OR bad(x1) OR bad(x2))=0 AND count(DISTINCT (block,t,field))=count(*),
 'pass',error('missing scores')) AS labels FROM matches;
CREATE TEMP TABLE errors AS
 WITH m AS (SELECT block,t,field,qc,mm,unnest(['P0','P1','P2']) AS model,unnest([x0,x1,x2]) AS pred FROM matches)
 SELECT block,t,field,qc,mm,model,pred,pred-mm AS err FROM m;
CREATE TEMP MACRO metrics(e) AS round(avg(e),6);
COPY (WITH per_site AS (
 SELECT field,qc,model,id,count(*) n,sum(abs(err)) ae,sum(err) se,sum(err*err) sse
 FROM errors JOIN b USING(block) GROUP BY ALL)
 SELECT field,qc,model,count(*) AS sites,sum(n) AS labels,round(sum(ae)/sum(n),6) AS mae_mm,
 round(sum(se)/sum(n),6) AS bias_mm,round(sqrt(sum(sse)/sum(n)),6) AS rmse_mm,
 metrics(ae/n) AS station_mae_mm FROM per_site GROUP BY ALL ORDER BY 1,2 DESC,3)
 TO 'reports/overall.csv' (HEADER);
COPY (SELECT kind,days,field,model,count(*) AS labels,metrics(abs(err)) AS mae_mm,metrics(err) AS bias_mm,
 round(sqrt(avg(err*err)),6) AS rmse_mm FROM errors JOIN b USING(block)
 WHERE qc='V' GROUP BY ALL ORDER BY 1,2,3,4) TO 'reports/by-task.csv' (HEADER);
COPY (SELECT c.kind,if(daily_mm>0,'wet','dry') AS control,daily_qc,model,count(*) AS labels,
 metrics(abs(err)) AS gauge_mae_mm FROM errors e JOIN controls c ON e.block=c.block AND e.t//24*24=c.t
 WHERE e.qc='V' AND field='gauge' AND c.kind<>'outage' GROUP BY ALL ORDER BY 1,2,3,4)
 TO 'reports/by-control.csv' (HEADER);
COPY (WITH per_site AS (
 SELECT field,id,avg(abs(x0-mm)) a,avg(abs(x1-mm)) b1,avg(abs(x2-mm)) c
 FROM matches JOIN b USING(block) WHERE qc='V' AND kind='outage' AND field<>'direct' GROUP BY ALL)
 SELECT field,count(*) AS stations,countif(c<a-1e-8) AS p2_beats_p0,countif(c>a+1e-8) AS p0_beats_p2,
 countif(c<b1-1e-8) AS p2_beats_p1,countif(c>b1+1e-8) AS p1_beats_p2
 FROM per_site GROUP BY 1 ORDER BY 1) TO 'reports/stations.csv' (HEADER);
CREATE TEMP MACRO wet(x) AS (x>=0.254-1e-8);
COPY (WITH occ AS (
 SELECT field,model,countif(wet(mm) AND wet(pred)) AS hits,countif(wet(mm) AND NOT wet(pred)) AS missed,
 countif(NOT wet(mm) AND wet(pred)) AS false_alarms,countif(NOT wet(mm) AND NOT wet(pred)) AS correct_dry
 FROM errors WHERE qc='V' AND field<>'gauge' GROUP BY ALL)
 SELECT *,round(hits/(hits+missed+false_alarms),6) AS csi FROM occ ORDER BY 1,2)
 TO 'reports/occurrence.csv' (HEADER);
-- Separate the hourly distribution from incompatibility of the control amount.
CREATE TEMP TABLE timing AS
 SELECT e.block,c.t AS day_h,model,any_value(c.timed)>0 AS has_shape,
 max(pred)-max(mm) AS peak_error,
 abs(sum((e.t%24)*pred)/sum(pred)-sum((e.t%24)*mm)/sum(mm)) AS center_error,
 sum(abs(pred-mm))/24 AS mae
 FROM errors e JOIN controls c ON e.block=c.block AND e.t//24*24=c.t
 JOIN complete_direct_days a ON a.block=c.block AND a.day_h=c.t
 WHERE field='direct' AND qc='V' AND c.daily_mm>0 AND a.observed_mm>0 GROUP BY 1,2,3;
SELECT if(count(*)=324 AND count(center_error)=324,'pass',error('timing coverage')) AS timing_check FROM timing;
COPY (SELECT model,coalesce(has_shape::VARCHAR,'all') AS has_shape,count(*) AS days,
 metrics(abs(peak_error)) AS peak_mae_mm,metrics(peak_error) AS peak_bias_mm,metrics(center_error) AS center_mae_h,
 metrics(mae) AS hourly_mae_mm FROM timing GROUP BY GROUPING SETS ((model),(model,has_shape)) ORDER BY 1,2)
 TO 'reports/timing.csv' (HEADER);
COPY (SELECT CASE WHEN c.kind='outage' THEN 'hidden' WHEN daily_mm>0 AND a.observed_mm>0 THEN 'both_wet'
 WHEN daily_mm>0 THEN 'daily_only' WHEN a.observed_mm>0 THEN 'hourly_only' ELSE 'both_dry' END AS class,
 model,count(*)//24 AS days,metrics(abs(err)) AS hourly_mae_mm,metrics(err) AS bias_mm
 FROM errors e JOIN controls c ON e.block=c.block AND e.t//24*24=c.t
 JOIN complete_direct_days a ON a.block=c.block AND a.day_h=c.t
 WHERE field='direct' AND qc='V' GROUP BY ALL ORDER BY 1,2) TO 'reports/direct.csv' (HEADER);

-- Descriptive slices only. Retain all extremes in the primary scores.
COPY (SELECT CASE WHEN mm=0 THEN 'dry' WHEN mm<10 THEN '0-10' WHEN mm<25 THEN '10-25'
 ELSE '25+' END AS observed_mm,model,count(*) AS days,metrics(mm) AS mean_mm,metrics(pred) AS estimate_mm,
 metrics(err) AS bias_mm,metrics(abs(err)) AS mae_mm
 FROM errors WHERE field='daily' AND qc='V' GROUP BY ALL ORDER BY 1,2)
 TO 'reports/amounts.csv' (HEADER);
COPY (SELECT kind,model,count(*) AS labels,countif(abs(err)>100) AS over_100_mm,
 round(sum(abs(err)) FILTER(abs(err)>100)/sum(abs(err)),6) AS error_fraction,
 round(quantile_disc(abs(err),0.5),6) AS median_absolute_mm,
 round(quantile_disc(abs(err),0.95),6) AS p95_absolute_mm
 FROM errors JOIN b USING(block) WHERE field='gauge' AND qc='V'
 GROUP BY ALL ORDER BY 1,2) TO 'reports/gauge-tail.csv' (HEADER);
