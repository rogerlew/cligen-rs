-- Paired station summaries, computed from the released decimal scores.
CREATE TEMP VIEW methods AS
SELECT * FROM read_csv('storm-score.csv') WHERE station<>'pooled'
UNION ALL
SELECT * FROM read_csv('window-fifty.csv') WHERE station<>'pooled' AND method IN ('annual','scaled');
CREATE TEMP TABLE pairs AS
SELECT m.*, b.mae AS base_mae, b.brier AS base_brier, b.method AS control
FROM methods m JOIN methods b USING(station,n,truth_mm,truth_p99)
WHERE b.method IN ('local','free','scaled');
SELECT IF(count(*)=50*8*3 AND count(DISTINCT (station,method,control))=count(*),
          'ok',error('unpaired hourly scores')) AS station_check FROM pairs;
COPY (
SELECT control,method,count(*) AS stations,sum(n) AS hours,
       round(avg(mae),6) AS mean_mae, round(avg(rmse),6) AS mean_rmse,
       round(avg(brier),6) AS mean_brier,
       round(avg(abs(truth_mm-predicted_mm)),4) AS mean_abs_volume_error_mm,
       round(avg(abs(truth_p99-predicted_p99)),4) AS mean_abs_p99_error_mm,
       countif(mae<base_mae) AS mae_wins,countif(mae=base_mae) AS mae_ties,
       countif(brier<base_brier) AS brier_wins,countif(brier=base_brier) AS brier_ties
FROM pairs GROUP BY control,method ORDER BY control,method
) TO 'storm-pairs.csv' (HEADER);
CREATE TEMP TABLE draws AS
SELECT s.method,s.predicted_mm,s.mae,s.rmse,s.precision,s.recall,s.hits,s.false_wet,
       s.predicted_p99,e.wet_p99_pred,e.predicted_events,e.missed,e.false_events,
       e.paired,e.onset_mae_h,e.duration_mae_h,e.max1_pred,e.max6_pred,e.max24_pred
FROM read_csv('storm-draws-score.csv') s JOIN read_csv('storm-draws-events.csv') e USING(method)
WHERE starts_with(s.method,'draw') AND s.n=e.hours AND s.n=57553 AND e.wet_hours=3745
AND e.observed_events=1205 AND s.truth_mm=4869;
SELECT IF(count(*)=32 AND count(DISTINCT method)=32,'ok',error('unpaired draws')) AS draw_check FROM draws;
COPY (
WITH metrics AS (UNPIVOT draws ON COLUMNS(* EXCLUDE(method)) INTO NAME metric VALUE value)
SELECT metric,count(*) AS members,round(min(value),6) AS minimum,
       round(median(value),6) AS median,round(max(value),6) AS maximum
FROM metrics GROUP BY metric ORDER BY metric
) TO 'storm-spread.csv' (HEADER);
