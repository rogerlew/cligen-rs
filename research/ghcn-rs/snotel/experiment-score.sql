.bail on
SET threads=8;
SET memory_limit='10GB';
SET VARIABLE models=4;
ATTACH 'fixture.duckdb' AS f (READ_ONLY);
CREATE TEMP TABLE b AS SELECT * FROM f.development_blocks;
CREATE TEMP TABLE p AS SELECT q.*,g2,p2,timed,donors,bounded FROM read_parquet('pred/*.parquet') q
 JOIN read_parquet('p2/*.parquet') USING(block,t);
CREATE TEMP MACRO bad(x) AS (x IS NULL OR NOT isfinite(x) OR x<0);
SELECT if(count(*)=5497128 AND (SELECT count(*) FROM read_parquet('pred/*.parquet'))=5497128
 AND count(DISTINCT (block,t))=5497128 AND countif(id IS NULL OR t<core_start OR t>=core_end
 OR bad(p2) OR bad(p3) OR bad(p4) OR bad(p5) OR CASE WHEN t>=gauge_start AND t<gauge_end
 THEN bad(g2) OR bad(g3) OR bad(g4) OR bad(g5)
 ELSE g2 IS NOT NULL OR g3 IS NOT NULL OR g4 IS NOT NULL OR g5 IS NOT NULL END)=0,
 'pass',error('invalid paired predictions')) AS predictions FROM p LEFT JOIN b USING(block);
CREATE TEMP TABLE d AS SELECT block,t//24*24 AS t,sum(p2) AS p2,sum(p3) AS p3,sum(p4) AS p4,sum(p5) AS p5,
 min(donors) donors,min(timed) timed,bool_and(bounded) bounded FROM p GROUP BY 1,2;
CREATE TEMP TABLE controls AS SELECT d.*,kind,daily_mm,daily_qc FROM d JOIN b USING(block)
 JOIN f.training_daily c ON c.id=b.id AND c.t=d.t;
SELECT if(count(*)=229047 AND count(daily_mm)=116772 AND countif(
 (daily_mm IS NULL)<>(kind='outage') OR greatest(abs(p2-daily_mm),abs(p3-daily_mm),
 abs(p4-daily_mm),abs(p5-daily_mm))>1e-7)=0,'pass',error('daily conservation')) AS conservation FROM controls;
CREATE TEMP TABLE matches AS
 SELECT a.*,if(field='gauge',g2,p2) AS x2,if(field='gauge',g3,p3) AS x3,
 if(field='gauge',g4,p4) AS x4,if(field='gauge',g5,p5) AS x5
 FROM answers a JOIN p USING(block,t) WHERE field IN ('gauge','direct')
 UNION ALL
 SELECT a.*,p2,p3,p4,p5 FROM answers a JOIN d USING(block,t) WHERE field='daily';
SELECT if(count(*)=4791272 AND countif(qc='V')=4662070 AND countif(qc='E')=129202
 AND countif(bad(x2) OR bad(x3) OR bad(x4) OR bad(x5))=0 AND count(DISTINCT (block,t,field))=count(*),
 'pass',error('missing scores')) AS labels FROM matches;
CREATE TEMP TABLE errors AS
 WITH m AS (SELECT block,t,field,qc,mm,unnest(['P2','P3','P4','P5']) AS model,
 unnest([x2,x3,x4,x5]) AS pred FROM matches)
 SELECT block,t,field,qc,mm,model,pred,pred-mm AS err FROM m;
