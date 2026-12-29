.bail on
SET threads=8;
SET memory_limit='10GB';
SET VARIABLE models=3;
ATTACH 'fixture.duckdb' AS f (READ_ONLY);
CREATE TEMP TABLE b AS SELECT * FROM f.development_blocks;
SET VARIABLE candidate='P7';
CREATE TEMP TABLE p AS SELECT block,t,g7 AS candidate_gauge,p7 AS candidate_rain,g5,p5,g6,p6,timed,donors
 FROM read_parquet('pred/*.parquet') AS current_run
 JOIN read_parquet('p2/*.parquet') AS base USING(block,t)
 JOIN read_parquet('p5/*.parquet') AS adjusted USING(block,t)
 JOIN read_parquet('p6/*.parquet') AS plain USING(block,t);
.read paired-score.sql
SELECT if(count(*)=116772*24 AND countif(candidate_rain<>p6 OR candidate_gauge IS DISTINCT FROM g6)=0,
 'pass',error('P6 and P7 differ on controlled days')) AS p7_control_parity
 FROM p JOIN b USING(block) WHERE kind<>'outage';
CREATE TEMP MACRO band(x) AS
 CASE WHEN x<0.254-1e-8 THEN 'dry' WHEN x<2.54-1e-8 THEN 'light' ELSE 'wet' END;
COPY (WITH paired AS (
 SELECT mm,candidate_mm,unnest(['P5','P6']) AS reference,unnest([x5,x6]) AS before_mm
 FROM matches WHERE field='daily' AND qc='V')
 SELECT reference,if(mm=0,'dry','wet') AS observed,band(before_mm) AS before_class,
 band(candidate_mm) AS p7_class,count(*) AS days,
 round(sum(abs(candidate_mm-mm)-abs(before_mm-mm)),6) AS total_absolute_error_change_mm
 FROM paired GROUP BY ALL ORDER BY 1,2,3,4) TO 'reports/transitions.csv' (HEADER);

-- Secondary diagnostic of observed amounts removed from P6 hits by the taper.
COPY (SELECT round(mm,4) AS observed_mm,count(*) AS days FROM matches
 WHERE field='daily' AND qc='V' AND mm>=0.254-1e-8
 AND x6>=0.254-1e-8 AND candidate_mm<0.254-1e-8
 GROUP BY 1 ORDER BY 1) TO 'reports/additional-misses.csv' (HEADER);
