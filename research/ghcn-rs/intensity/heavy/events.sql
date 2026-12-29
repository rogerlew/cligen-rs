.bail on
SET threads=1;
-- Existing scores only. No test reference arrays or event refitting.
CREATE TABLE selected AS
SELECT parse_dirname(filename) AS panel, * EXCLUDE(filename)
FROM read_parquet(['spatial/scores.parquet','temporal/scores.parquet','external/scores.parquet'],filename=true)
WHERE model='multi' AND h100>1000;
CREATE TABLE fixed AS
WITH src AS (
  SELECT split_part(filename,'/',2) panel,parse_filename(filename,true) station,start_hour,depth
  FROM read_parquet(['stage/spatial/*.parquet','stage/temporal/*.parquet','stage/external/*.parquet'],filename=true)
  WHERE list_max(depth)>1000)
SELECT panel,station,((if(panel='external',100000,0)+CAST(substr(station,3) AS BIGINT))<<32)+start_hour AS key,
  start_hour,list_max(depth) AS h,list_position(depth,h) AS pos,depth[pos-1] AS prev_h,depth[pos+1] AS next_h,
  len(list_filter(depth,lambda v:v>0)) AS wet_hours,len(depth)-12 AS span_hours,
  list_sum(depth) AS total, greatest(prev_h,next_h)/h AS flank,
  list_max(list_transform(range(1,len(depth)),lambda j:depth[j]+depth[j+1])) AS pair_max
FROM src;

-- The 128th of 256 multi-pulse draws ordered by peak gives the I6 median.
-- Keep all members tied on that peak for the symmetric product split.
CREATE TABLE draws AS
WITH data AS (
  SELECT key,summaries FROM read_parquet(['spatial/draws.parquet','temporal/draws.parquet','external/draws.parquet'])
  SEMI JOIN selected USING(key))
SELECT key,unnest(list_select(summaries,range(5,2049,8))) AS p30,
 unnest(list_select(summaries,range(6,2049,8))) AS p60 FROM data;
CREATE TABLE peaks AS SELECT key, count(*) AS n,
 quantile_disc(p30,0.05) AS lo,quantile_disc(p30,0.5) AS mid,quantile_disc(p30,0.95) AS hi,
 min(p30) AS smallest,max(p30) AS largest FROM draws GROUP BY key;
-- I30 = H * A * C. A is rolling-hour depth divided by fixed-hour depth.
-- C is twice rolling half-hour depth divided by rolling-hour depth.
CREATE TABLE attrib AS
WITH factors AS (
 SELECT key,h100/100 AS h,p60_100/h100 AS ao,p60/(h100*720) AS af,
 2*p30_100/p60_100 AS co,2*p30/p60 AS cf
 FROM draws JOIN peaks USING(key) JOIN selected USING(key) WHERE p30=mid)
SELECT key,avg(h*(af-ao)*(cf+co)/2) AS align_error,avg(h*(cf-co)*(af+ao)/2) AS conc_error
FROM factors GROUP BY key;
CREATE TABLE events AS
SELECT s.*,meta.class,f.* EXCLUDE(key,station,panel),a.* EXCLUDE(key),
  h/100 AS hourly,p30_100/50 AS actual,mid/36000 AS predicted,
  lo/36000 AS lower_rate,hi/36000 AS upper_rate,largest/36000 AS max_rate,
  p30_100>h AS straddle, p30_100*720>hi AS missed_high, p30_100*720<lo AS missed_low,
  p30_100*720>largest AS beyond, p30_100*720<smallest AS below,
  p60_100/h AS clock_ratio,2*p30_100/p60_100 AS concentration_ratio,
  timestamp '2019-01-01' + (start_hour+pos-1+m."offset")*INTERVAL 1 HOUR AS local_peak,
  strftime(local_peak,'%Y-%m-%d') AS local_day
FROM selected s JOIN fixed f USING(key,station,panel) JOIN peaks USING(key) JOIN attrib a USING(key)
JOIN 'inventory.csv' meta USING(panel,station,state)
JOIN (SELECT * FROM 'stage/us.csv' UNION ALL SELECT * FROM 'stage/de.csv') m USING(station);
SELECT IF(count(*)=3651 AND count(DISTINCT key)=3651 AND countif(panel='spatial')=935
 AND countif(panel='temporal')=2280 AND countif(panel='external')=436
 AND countif(h=h100 AND abs(predicted-actual-bias)<1e-8 AND abs(align_error+conc_error-bias)<1e-8
 AND abs(mae-abs(bias))<1e-8 AND coverage=(NOT (missed_high OR missed_low))::INT
 AND NOT (straddle AND wet_hours=1) AND p30_100<=pair_max)=3651
 AND (SELECT countif(n=256) FROM peaks)=3651,
 'pass',error('event audit')) AS verification FROM events;
