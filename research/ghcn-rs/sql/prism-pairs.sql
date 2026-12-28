-- Run beside prism-*.csv and the original storm-score.csv.
CREATE TEMP VIEW scores AS FROM read_csv('prism-score.csv');
CREATE TEMP VIEW audit AS FROM read_csv('prism-audit.csv');
SELECT IF(count(*)=51 AND countif(s=b)=51,'ok',error('changed bridge control')) AS control_check
FROM scores s JOIN read_csv('storm-score.csv') b USING(station,method) WHERE method='bridge';
SELECT IF(count(*)=50 AND countif(covered)=41 AND sum(visible)=1241441
    AND sum(hidden)=57553 AND sum("natural")=16206 AND sum(hidden) FILTER(covered)=48261
    AND countif(covered AND abs(train_gauge_mm/train_grid_mm-ratio)<1e-9)=41,
    'ok',error('calendar or fit mismatch')) AS audit_check FROM audit;
CREATE TEMP TABLE paired AS
SELECT s.*,a.covered,b.mae AS base_mae, b.brier AS base_brier,
       abs(b.predicted_mm-b.truth_mm) AS base_volume_error
FROM scores s JOIN audit a ON a.station=s.station
JOIN scores b ON s.station=b.station AND b.method='bridge' AND s.n=b.n
AND s.truth_mm=b.truth_mm AND s.truth_p99=b.truth_p99 AND s.hits+s.misses=b.hits+b.misses;
SELECT IF(count(*)=300 AND count(DISTINCT (station,method))=300
    AND countif(NOT covered AND (mae<>base_mae OR brier<>base_brier
        OR abs(predicted_mm-truth_mm)<>base_volume_error))=0,
    'ok',error('unpaired scores or changed fallback')) AS pairs_check FROM paired;
COPY (
SELECT method,count(*) AS stations,sum(n) AS hours,
       round(avg(mae),6) AS mean_mae,round(avg(rmse),6) AS mean_rmse,
       round(avg(brier),6) AS mean_brier,round(avg(abs(predicted_mm-truth_mm)),4) AS mean_abs_volume_error_mm,
       round(avg(abs(predicted_p99-truth_p99)),4) AS mean_abs_p99_error_mm,
       countif(mae<base_mae) AS mae_wins,countif(mae=base_mae) AS mae_ties,
       countif(brier<base_brier) AS brier_wins,
       countif(abs(predicted_mm-truth_mm)<base_volume_error) AS volume_wins,
       round(100*(sum(predicted_mm)/sum(truth_mm)-1),3) AS pooled_bias_pct
FROM paired WHERE covered GROUP BY method ORDER BY method
) TO 'prism-pairs.csv' (HEADER);
