CREATE TABLE sites AS SELECT s.*,date '1980-01-01'+((lo+offset_hours)//24)::INT AS first_day,
 date '1980-01-01'+((hi+offset_hours)//24)::INT AS stop_day,
 station IN (SELECT station FROM 'prior/alignment.parquet' WHERE pass) AS aligned FROM 'sites.csv' s;
SELECT IF(count(*)=1496 AND count(DISTINCT station)=1496 AND countif(aligned)=64
 AND sum(hi-lo)=65568840 AND sum(accepted)=36339874 AND bool_and(first_day=make_date(first_year,1,1)
 AND stop_day=make_date(first_year+5,1,1) AND (hi-lo)=24*(stop_day-first_day)
 AND (lo+offset_hours)%24=0 AND coverage>=0.2 AND coverage<0.9),'ok',error('calendar')) FROM sites;
SELECT IF(sum(visible)=33774311 AND sum(h1+h6+h12+h24)=2565562 AND sum(missing+visible+h1+h6+h12+h24)=65568840,
 'ok',error('mask')) FROM 'prior/counts.csv';
SELECT IF(count(*)=65568840 AND count(observed)=33774311 AND countif(gap<>0 AND observed IS NOT NULL)=0,
 'ok',error('visible input')) FROM 'prior/inputs/*.parquet';
SELECT IF((date '2020-03-01'-date '2020-02-28')=2 AND (date '2019-03-01'-date '2019-02-28')=1,
 'ok',error('leap')) ;
CREATE TABLE reports AS SELECT *,strptime(ymd::VARCHAR,'%Y%m%d')::DATE AS dt FROM 'cache/*.parquet';
CREATE TABLE matched AS SELECT d.*,s.cohort,s.aligned,(d.dt-s.first_day)::INT AS day_index,r.hhmm,
 CASE WHEN r.station IS NULL THEN 'missing' WHEN r.qflag<>'' OR r.mflag<>d.mflag OR r.source<>d.source OR r.tenths<>d.tenths THEN 'changed'
 WHEN r.hhmm='' THEN 'blank' WHEN r.hhmm IN ('0000','2400') THEN 'midnight'
 WHEN regexp_full_match(r.hhmm,'(0[1-9]|1[0-9]|2[0-3])00') THEN 'whole'
 ELSE 'other' END AS status
 FROM 'daily.parquet' d JOIN sites s USING(station) LEFT JOIN reports r USING(station,dt);
SELECT IF(count(*)=1564473 AND count(DISTINCT(station,dt))=count(*),'ok',error('daily join')) FROM matched;
COPY (SELECT cohort,aligned,status,hhmm,count(*) AS days,count(DISTINCT station) AS stations
 FROM matched GROUP BY ALL ORDER BY ALL) TO '../artifacts/metadata.csv' (HEADER);
COPY (SELECT station,source,day_index,tenths,hhmm[:2]::INT AS cutoff FROM matched
 WHERE NOT aligned AND status='whole' ORDER BY station,day_index) TO 'reported.parquet' (FORMAT parquet);
-- Pin the analysis inputs independently of Parquet serialization or later NOAA corrections.
COPY (WITH by_site AS (SELECT station,sha256(string_agg(
 strftime(dt,'%Y%m%d')||'|'||tenths||'|'||mflag||'|'||source||'|'||status||'|'||coalesce(hhmm,''),
 chr(10) ORDER BY dt)) AS digest FROM matched GROUP BY station)
 SELECT count(*) AS stations,sha256(string_agg(station||digest,chr(10) ORDER BY station)) AS report_sha256 FROM by_site)
 TO '../artifacts/identity.csv' (HEADER);
