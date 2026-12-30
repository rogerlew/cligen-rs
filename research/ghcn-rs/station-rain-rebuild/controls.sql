.bail on
SET threads=6; SET memory_limit='5GB';
CREATE TEMP TABLE sites AS FROM 'sites.csv';
CREATE TEMP TABLE tail AS FROM '../artifacts/extremes.csv';
CREATE TEMP TABLE visible AS
 SELECT station,date '1980-01-01'+((hr+offset_hours)//24)::INTEGER AS dt,
 IF(count(precipitation)=24,sum(round(precipitation*10)::BIGINT),NULL) AS total
 FROM 'ingested/*.parquet' JOIN sites USING(station) GROUP BY 1,2;
-- Regenerate the full calendar, including dates with 24 exclusions.
CREATE TEMP TABLE calendar AS
 SELECT station,dt::DATE AS dt,first_day,offset_hours,lo,hi FROM sites,
 LATERAL range(first_day,last_day+1,interval 1 day) t(dt);
SELECT IF(count(*)=8898006 AND countif(month(dt)=2 AND day(dt)=29)=6178,'ok',error('station dates')) FROM calendar;
CREATE TEMP TABLE daily AS SELECT * FROM 'daily.parquet' d WHERE NOT EXISTS
 (SELECT 1 FROM tail t WHERE t.station=d.station AND reason IN ('stampede_pass','large_mismatch','weak_support')
 AND d.dt BETWEEN t.dt-1 AND t.dt+1 AND d.tenths>=t.mm*8);
CREATE TEMP TABLE alignment AS WITH triples AS (
 SELECT station,dt,total,lag(total) OVER w AS prev,lead(total) OVER w AS nxt FROM calendar LEFT JOIN visible USING(station,dt)
 WINDOW w AS (PARTITION BY station ORDER BY dt)),
 scores AS (
 SELECT station,source,count(*) AS n,countif(abs(total-tenths)*10<=greatest(100,tenths)) AS matches,
 sum(abs(total-tenths) ORDER BY dt)/10. AS err,sum(abs(prev-tenths) ORDER BY dt)/10. AS earlier,sum(abs(nxt-tenths) ORDER BY dt)/10. AS later
 FROM triples JOIN daily USING(station,dt)
 WHERE total IS NOT NULL AND prev IS NOT NULL AND nxt IS NOT NULL AND (total>0 OR tenths>0)
 GROUP BY 1,2)
 SELECT *,n>=30 AND matches*5>=n*4 AND err<least(earlier,later) AS pass FROM scores;
COPY (FROM alignment ORDER BY station,source) TO 'alignment.parquet' (FORMAT parquet);
COPY (SELECT station,list(IF(pass,tenths/10.,NULL) ORDER BY dt) AS totals
 FROM calendar LEFT JOIN daily USING(station,dt) LEFT JOIN alignment USING(station,source)
 GROUP BY 1 ORDER BY 1) TO 'control.parquet' (FORMAT parquet);
COPY (FROM daily ANTI JOIN (SELECT DISTINCT station FROM alignment WHERE pass) USING(station)
 ORDER BY station,dt) TO 'unaligned.parquet' (FORMAT parquet);
COPY (SELECT DISTINCT station FROM 'unaligned.parquet' ORDER BY 1) TO 'ids' (HEADER false);
SELECT count(*),countif(pass),count(DISTINCT station) FILTER(pass) FROM alignment;
COPY (WITH new AS (SELECT DISTINCT station FROM alignment WHERE pass),old AS (SELECT DISTINCT station FROM 'baseline/alignment.parquet' WHERE pass)
 SELECT s.station,old.station IS NOT NULL AS original,new.station IS NOT NULL AS revised FROM sites s LEFT JOIN new USING(station) LEFT JOIN old USING(station)
 WHERE (old.station IS NULL)<>(new.station IS NULL) ORDER BY 1) TO '../artifacts/alignment-change.csv' (HEADER);
