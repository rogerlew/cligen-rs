-- Use the original screen for a veto, never to infer an observation.
-- An unaligned source can only veto positive recovery when all three
-- daily controls spanning the possible date offsets are dry.
SET threads=6;
SET memory_limit='5GB';
COPY (WITH context AS (
 SELECT station,dt,source,tenths, max(tenths) OVER w AS peak,count(*) OVER w AS n
 FROM 'daily.parquet'
 WINDOW w AS (PARTITION BY station ORDER BY dt RANGE BETWEEN INTERVAL 1 DAY PRECEDING AND INTERVAL 1 DAY FOLLOWING))
 SELECT station,list((dt-date '1980-01-01')::INT ORDER BY dt) AS days,
 list(if(pass,tenths,-2)::INT ORDER BY dt) mm10 FROM context
 LEFT JOIN (SELECT station,source,pass FROM 'baseline/alignment.parquet' WHERE pass) USING(station,source)
 WHERE pass OR (n=3 AND peak=0) GROUP BY station ORDER BY station)
 TO 'budgets.parquet';
