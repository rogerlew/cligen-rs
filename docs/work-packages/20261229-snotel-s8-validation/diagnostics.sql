.bail on
-- Summarize the published aggregates. Never read unrounded answers here.
CREATE TEMP VIEW hours AS FROM 'hourly.csv';
CREATE TEMP VIEW days AS FROM 'extrema.csv';
CREATE TEMP VIEW controls AS FROM 'controls.csv';
CREATE TEMP VIEW subset AS FROM 'control-days.csv';
COPY (SELECT grade,sum(hours) AS n,sum(changed) AS changed_hours,
 sum(s7_over10) AS s7_over10,sum(s8_over10) AS s8_over10,
 sum(new_over10) AS new_over10,sum(resolved_over10) AS resolved_over10
 FROM controls GROUP BY grade ORDER BY grade DESC) TO 'severity.csv' (HEADER);
COPY (SELECT d.fold,d.qc AS grade,d.sites,d.days,h.hours,
 max(d.station_mae) FILTER(d.model='s4') AS s4_day,
 max(d.station_mae) FILTER(d.model='s7') AS s7_day,
 max(d.station_mae) FILTER(d.model='s8') AS s8_day,
 max(h.mae) FILTER(d.model='s4') AS s4_hour,
 max(h.mae) FILTER(d.model='s7') AS s7_hour,
 max(h.mae) FILTER(d.model='s8') AS s8_hour
 FROM days d JOIN hours h ON d.fold=h.fold AND d.qc=h.grade AND d.model=h.model
 WHERE d.qc IN (2,3) GROUP BY ALL ORDER BY grade DESC,d.fold)
 TO 'comparison.csv' (HEADER);
COPY (SELECT fold,qc,sites,days,
 max(station_mae) FILTER(model='s4') AS s4,
 max(station_mae) FILTER(model='s7') AS s7,
 max(station_mae) FILTER(model='s8') AS s8
 FROM subset WHERE control='estimated' GROUP BY ALL ORDER BY qc DESC,fold)
 TO 'estimated.csv' (HEADER);
-- Descriptive pooling across folds uses published six-place means.
COPY (WITH h AS (
 SELECT grade,model,sum(hours) AS hours,round(sum(hours*mae)/sum(hours),5) AS hourly_mae,
 sum(errors_over_10) AS severe FROM hours GROUP BY 1,2),
 d AS (SELECT qc AS grade,model,sum(days) AS days,sum(crossing_errors) AS freeze_errors,
 round(sum(days*tmin_mae)/sum(days),5) AS tmin_mae,
 round(sum(days*tmax_mae)/sum(days),5) AS tmax_mae FROM days GROUP BY 1,2)
 SELECT * FROM h FULL JOIN d USING(grade,model) ORDER BY grade DESC,model)
 TO 'pooled.csv' (HEADER);
