CREATE TEMP MACRO bad(x) AS (x IS NULL OR NOT isfinite(x) OR x<0);
SELECT if(count(*)=5497128 AND (SELECT count(*) FROM read_parquet('pred/*.parquet'))=5497128
 AND count(DISTINCT (block,t))=5497128 AND countif(id IS NULL OR t<core_start OR t>=core_end
 OR bad(candidate_rain) OR bad(p5) OR bad(p6) OR CASE WHEN t>=gauge_start AND t<gauge_end
 THEN bad(candidate_gauge) OR bad(g5) OR bad(g6)
 ELSE candidate_gauge IS NOT NULL OR g5 IS NOT NULL OR g6 IS NOT NULL END)=0,
 'pass',error('invalid paired predictions')) AS predictions FROM p LEFT JOIN b USING(block);
SELECT if(count(*)=116772*24 AND countif(p6<>p5 OR g6 IS DISTINCT FROM g5)=0,
 'pass',error('P5 and P6 differ on controlled days')) AS control_parity
 FROM p JOIN b USING(block) WHERE kind<>'outage';
CREATE TEMP TABLE d AS SELECT block,t//24*24 AS t,sum(candidate_rain) AS candidate_rain,sum(p5) AS p5,sum(p6) AS p6,
 min(donors) donors,min(timed) timed FROM p GROUP BY 1,2;
CREATE TEMP TABLE controls AS SELECT d.*,kind,daily_mm,daily_qc FROM d JOIN b USING(block)
 JOIN f.training_daily c ON c.id=b.id AND c.t=d.t;
SELECT if(count(*)=229047 AND count(daily_mm)=116772 AND countif(
 (daily_mm IS NULL)<>(kind='outage') OR greatest(abs(candidate_rain-daily_mm),
 abs(p5-daily_mm),abs(p6-daily_mm))>1e-7)=0,'pass',error('daily conservation')) AS conservation FROM controls;
CREATE TEMP TABLE matches AS
 SELECT a.*,if(field='gauge',candidate_gauge,candidate_rain) AS candidate_mm,if(field='gauge',g5,p5) AS x5,if(field='gauge',g6,p6) AS x6
 FROM answers a JOIN p USING(block,t) WHERE field IN ('gauge','direct')
 UNION ALL
 SELECT a.*,candidate_rain,p5,p6 FROM answers a JOIN d USING(block,t) WHERE field='daily';
SELECT if(count(*)=4791272 AND countif(qc='V')=4662070 AND countif(qc='E')=129202
 AND countif(bad(candidate_mm) OR bad(x5) OR bad(x6))=0 AND count(DISTINCT (block,t,field))=count(*),
 'pass',error('missing scores')) AS labels FROM matches;
CREATE TEMP TABLE errors AS
 WITH m AS (SELECT block,t,field,qc,mm,unnest([getvariable('candidate'),'P5','P6']) AS model,
 unnest([candidate_mm,x5,x6]) AS pred FROM matches)
 SELECT block,t,field,qc,mm,model,pred,pred-mm AS err FROM m;
