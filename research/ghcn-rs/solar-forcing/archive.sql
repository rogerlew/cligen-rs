SET threads=8;
CREATE TABLE sites AS
WITH prior AS (SELECT column0 station FROM read_csv('@R@/solar/stations',delim=' ',header=false)
 UNION SELECT column0 FROM read_csv('@R@/solar-validation/targets',delim=' ',header=false))
SELECT i.*,CASE WHEN status='unmeasured' THEN 'apply' WHEN status!='included' THEN 'excluded'
 WHEN p.station IS NULL THEN 'confirm'
 ELSE (('0x'||left(sha256(i.station),16))::UBIGINT%5)::VARCHAR END AS fold
FROM 'inventory.csv' i LEFT JOIN prior p USING(station) ORDER BY i.station;
CREATE TABLE records AS SELECT parse_filename(filename,true) station,hour,truth,era
FROM read_parquet('source/*.parquet',filename=true) ORDER BY station,hour;
SELECT IF(count(*)=142 AND countif(fold='confirm')=18 AND countif(fold='apply')=16
 AND countif(status='included')=124 AND sum(accepted) FILTER(status='included')=3241412,
 'ok',error('inventory')) AS inventory FROM sites;
SELECT IF(count(*)=142 AND bool_and(n=26304 AND unique_hours=n AND lo=341888 AND hi=368191 AND
 leap=24 AND accepted=nobs AND valid=n AND (status!='included' OR (ends=2 AND accepted>=0.85*n))),
 'ok',error('calendar or support')) AS clock FROM sites JOIN
 (SELECT station,count(*) n,count(distinct hour) unique_hours,min(hour) lo,max(hour) hi,
 countif((TIMESTAMP '1980-01-01'+hour*INTERVAL '1 hour')::date=DATE '2020-02-29') leap,
 count(truth) nobs,countif(isfinite(era) AND era>=0 AND (truth IS NULL OR isfinite(truth) AND truth>=0)) valid,
 countif(hour IN (341888,368191) AND truth IS NOT NULL) ends FROM records GROUP BY station)
 USING(station);
-- Only the earlier visible inputs may contribute to the historical arm.
CREATE TABLE history AS SELECT parse_filename(filename,true) station,
 list(obs ORDER BY hour) AS obs,list(era ORDER BY hour) AS era
FROM read_parquet('@HIST@/*.parquet',filename=true) GROUP BY station ORDER BY station;
SELECT IF(count(*)=71 AND bool_and(len(obs)=26304 AND list_count(era)=26304 AND fold!='confirm'),
 'ok',error('history')) AS earlier FROM history JOIN sites USING(station);
CREATE TABLE operational AS SELECT station,lat,lon,offset_hours,utc+341880 AS hour,sol AS era
FROM '@WX@/weather.parquet' JOIN '@WX@/sites.csv' USING(station)
WHERE utc>=8 AND utc<26312 ORDER BY station,hour;
SELECT IF(count(*)=18*26304 AND count(distinct station)=18 AND count(distinct(station,hour))=18*26304 AND
 countif(station IN (SELECT station FROM sites))=0 AND countif(isfinite(era) AND era>=0)=18*26304,
 'ok',error('application axis')) AS application FROM operational;
COPY sites TO 'preflight.csv' (header);
