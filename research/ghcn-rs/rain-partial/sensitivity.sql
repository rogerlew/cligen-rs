-- Exploratory leave-one-block-out diagnostic. Retain the original scores.
CREATE VIEW d AS FROM 'scores/*.parquet' WHERE NOT midnight;
CREATE VIEW flagged AS SELECT *,station='USW00023141' AND start=274880 AS suspect FROM d;
SELECT IF(count(*)=7 AND bool_and(gap=12 AND abs(actual-2032)<1e-6 AND peak=678.2 AND depth=0 AND dates=0),
 'ok',error('suspect block changed')) FROM flagged WHERE suspect;
COPY (SELECT coalesce(left(station,3),'all') AS network,model,count(*) AS blocks,
 round(100*(sum(depth)/sum(actual)-1),4) AS pct_bias,round(sum(ae)/sum(gap),6) AS hourly_mae,
 round(avg(abs(depth-actual)),6) AS block_mae,countif(peak>10) AS heavy,
 round(avg(peak) FILTER(peak>10),4) AS heavy_observed,
 round(avg(high) FILTER(peak>10),4) AS heavy_predicted
 FROM flagged WHERE NOT suspect AND (left(station,3) IN ('USC','USW'))
 GROUP BY GROUPING SETS ((left(station,3),model),(model))
 HAVING network IN ('USW','all') ORDER BY 1,2)
 TO '../../artifacts/validation-sensitivity.csv' (HEADER);
