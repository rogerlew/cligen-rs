.bail on
-- Deliberately separate from prediction. Only aggregate tables leave the scorer.
SET threads=8;
SET memory_limit='8GB';
ATTACH 'fixture.duckdb' AS f (READ_ONLY);
CREATE TEMP TABLE b AS SELECT t.block,id,fold,kind,days,if(state='AK','AK','CONUS') AS region
 FROM f.targets t JOIN f.stations USING(id) WHERE fold<>'development';
CREATE TEMP TABLE p AS FROM 'pred/*.parquet';
CREATE TEMP TABLE d AS SELECT block,t//24*24 AS t,sum(p7) AS p7,sum(p8) AS p8
 FROM p GROUP BY 1,2;
CREATE TEMP TABLE paired AS
 WITH joined AS (
 SELECT block,t,field,qc,mm,if(field='gauge',g7,p7) AS x7,if(field='gauge',g8,p8) AS x8
 FROM answers JOIN p USING(block,t) WHERE field IN ('gauge','direct')
 UNION ALL SELECT block,t,field,qc,mm,p7,p8 FROM answers JOIN d USING(block,t) WHERE field='daily')
 SELECT * FROM joined JOIN b USING(block);
CREATE TEMP MACRO bad(x) AS (x IS NULL OR NOT isfinite(x) OR x<0);
SELECT if(count(*)=(SELECT count(*) FROM answers) AND count(DISTINCT (block,t,field))=count(*)
 AND countif(field='daily')=53220 AND countif(field='gauge')=2232616 AND countif(field='direct')=4104
 AND countif(field='direct' AND id<>'2170:NV:SNTL')=0 AND countif(field='daily' AND kind<>'outage')=0
 AND countif(bad(mm) OR bad(x7) OR bad(x8) OR qc IS NULL OR qc NOT IN ('V','C','E'))=0,
 'pass',error('label support or invalid values')) AS support FROM paired;
CREATE TEMP VIEW errors AS SELECT *,pred-mm AS err FROM (
 SELECT * EXCLUDE (x7,x8),unnest(['P7','P8']) AS model,unnest([x7,x8]) AS pred FROM paired);
CREATE TEMP MACRO mean6(x) AS round(avg(x),6);
COPY (WITH sites AS (
 SELECT fold,coalesce(region,'US') AS area,field,qc,model,id,count(*) n,sum(abs(err)) ae,
 sum(err) se,sum(err*err) sse FROM errors
 GROUP BY GROUPING SETS ((fold,region,field,qc,model,id),(fold,field,qc,model,id)))
 SELECT fold,area,field,qc,model,count(*) AS sites,sum(n) AS labels,round(sum(ae)/sum(n),6) AS mae_mm,
 mean6(ae/n) AS station_mae_mm,round(sqrt(sum(sse)/sum(n)),6) AS rmse_mm,round(sum(se)/sum(n),6) AS bias_mm
 FROM sites GROUP BY ALL ORDER BY 1,2,3,4,5) TO 'reports/overall.csv' (HEADER);
CREATE TEMP VIEW primary_days AS FROM errors WHERE region='CONUS' AND field='daily' AND qc='V';
COPY (WITH sites AS (SELECT fold,id,avg(abs(x8-mm)-abs(x7-mm)) AS delta
 FROM paired WHERE region='CONUS' AND field='daily' AND qc='V' GROUP BY ALL)
 SELECT fold,count(*) AS sites,countif(delta< -1e-8) AS p8_wins,countif(delta>1e-8) AS p7_wins,
 countif(abs(delta)<=1e-8) AS ties,round(median(delta),6) AS median_delta_mm
 FROM sites GROUP BY ALL ORDER BY 1) TO 'reports/wins.csv' (HEADER);
COPY (SELECT fold,days AS outage_days,model,count(*) AS labels,mean6(abs(err)) AS mae_mm,
 mean6(err) AS bias_mm,round(sqrt(avg(err*err)),6) AS rmse_mm
 FROM primary_days GROUP BY ALL ORDER BY 1,2,3) TO 'reports/duration.csv' (HEADER);
COPY (WITH hits AS (
 SELECT fold,model,threshold,countif(wet AND forecast) AS hits,countif(wet AND NOT forecast) AS misses,
 countif(NOT wet AND forecast) AS false_alarms,countif(NOT wet AND NOT forecast) AS correct_dry
 FROM (SELECT fold,model,threshold,mm>=threshold-1e-8 AS wet,pred>=threshold-1e-8 AS forecast
 FROM primary_days CROSS JOIN (VALUES (0.254),(2.54)) cuts(threshold)) GROUP BY ALL)
 SELECT *,round(hits/nullif(hits+misses+false_alarms,0),6) AS csi FROM hits ORDER BY 1,3,2)
 TO 'reports/occurrence.csv' (HEADER);
COPY (SELECT fold,model,count(*) AS labels,mean6(mm) AS observed_mm,mean6(pred) AS predicted_mm,
 mean6(abs(err)) AS mae_mm,mean6(err) AS bias_mm,round(sqrt(avg(err*err)),6) AS rmse_mm
 FROM primary_days WHERE mm>=25 GROUP BY ALL ORDER BY 1,2) TO 'reports/heavy.csv' (HEADER);
COPY (WITH days AS (SELECT e.fold,e.block,a.day_h,e.model,sum(pred) AS amount,
 max(pred)-max(a.peak_mm) AS peak_err,
 abs(sum((t%24)*pred)/nullif(sum(pred),0)-sum((t%24)*mm)/sum(mm)) AS center_err
 FROM errors e JOIN complete_direct_days a ON e.block=a.block AND e.t//24*24=a.day_h
 WHERE field='direct' AND qc='V' AND a.observed_mm>0 GROUP BY ALL)
, common AS (SELECT *,min(amount) OVER(PARTITION BY block,day_h)>0 AS both_wet FROM days)
 SELECT fold,model,count(*) AS wet_days,countif(amount=0) AS missed_days,countif(both_wet) AS paired_days,
 mean6(if(both_wet,center_err,NULL)) AS center_mae_h,mean6(abs(peak_err)) AS peak_mae_mm,
 mean6(peak_err) AS peak_bias_mm FROM common GROUP BY ALL ORDER BY 1,2) TO 'reports/timing.csv' (HEADER);
