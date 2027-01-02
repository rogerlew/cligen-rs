-- Run in the private staging directory. Keep station-level data in Parquet.
SET threads=1;
CREATE TEMP TABLE sites AS SELECT * FROM 'lookup.csv';
CREATE TEMP TABLE features AS SELECT * FROM 'features.csv';
CREATE TEMP TABLE months AS SELECT m.*,s.class,s.factor FROM 'months.csv' m JOIN sites s USING(station);
CREATE TEMP TABLE results AS SELECT * FROM 'folds.csv';
SELECT IF(count(*)=5543 AND count(distinct station)=5543,'ok',error('stations')) FROM sites;
SELECT IF(count(*)=202*12 AND count(distinct(station,month))=202*12
  AND bool_and((complete_months>0)=(mx1_mm_h IS NOT NULL)
    AND (factor IS NOT NULL AND complete_months>0)=(mx05_in_h IS NOT NULL)
    AND (mx05_in_h IS NULL OR abs(mx05_in_h*25.4-mx1_mm_h*factor)<1e-9)),
    'ok',error('I0 months')) FROM months;
CREATE TEMP TABLE eligible AS SELECT station,class FROM features JOIN sites USING(station)
WHERE wet_days>=100 AND factor IS NOT NULL;
SELECT IF(count(*)=2*(SELECT count(*) FROM eligible) AND count(distinct(station,split))=count(*)
    AND bool_and(split IN ('class','tile') AND isfinite(ridge) AND published=factor
    AND ntrain=(SELECT count(*) FROM eligible)-nheld),
    'ok',error('fold assignment')) FROM (
 SELECT *,count(*) OVER (PARTITION BY split,fold) nheld
 FROM results JOIN eligible USING(station,class) JOIN sites USING(station,class));
COPY (FROM sites ORDER BY station) TO 'factors.parquet' (FORMAT PARQUET,COMPRESSION ZSTD);
COPY (FROM months ORDER BY station,month) TO 'i0.parquet' (FORMAT PARQUET,COMPRESSION ZSTD);
COPY (FROM features ORDER BY station) TO 'features.parquet' (FORMAT PARQUET,COMPRESSION ZSTD);
COPY (FROM results ORDER BY split,station) TO 'holdouts.parquet' (FORMAT PARQUET,COMPRESSION ZSTD);

COPY (SELECT class,gauges,factor,count(*) stations,count(complete_days) dev,
 count(*) FILTER (WHERE wet_days>=100 AND factor IS NOT NULL) scored
 FROM sites LEFT JOIN features USING(station) GROUP BY ALL ORDER BY class)
 TO 'coverage.csv' (HEADER);
COPY (SELECT month,count(mx1_mm_h) with_hourly,count(mx05_mm_h) adjusted,
 sum(complete_months) instances,max(complete_months) best_years,
 countif(complete_months>=24 AND factor IS NOT NULL) supported_24
 FROM months GROUP BY month ORDER BY month) TO 'support.csv' (HEADER);
CREATE TEMP TABLE errors AS
SELECT split,fold,class,model,prediction-published AS e
FROM (UNPIVOT results ON pooled,train_mean,ridge INTO NAME model VALUE prediction);
-- Each class votes once in the class exercise. Each station votes once for tiles.
CREATE TEMP TABLE per_fold AS
SELECT split,fold,model,count(*) n,avg(e) bias,avg(abs(e)) mae,avg(e*e) mse
FROM errors GROUP BY ALL;
COPY (SELECT split,fold,model,n,round(bias,8) bias,round(mae,8) mae,round(sqrt(mse),8) rmse
 FROM per_fold ORDER BY split,fold,model) TO 'by-fold.csv' (HEADER);
COPY (WITH grouped AS (SELECT *,if(split='class',1,n) AS w FROM per_fold)
 SELECT split,model,count(*) folds,sum(n) stations,round(sum(w*bias)/sum(w),8) bias,
 round(sum(w*mae)/sum(w),8) mae,round(sqrt(sum(w*mse)/sum(w)),8) rmse
 FROM grouped GROUP BY ALL ORDER BY split,model) TO 'scores.csv' (HEADER);

-- Post-fit sensitivity only. Hold predictions fixed and vary evaluation weights.
COPY (WITH per_class AS (
 SELECT split,model,class,count(*) n,sum(abs(e)) total,avg(abs(e)) mae
 FROM errors GROUP BY ALL)
 SELECT split,model,round(sum(total)/sum(n),8) equal_station_mae,
 round(avg(mae),8) equal_class_mae
 FROM per_class GROUP BY ALL ORDER BY split,model) TO 'sensitivity.csv' (HEADER);
