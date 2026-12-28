-- Pair the same covered target hours in all comparisons. Lower errors win.
CREATE TEMP TABLE scores AS
FROM read_csv('score.csv') WHERE station<>'covered' AND NOT ends_with(method,'-first')
UNION ALL
FROM read_csv('prism-score.csv') WHERE method IN ('bridge','corrected_fraction');
CREATE TEMP TABLE comparisons (model VARCHAR, reference_model VARCHAR);
INSERT INTO comparisons VALUES
 ('mice-weather','mice-station'), ('mice-prism','mice-weather'),
 ('mice-weather-no-anchors','mice-station-no-anchors'),
 ('mice-prism-no-anchors','mice-weather-no-anchors'),
 ('mice-station-no-anchors','mice-station'),
 ('mice-weather-no-anchors','mice-weather'),
 ('mice-prism-no-anchors','mice-prism'),
 ('mice-weather-no-anchors','bridge'),
 ('mice-prism-no-anchors','corrected_fraction');
CREATE TEMP TABLE pairs AS
SELECT c.*,s.station,s.n,s.mae,s.rmse,s.brier,s.predicted_mm,s.truth_mm,
       b.mae AS ref_mae,b.rmse AS ref_rmse,b.brier AS ref_brier,b.predicted_mm AS ref_mm
FROM comparisons c JOIN scores s ON s.method=c.model
JOIN scores b ON b.method=c.reference_model AND b.station=s.station
AND s.n=b.n AND s.truth_mm=b.truth_mm AND s.hits+s.misses=b.hits+b.misses;
SELECT IF(count(*)=9 AND bool_and(stations=41 AND rows=41 AND hours=48261),
       'ok',error('different support')) AS support
FROM (SELECT count(DISTINCT station) AS stations,count(*) AS rows,sum(n) AS hours
      FROM pairs GROUP BY model,reference_model);
COPY (
SELECT model, reference_model,count(*) AS sites,sum(n) AS hours,
       countif(mae<ref_mae) AS mae_wins,countif(mae=ref_mae) AS mae_ties,
       countif(rmse<ref_rmse) AS rmse_wins,countif(rmse=ref_rmse) AS rmse_ties,
       countif(brier<ref_brier) AS brier_wins,countif(brier=ref_brier) AS brier_ties,
       countif(abs(predicted_mm-truth_mm)<abs(ref_mm-truth_mm)) AS absolute_volume_wins,
       round(avg(mae-ref_mae),6) AS equal_site_delta_mae,
       round(avg(rmse-ref_rmse),6) AS equal_site_delta_rmse,
       round(avg(brier-ref_brier),6) AS equal_site_delta_brier
FROM pairs GROUP BY model,reference_model ORDER BY model,reference_model
) TO 'pairs.csv' (HEADER);
