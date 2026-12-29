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
SELECT if(count(*)=108*getvariable('models') AND count(center_error)=108*getvariable('models'),'pass',error('timing coverage')) AS timing_check FROM timing;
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
