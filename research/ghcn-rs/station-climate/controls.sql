SET threads=6;
SET memory_limit='6GB';
ATTACH 'weather.duckdb' AS w (READ_ONLY);
CREATE TEMP TABLE sites AS FROM 'sites.csv';
-- Keep every raw report. This review is confined to this retrospective archive.
CREATE TEMP TABLE tail AS SELECT e.*,h.temp_c,CASE
 WHEN mm IN (152.4,203.2,228.6) OR (e.station='USW00003104' AND mm IN (759.5,762,764.5,767.1,769.6)) THEN 'previous'
 WHEN mm>=150 AND coalesce(daily_max,0)<mm/2 THEN 'large_mismatch'
 WHEN e.station='USW00024237' AND dt BETWEEN date '2010-04-02' AND date '2010-05-03' THEN 'stampede_pass'
 WHEN coalesce(daily_max,0)<mm/2 AND era_sum<20 AND coalesce(highest,0)<10
 AND (daily_max IS NOT NULL OR temp_c<10) THEN 'weak_support'
 ELSE 'retained' END AS reason
 FROM 'spike.csv' e JOIN w.hourly h ON h.station=e.station AND h.utc_start=timestamp '1980-01-01'+hr*interval 1 hour;
SELECT IF(count(*)=964 AND count(DISTINCT(station,hr))=964,'pass',error('extreme inventory')) FROM tail;
-- Inspect residual clusters after the single-report exclusions. Use surrounding
-- 36-hour sums from both forcing sources, not a disagreement with one gauge.
CREATE TEMP TABLE clusters AS
 WITH residual AS (
 SELECT e.*,round(raw_mm-coalesce(rejected,0),1) AS remaining_mm
 FROM 'episodes.parquet' e LEFT JOIN (SELECT station,dt,sum(mm) rejected FROM tail
 WHERE reason<>'retained' GROUP BY 1,2) USING(station,dt))
 SELECT * FROM residual
 WHERE (remaining_mm>=100 AND era<remaining_mm*.2 AND coalesce(nearby,0)<remaining_mm*.25
 AND ((tm<=10 AND coalesce(dmax,0)<remaining_mm*.5) OR (tm<=0 AND era<1 AND d IS NULL)
 OR (station='USW00013889' AND dt BETWEEN date '2005-06-19' AND date '2005-06-21' AND d=0)
 OR (station='USW00012882' AND dt=date '2014-07-23' AND dmax<=32)))
 OR (station='USW00024237' AND dt=date '2010-04-08');
COPY (FROM clusters ORDER BY station,dt) TO '../artifacts/clusters.csv' (HEADER);
CREATE TEMP TABLE extra AS SELECT station,hr,precipitation AS mm,dt FROM 'weather/obs/*.parquet' o
 JOIN clusters c USING(station) WHERE hr>=a AND hr<a+24 AND precipitation>0
 UNION ALL SELECT station,hr,precipitation,date '2018-11-26' FROM 'weather/obs/USW00024106.parquet' JOIN sites USING(station)
 WHERE date '1980-01-01'+((hr+offset_hours)//24)::int=date '2018-11-26' AND precipitation=20.3;
UPDATE tail SET reason='episode' FROM extra x WHERE tail.station=x.station AND tail.hr=x.hr AND reason='retained';
INSERT INTO tail BY NAME SELECT x.*,h.temp_c,'episode' AS reason FROM extra x
 JOIN w.hourly h ON h.station=x.station AND h.utc_start=timestamp '1980-01-01'+x.hr*interval 1 hour
 ANTI JOIN tail t ON t.station=x.station AND t.hr=x.hr;
COPY (FROM tail ORDER BY station,hr) TO '../artifacts/extremes.csv' (HEADER);
COPY (SELECT station,hr,mm FROM tail WHERE reason<>'retained' ORDER BY station,hr) TO 'excluded.csv' (HEADER);
SELECT reason,count(*),count(DISTINCT station),max(mm) FROM tail GROUP BY 1;
CREATE TEMP TABLE visible AS
 SELECT station,date '1980-01-01'+((hr+offset_hours)//24)::INTEGER AS dt,
 IF(count(precipitation)=24,sum(round(precipitation*10)::BIGINT),NULL) AS total
 FROM 'weather/obs/*.parquet' JOIN sites USING(station) ANTI JOIN 'excluded.csv' USING(station,hr) GROUP BY 1,2;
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
