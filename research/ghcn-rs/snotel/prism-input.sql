.bail on
-- Same session as baseline-input.sql and experiment-input.sql.
CREATE TEMP TABLE prism_days AS
 SELECT sid,date_diff('day',DATE '1996-01-01',p.d)::INT AS day_index,p.mm
 FROM 'precip.parquet' p JOIN roster USING(id,lat,lon)
 JOIN (SELECT id FROM stations WHERE state<>'AK' AND utc_offset=-8) USING(id);
WITH sites AS (SELECT sid,count(*) AS n,count(DISTINCT day_index) AS dates,
 min(day_index) AS lo,max(day_index) AS hi,countif(mm IS NULL OR mm<0 OR NOT isfinite(mm)) AS bad
 FROM prism_days GROUP BY sid)
SELECT if(count(*)=508 AND countif(n<>9498 OR dates<>9498 OR lo<>0 OR hi<>9497 OR bad<>0)=0,
 'pass',error('PRISM roster or days')) AS prism_check FROM sites;
SELECT if(count(*)=111725 AND countif(kind='outage')=8082 AND sum(days)=218870
 AND sum(days) FILTER(kind='outage')=107446 AND min(mask_start)>=140280 AND max(mask_end)<=368160,
 'pass',error('incomplete PRISM edge or altered mask')) AS support
 FROM development_blocks JOIN stations USING(id) WHERE state<>'AK';
CREATE TEMP TABLE calibration AS
 SELECT sid,t FROM training_daily JOIN roster USING(id)
 WHERE utc_offset=-8 AND daily_qc='V' AND daily_mm IS NOT NULL AND t>=140280 AND t<368160;
SELECT if(count(*)=1585312 AND count(DISTINCT sid)=508,'pass',error('paired V support')) AS visible FROM calibration;
COPY (FROM prism_days ORDER BY sid,day_index) TO 'prism-days.parquet';
COPY (FROM calibration ORDER BY sid,t) TO 'calibration.parquet';
