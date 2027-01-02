.bail on
SET threads=8;
SET memory_limit='10GB';
ATTACH 'fixture.duckdb' AS f (READ_ONLY);
CREATE TEMP TABLE b AS SELECT * FROM f.development_blocks;
CREATE TEMP TABLE p AS FROM read_parquet('pred/*.parquet');
CREATE TEMP MACRO bad(x) AS (x IS NULL OR NOT isfinite(x) OR x<0);
SELECT if(count(*)=5497128 AND count(DISTINCT (block,t))=5497128
 AND countif(id IS NULL OR t<core_start OR t>=core_end OR bad(p0) OR bad(p1) OR bad(p2)
 OR CASE WHEN t>=gauge_start AND t<gauge_end THEN bad(g0) OR bad(g1) OR bad(g2)
 ELSE g0 IS NOT NULL OR g1 IS NOT NULL OR g2 IS NOT NULL END)=0,
 'pass',error('invalid predictions')) AS predictions FROM p LEFT JOIN b USING(block);
CREATE TEMP TABLE d AS SELECT block,t//24*24 AS t,sum(p0) AS p0,sum(p1) AS p1,sum(p2) AS p2,
 min(donors) donors,min(timed) timed,bool_and(bounded) bounded,bool_and(flat) flat
 FROM p GROUP BY 1,2;
CREATE TEMP TABLE controls AS SELECT d.*,kind,daily_mm,daily_qc FROM d JOIN b USING(block)
 JOIN f.training_daily c ON c.id=b.id AND c.t=d.t;
SELECT if(count(*)=229047 AND count(daily_mm)=116772 AND countif(
 (daily_mm IS NULL)<>(kind='outage') OR abs(p0-daily_mm)>1e-7 OR abs(p1-daily_mm)>1e-7
 OR abs(p2-daily_mm)>1e-7)=0,'pass',error('daily conservation')) AS conservation FROM controls;
COPY (SELECT kind,count(*) AS days,countif(donors=0) AS no_peer_days,countif(timed>0) AS donor_shape_days,
 countif(daily_mm>0) AS wet_controls,countif(daily_mm>0 AND timed>0) AS wet_with_shape,
 count(DISTINCT block) FILTER(bounded) AS constrained_blocks,count(DISTINCT block) FILTER(flat) AS zero_weight_blocks
 FROM controls GROUP BY 1 ORDER BY 1) TO 'reports/coverage.csv' (HEADER);

CREATE TEMP TABLE matches AS
 SELECT a.*,CASE WHEN field='gauge' THEN g0 ELSE p0 END AS x0,
 CASE WHEN field='gauge' THEN g1 ELSE p1 END AS x1,
 CASE WHEN field='gauge' THEN g2 ELSE p2 END AS x2
 FROM answers a JOIN p USING(block,t) WHERE field IN ('gauge','direct')
 UNION ALL
 SELECT a.*,p0,p1,p2 FROM answers a JOIN d USING(block,t) WHERE field='daily';
SELECT if(count(*)=4791272 AND countif(qc='V')=4662070 AND countif(qc='E')=129202
 AND countif(bad(x0) OR bad(x1) OR bad(x2))=0 AND count(DISTINCT (block,t,field))=count(*),
 'pass',error('missing scores')) AS labels FROM matches;
CREATE TEMP TABLE errors AS
 WITH m AS (SELECT block,t,field,qc,mm,unnest(['P0','P1','P2']) AS model,unnest([x0,x1,x2]) AS pred FROM matches)
 SELECT block,t,field,qc,mm,model,pred,pred-mm AS err FROM m;
COPY (WITH per_site AS (
 SELECT field,id,avg(abs(x0-mm)) a,avg(abs(x1-mm)) b1,avg(abs(x2-mm)) c
 FROM matches JOIN b USING(block) WHERE qc='V' AND kind='outage' AND field<>'direct' GROUP BY ALL)
 SELECT field,count(*) AS stations,countif(c<a-1e-8) AS p2_beats_p0,countif(c>a+1e-8) AS p0_beats_p2,
 countif(c<b1-1e-8) AS p2_beats_p1,countif(c>b1+1e-8) AS p1_beats_p2
 FROM per_site GROUP BY 1 ORDER BY 1) TO 'reports/stations.csv' (HEADER);
SET VARIABLE models=3;
