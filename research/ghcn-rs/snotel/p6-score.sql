.bail on
SET threads=8;
SET memory_limit='10GB';
SET VARIABLE models=3;
ATTACH 'fixture.duckdb' AS f (READ_ONLY);
CREATE TEMP TABLE b AS SELECT * FROM f.development_blocks;
SET VARIABLE candidate='P2';
CREATE TEMP TABLE p AS SELECT q.*,g2 AS candidate_gauge,p2 AS candidate_rain,g5,p5,timed,donors FROM read_parquet('pred/*.parquet') q
 JOIN read_parquet('p2/*.parquet') USING(block,t) JOIN read_parquet('p5/*.parquet') USING(block,t);
.read paired-score.sql

-- Locate changes in detection below and above the source reporting increment.
COPY (WITH classes AS (
 SELECT if(mm=0,'dry','wet') AS observed,
 CASE WHEN x5<0.254-1e-8 THEN 'dry' WHEN x5<2.54-1e-8 THEN 'light' ELSE 'wet' END AS p5_class,
 CASE WHEN x6<0.254-1e-8 THEN 'dry' WHEN x6<2.54-1e-8 THEN 'light' ELSE 'wet' END AS p6_class,
 abs(x6-mm)-abs(x5-mm) AS delta
 FROM matches WHERE field='daily' AND qc='V')
 SELECT observed,p5_class,p6_class,count(*) AS days,round(sum(delta),6) AS total_absolute_error_change_mm
 FROM classes GROUP BY ALL ORDER BY 1,2,3) TO 'reports/transitions.csv' (HEADER);
