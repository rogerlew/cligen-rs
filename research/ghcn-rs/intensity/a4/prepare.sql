.bail on
SET threads=1;
CREATE VIEW tr AS SELECT omitted AS fold,y,station,m,dom,depth,peak,p50 FROM 'nested/functions.parquet'
 JOIN 'days.parquet' USING(station,y,m,dom) WHERE model='Blend' AND phase=1 AND input_depth=depth;
SELECT IF(count(*)=22680 AND count(distinct(fold,y,station,m,dom))=22680
 AND countif(fold<>y AND fold BETWEEN 2019 AND 2022 AND depth>=1250 AND p50>1./48 AND p50<1)=22680,
 1,error('invalid nested folds')) FROM tr;
COPY (SELECT * FROM tr ORDER BY fold,y,station,m,dom) TO 'calibration.parquet' (FORMAT PARQUET);
COPY (SELECT station,y,m,dom,omitted,p50 FROM 'functions.parquet' WHERE omitted=0 AND model='Blend'
 ORDER BY y,station,m,dom) TO 'requests.parquet' (FORMAT PARQUET);
COPY (SELECT fold,count(*) AS train_dates,countif(depth>10000) AS deep_days,
 countif(peak=depth) AS at_one,countif(peak/depth=p50) AS ties,
 countif(peak<depth AND peak/depth>p50) AS pos,countif(peak/depth<p50) AS neg
 FROM tr GROUP BY fold ORDER BY fold) TO 'support.csv' (HEADER);
