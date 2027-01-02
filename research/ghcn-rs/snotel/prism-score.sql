.bail on
SET threads=8;
SET memory_limit='10GB';
SET VARIABLE models=4;
ATTACH 'fixture.duckdb' AS f (READ_ONLY);
CREATE TEMP TABLE b AS SELECT t.*,s.state,s.state<>'AK' AS covered
 FROM f.development_blocks t JOIN f.stations s USING(id);
CREATE TEMP TABLE p AS SELECT q.*,g7,p7,timed,donors FROM read_parquet('pred/*.parquet') q
 JOIN read_parquet('p7/*.parquet') ref USING(block,t) JOIN read_parquet('p2/*.parquet') base USING(block,t);
CREATE TEMP MACRO bad(x) AS (x IS NULL OR NOT isfinite(x) OR x<0);
SELECT if(count(*)=5497128 AND (SELECT count(*) FROM read_parquet('pred/*.parquet'))=5497128
 AND count(DISTINCT (block,t))=5497128 AND countif(id IS NULL OR t<core_start OR t>=core_end
 OR bad(p7) OR bad(p8) OR bad(p9) OR bad(p10) OR CASE WHEN t>=gauge_start AND t<gauge_end
 THEN bad(g7) OR bad(g8) OR bad(g9) OR bad(g10)
 ELSE g7 IS NOT NULL OR g8 IS NOT NULL OR g9 IS NOT NULL OR g10 IS NOT NULL END)=0,
 'pass',error('invalid paired predictions')) AS predictions FROM p LEFT JOIN b USING(block);
SELECT if(countif(NOT covered)=10177*24 AND countif(NOT covered AND (p7<>p8 OR g7 IS DISTINCT FROM g8))=0
 AND countif((NOT covered OR kind<>'outage') AND
 (p9<>p7 OR p10<>p7 OR g9 IS DISTINCT FROM g7 OR g10 IS DISTINCT FROM g7))=0,
 'pass',error('fallback or controlled-hour mismatch')) AS parity FROM p JOIN b USING(block);
CREATE TEMP TABLE d AS SELECT block,t//24*24 AS t,sum(p7) AS p7,sum(p8) AS p8,sum(p9) AS p9,sum(p10) AS p10,
 min(donors) donors,min(timed) timed FROM p GROUP BY 1,2;
CREATE TEMP TABLE controls AS SELECT d.*,kind,daily_mm,daily_qc FROM d JOIN b USING(block)
 JOIN f.training_daily c ON c.id=b.id AND c.t=d.t;
SELECT if(count(*)=229047 AND count(daily_mm)=116772 AND countif(
 (daily_mm IS NULL)<>(kind='outage') OR greatest(abs(p7-daily_mm),abs(p8-daily_mm),
 abs(p9-daily_mm),abs(p10-daily_mm))>1e-7)=0,'pass',error('daily conservation')) AS conservation FROM controls;
CREATE TEMP TABLE matches AS
 SELECT a.*,if(field='gauge',g7,p7) AS x7,if(field='gauge',g8,p8) AS x8,
 if(field='gauge',g9,p9) AS x9,if(field='gauge',g10,p10) AS x10
 FROM answers a JOIN p USING(block,t) WHERE field IN ('gauge','direct')
 UNION ALL
 SELECT a.*,p7,p8,p9,p10 FROM answers a JOIN d USING(block,t) WHERE field='daily';
SELECT if(count(*)=4791272 AND countif(qc='V')=4662070 AND countif(qc='E')=129202
 AND countif(covered AND field='daily' AND qc='V')=60685
 AND countif(bad(x7) OR bad(x8) OR bad(x9) OR bad(x10))=0 AND count(DISTINCT (block,t,field))=count(*),
 'pass',error('missing scores')) AS labels FROM matches JOIN b USING(block);
CREATE TEMP TABLE all_errors AS
 WITH m AS (SELECT block,t,field,qc,mm,unnest(['P7','P8','P9','P10']) AS model,
 unnest([x7,x8,x9,x10]) AS pred FROM matches)
 SELECT block,t,field,qc,mm,model,pred,pred-mm AS err,covered AS in_grid FROM m JOIN b USING(block);
-- The shared reports use only stations in PRISM's continental domain.
CREATE TEMP VIEW errors AS FROM all_errors WHERE in_grid;
COPY (SELECT CASE WHEN in_grid THEN 'CONUS' WHEN NOT in_grid THEN 'AK' ELSE 'all' END AS region,
 model,count(*) AS days,count(DISTINCT id) AS sites,round(avg(abs(err)),6) AS mae_mm,
 round(avg(err),6) AS bias_mm,round(sqrt(avg(err*err)),6) AS rmse_mm
 FROM all_errors JOIN b USING(block) WHERE field='daily' AND qc='V'
 GROUP BY GROUPING SETS ((model,in_grid),(model)) ORDER BY 1,2) TO 'reports/domain.csv' (HEADER);
COPY (WITH blocks AS (
 SELECT block,model,days,sum(pred)-sum(mm) AS volume_err,max(pred)-max(mm) AS peak_err,
 countif(pred>=0.254-1e-8)-countif(mm>=0.254-1e-8) AS wet_err
 FROM errors JOIN b USING(block) WHERE field='daily' AND qc='V' GROUP BY ALL HAVING count(*)=days)
 SELECT days,model,count(*) AS blocks,round(avg(abs(volume_err)),6) AS total_mae_mm,
 round(avg(abs(peak_err)),6) AS peak_mae_mm,round(avg(peak_err),6) AS peak_bias_mm,
 round(avg(wet_err),6) AS wet_day_bias FROM blocks GROUP BY ALL ORDER BY 1,2)
 TO 'reports/complete-outages.csv' (HEADER);
COPY (SELECT bucket,source,count(*) AS fits,sum(n) AS positive_grid_dates,
 round(min(factor),6) AS low,round(median(factor),6) AS median_factor,round(max(factor),6) AS high
 FROM read_csv('fit.csv',header=false,columns={sid:'INTEGER',season:'INTEGER',bucket:'INTEGER',
 n:'INTEGER',source:'VARCHAR',factor:'DOUBLE'}) GROUP BY ALL ORDER BY 1,2)
 TO 'reports/calibration.csv' (HEADER);

-- Compare aligned PRISM and the peer-only P2 estimate after budget scaling.
COPY (WITH peer AS (
 SELECT block,t//24*24 AS t,sum(p2) AS amount FROM 'p2/*.parquet' GROUP BY 1,2)
 SELECT CASE WHEN d.donors=0 THEN 'no_peers'
 WHEN d.p8>=0.254-1e-8 AND amount>=0.254-1e-8 THEN 'both_wet'
 WHEN d.p8>=0.254-1e-8 THEN 'prism_wet'
 WHEN amount>=0.254-1e-8 THEN 'peers_wet' ELSE 'both_dry' END AS class,
 model,count(*) AS days,countif(mm>0) AS observed_wet,
 round(avg(abs(err)),6) AS mae_mm,round(avg(err),6) AS bias_mm
 FROM errors e JOIN peer USING(block,t) JOIN d USING(block,t)
 WHERE field='daily' AND qc='V' GROUP BY ALL ORDER BY 1,2)
 TO 'reports/disagreement.csv' (HEADER);
-- Shape diagnostics only. Most sites have no direct hourly reference.
COPY (WITH peaks AS (
 SELECT block,t//24 AS day_index,max(p7) h7,max(p8) h8,max(p9) h9,max(p10) h10
 FROM p JOIN b USING(block) WHERE covered GROUP BY 1,2),
 long AS (SELECT block,unnest(['P7','P8','P9','P10']) AS model,unnest([h7,h8,h9,h10]) peak FROM peaks)
 SELECT kind='outage' AS outage,model,count(*) AS days,countif(peak>10) over_10,
 countif(peak>25) over_25,countif(peak>50) over_50,round(max(peak),6) AS largest_hour_mm
 FROM long JOIN b USING(block) GROUP BY ALL ORDER BY 1,2)
 TO 'reports/predicted-peaks.csv' (HEADER);
