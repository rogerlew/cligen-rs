-- Compare all events and the matched-support diagnostic with equal site weights.
.bail on
SET threads=1;
SELECT IF(count(*)=31818 AND countif(a.level=b.level)=31818,
 'pass',error('constant changes altered support')) AS matched
FROM 'draws.parquet' a JOIN 'flat/draws.parquet' b USING(key);
COPY (WITH site AS (
 SELECT a.station,a.model,avg(a.crps) AS retro,avg(b.crps) AS matched,avg(c.crps) AS pre
 FROM 'scores.parquet' a JOIN 'flat/scores.parquet' b USING(key,model,station)
 JOIN 'pre_scores.parquet' c USING(key,model,station)
 WHERE a.model!='rain' GROUP BY ALL
)
SELECT model,count(*) AS sites,round(avg(retro),8) AS retro_crps,
 round(avg(pre),8) AS i4_crps,round(avg(matched),8) AS matched_crps,
 round(100*(1-avg(retro)/avg(pre)),6) AS gain_over_i4_pct,
 round(100*(1-avg(retro)/avg(matched)),6) AS gain_over_matched_pct
FROM site GROUP BY model ORDER BY model) TO 'contrast.csv' (HEADER);
