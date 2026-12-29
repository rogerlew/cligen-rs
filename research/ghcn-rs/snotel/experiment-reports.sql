COPY (WITH site AS (
 SELECT field,id,model,avg(abs(err)) AS mae FROM errors JOIN b USING(block)
 WHERE qc='V' AND kind='outage' AND field<>'direct' GROUP BY ALL)
 SELECT a.field,a.model,c.model AS reference,count(*) AS stations,
 countif(a.mae<c.mae-1e-8) AS better,countif(a.mae>c.mae+1e-8) AS worse,
 round(median(a.mae-c.mae),6) AS median_delta
 FROM site a JOIN site c USING(field,id) WHERE substr(a.model,2)::INT>substr(c.model,2)::INT GROUP BY ALL ORDER BY 1,2,3)
 TO 'reports/stations.csv' (HEADER);
COPY (SELECT CASE WHEN donors=0 THEN 'none' WHEN donors<=3 THEN '1-3' ELSE '4-8' END AS peers,
 model,count(*) AS days,round(avg(abs(err)),6) AS mae_mm,round(avg(err),6) AS bias_mm
 FROM errors JOIN d USING(block,t) WHERE field='daily' AND qc='V' GROUP BY ALL ORDER BY 1,2)
 TO 'reports/peers.csv' (HEADER);

-- Post-score diagnostics. Keep partial days apart from complete days.
COPY (WITH detail AS (
 SELECT model,err,CASE WHEN a.block IS NULL THEN 'partial'
 WHEN c.kind='outage' THEN 'hidden' WHEN c.daily_mm>0 AND a.observed_mm>0 THEN 'both_wet'
 WHEN c.daily_mm>0 THEN 'daily_only' WHEN a.observed_mm>0 THEN 'hourly_only' ELSE 'both_dry' END AS class
 FROM errors e JOIN controls c ON e.block=c.block AND e.t//24*24=c.t
 LEFT JOIN complete_direct_days a ON a.block=c.block AND a.day_h=c.t
 WHERE e.field='direct' AND e.qc='V')
 SELECT class,model,count(*) AS hours,round(sqrt(avg(err*err)),6) AS rmse_mm,
 round(sum(err*err),6) AS squared_error,round(max(abs(err)),6) AS max_absolute_mm
 FROM detail GROUP BY ALL ORDER BY 1,2) TO 'reports/direct-errors.csv' (HEADER);
COPY (SELECT model,CASE WHEN mm<2.54 THEN 'trace-2.54' WHEN mm<10 THEN '2.54-10' ELSE '10+' END AS wet_mm,
 count(*) AS days,countif(pred<0.254-1e-8) AS missed,
 round(sum(if(pred<0.254-1e-8,mm,0)),4) AS missed_amount_mm
 FROM errors WHERE field='daily' AND qc='V' AND mm>=0.254-1e-8 GROUP BY ALL ORDER BY 1,2)
 TO 'reports/misses.csv' (HEADER);
COPY (WITH counts AS (
 SELECT model,round(min(mm) FILTER(mm>0),6) AS min_positive_mm,
 countif(mm>=2.54-1e-8 AND pred>=2.54-1e-8) AS hits,
 countif(mm>=2.54-1e-8 AND pred<2.54-1e-8) AS missed,
 countif(mm<2.54-1e-8 AND pred>=2.54-1e-8) AS false_alarms
 FROM errors WHERE field='daily' AND qc='V' GROUP BY 1)
 SELECT *,round(hits/(hits+missed+false_alarms),6) AS csi FROM counts ORDER BY 1)
 TO 'reports/resolution.csv' (HEADER);
