.bail on
SET threads=8;
SET memory_limit='10GB';
SET VARIABLE models=3;
ATTACH 'fixture.duckdb' AS f (READ_ONLY);
CREATE TEMP TABLE b AS SELECT * FROM f.development_blocks;
CREATE TEMP TABLE p AS SELECT q.*,g2,p2,g5,p5,timed,donors FROM read_parquet('pred/*.parquet') q
 JOIN read_parquet('p2/*.parquet') USING(block,t) JOIN read_parquet('p5/*.parquet') USING(block,t);
CREATE TEMP MACRO bad(x) AS (x IS NULL OR NOT isfinite(x) OR x<0);
SELECT if(count(*)=5497128 AND (SELECT count(*) FROM read_parquet('pred/*.parquet'))=5497128
 AND count(DISTINCT (block,t))=5497128 AND countif(id IS NULL OR t<core_start OR t>=core_end
 OR bad(p2) OR bad(p5) OR bad(p6) OR CASE WHEN t>=gauge_start AND t<gauge_end
 THEN bad(g2) OR bad(g5) OR bad(g6)
 ELSE g2 IS NOT NULL OR g5 IS NOT NULL OR g6 IS NOT NULL END)=0,
 'pass',error('invalid paired predictions')) AS predictions FROM p LEFT JOIN b USING(block);
SELECT if(count(*)=116772*24 AND countif(p6<>p5 OR g6 IS DISTINCT FROM g5)=0,
 'pass',error('P5 and P6 differ on controlled days')) AS control_parity
 FROM p JOIN b USING(block) WHERE kind<>'outage';
CREATE TEMP TABLE d AS SELECT block,t//24*24 AS t,sum(p2) AS p2,sum(p5) AS p5,sum(p6) AS p6,
 min(donors) donors,min(timed) timed FROM p GROUP BY 1,2;
CREATE TEMP TABLE controls AS SELECT d.*,kind,daily_mm,daily_qc FROM d JOIN b USING(block)
 JOIN f.training_daily c ON c.id=b.id AND c.t=d.t;
SELECT if(count(*)=229047 AND count(daily_mm)=116772 AND countif(
 (daily_mm IS NULL)<>(kind='outage') OR greatest(abs(p2-daily_mm),
 abs(p5-daily_mm),abs(p6-daily_mm))>1e-7)=0,'pass',error('daily conservation')) AS conservation FROM controls;
CREATE TEMP TABLE matches AS
 SELECT a.*,if(field='gauge',g2,p2) AS x2,if(field='gauge',g5,p5) AS x5,if(field='gauge',g6,p6) AS x6
 FROM answers a JOIN p USING(block,t) WHERE field IN ('gauge','direct')
 UNION ALL
 SELECT a.*,p2,p5,p6 FROM answers a JOIN d USING(block,t) WHERE field='daily';
SELECT if(count(*)=4791272 AND countif(qc='V')=4662070 AND countif(qc='E')=129202
 AND countif(bad(x2) OR bad(x5) OR bad(x6))=0 AND count(DISTINCT (block,t,field))=count(*),
 'pass',error('missing scores')) AS labels FROM matches;
CREATE TEMP TABLE errors AS
 WITH m AS (SELECT block,t,field,qc,mm,unnest(['P2','P5','P6']) AS model,
 unnest([x2,x5,x6]) AS pred FROM matches)
 SELECT block,t,field,qc,mm,model,pred,pred-mm AS err FROM m;

-- Locate changes in detection below and above the source reporting increment.
COPY (WITH classes AS (
 SELECT if(mm=0,'dry','wet') AS observed,
 CASE WHEN x5<0.254-1e-8 THEN 'dry' WHEN x5<2.54-1e-8 THEN 'light' ELSE 'wet' END AS p5_class,
 CASE WHEN x6<0.254-1e-8 THEN 'dry' WHEN x6<2.54-1e-8 THEN 'light' ELSE 'wet' END AS p6_class,
 abs(x6-mm)-abs(x5-mm) AS delta
 FROM matches WHERE field='daily' AND qc='V')
 SELECT observed,p5_class,p6_class,count(*) AS days,round(sum(delta),6) AS total_absolute_error_change_mm
 FROM classes GROUP BY ALL ORDER BY 1,2,3) TO 'reports/transitions.csv' (HEADER);
