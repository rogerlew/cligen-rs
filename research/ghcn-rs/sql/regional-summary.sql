-- Recompute station-weighted summaries from the frozen, rounded station rows.
CREATE TEMP VIEW scores AS FROM read_csv(getvariable('scores'))
 WHERE starts_with(scope,'US');
SELECT field,method,count(*) AS stations,
       round(avg(mae),7) AS mean_station_mae,round(avg(rmse),7) AS mean_station_rmse,
       round(avg(abs(bias)),7) AS mean_station_abs_bias,
       round(avg(abs(p99_predicted-p99_actual)),6) AS mean_station_abs_p99_error,
       round(avg(abs(predicted_mm-actual_mm)),5) AS mean_station_volume_error_mm,
       countif(no_donor=hours) FILTER (no_donor IS NOT NULL) AS no_gauge_sites
FROM scores GROUP BY field,method ORDER BY field,method;
