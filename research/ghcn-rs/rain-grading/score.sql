SET memory_limit='6GB';
SET preserve_insertion_order=false;
CREATE TABLE sites AS SELECT * FROM 'sites.csv' JOIN 'status.csv' USING(station);
CREATE MACRO sid(f) AS left(parse_filename(f),11);
CREATE TABLE key AS SELECT sid(filename) AS station,hr,truth
 FROM read_parquet('keys/*.parquet',filename=true);
CREATE TABLE visible AS SELECT sid(filename) AS station,hr,gap,observed
 FROM read_parquet('inputs/*.parquet',filename=true);
CREATE TABLE predictions AS SELECT sid(filename) AS station,hr,era,storm,hybrid,route
 FROM read_parquet('out/*.parquet',filename=true);
SELECT IF(count(*)=1077 AND count(DISTINCT station)=1077 AND countif(status='ok')=1048
 AND sum(hi-lo) FILTER(status='ok')=(SELECT count(*) FROM predictions),'ok',error('roster')) FROM sites;
SELECT IF(count(*)=47190216 AND count(truth)=14297016 AND count(observed)=30985575 AND
 countif(truth IS NOT NULL AND gap=0 OR observed IS NOT NULL AND gap>0)=0,'ok',error('overlap'))
 FROM key JOIN visible USING(station,hr);
CREATE TABLE days AS WITH joined AS (
 SELECT station,date '1980-01-01'+((hr+offset_hours)//24)::INT AS dt,hr,gap,route,
 coalesce(observed,truth) AS actual,coalesce(observed,era) AS baseline,storm,hybrid,
 observed FROM predictions JOIN sites USING(station) JOIN key USING(station,hr)
 JOIN visible USING(station,hr) WHERE status='ok')
 SELECT station,dt,min(gap) AS gap,min(route) AS route,count(*) AS n,
 count(actual) AS support,countif(observed IS NOT NULL AND (storm<>observed OR hybrid<>observed)) changed,
 countif(hybrid<0 OR storm<0 OR NOT isfinite(storm) OR NOT isfinite(hybrid)) bad,
 sum(actual ORDER BY hr) AS truth,sum(baseline ORDER BY hr) AS era,sum(storm ORDER BY hr) AS storm,sum(hybrid ORDER BY hr) AS hybrid,
 max(actual) AS truth_peak,max(baseline) AS era_peak,max(storm) AS storm_peak,max(hybrid) AS hybrid_peak,
 sum(abs(baseline-actual) ORDER BY hr) AS era_ae,sum(abs(storm-actual) ORDER BY hr) AS storm_ae,
 sum(abs(hybrid-actual) ORDER BY hr) AS hybrid_ae
 FROM joined GROUP BY station,dt;
SELECT IF(sum(n)=(SELECT count(*) FROM predictions) AND countif(n<>24 OR changed>0 OR bad>0)=0,'ok',error('conservation')) FROM days;
COPY (FROM days ORDER BY station,dt) TO 'results.parquet' (FORMAT parquet);
