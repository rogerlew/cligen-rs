.bail on
SET threads=1;
-- I3 donor IDs are zero-based in sorted development station/event order.
CREATE TABLE train AS
WITH h AS (SELECT parse_filename(filename,true) station,start_hour,depth
 FROM read_parquet('stage/hourly/*.parquet',filename=true))
SELECT row_number() OVER(ORDER BY h.station,start_hour)-1 AS id,s.key,s.station,
 s.p30_100>s.h100 AS cross30,s.h100/100 AS dh,list_max(depth)=s.h100 AS ok
FROM h JOIN 'dev.parquet' s ON s.key=(CAST(substr(h.station,3) AS BIGINT)<<32)+start_hour
WHERE s.model='multi';
SELECT IF(count(*)=31818 AND bool_and(ok),'pass',error('training order')) AS training FROM train;
CREATE TABLE analogs AS
WITH ids AS (SELECT key,unnest(donors) id FROM read_parquet(
 ['spatial/neighbors.parquet','temporal/neighbors.parquet','external/neighbors.parquet'])
 SEMI JOIN selected USING(key))
SELECT ids.key,avg(cross30::INT) AS donor_prob,avg(dh) AS donor_hourly,count(DISTINCT id) AS donors
FROM ids JOIN train USING(id) GROUP BY ids.key;
SELECT IF(count(*)=3651 AND min(donors)=64,'pass',error('neighbor audit')) AS neighbors FROM analogs;
CREATE TABLE detail AS
WITH freq AS (SELECT key,avg((p30>h100*720)::INT) AS prob,avg(p30/36000) AS ensemble_mean
 FROM draws JOIN selected USING(key) GROUP BY key)
SELECT *, flank>0.5 AS strong, CASE WHEN hourly<20 THEN '10-20' WHEN hourly<30 THEN '20-30'
 ELSE '30+' END AS band
FROM events JOIN freq USING(key) JOIN analogs USING(key);
-- US is a descriptive union of two different tests, one row per event.
CREATE TABLE samples AS SELECT *,panel AS sample FROM detail
 UNION ALL SELECT *,'US' FROM detail WHERE panel!='external';
CREATE TABLE ranked AS SELECT *,row_number() OVER(PARTITION BY sample ORDER BY mae DESC,key) AS r,
 count(*) OVER(PARTITION BY sample) AS n FROM samples;
COPY (SELECT sample,count(*) AS events,count(DISTINCT station) AS sites,
 countif(bias<0) AS low,countif(bias>0) AS high,countif(bias=0) AS exact,
 avg(bias) AS bias,median(bias) AS median_error,avg(mae) AS mae,
 quantile_cont(bias,0.05) AS p05,quantile_cont(bias,0.95) AS p95,
 avg(bias) FILTER(r>1) AS drop_one,avg(bias) FILTER(r>ceil(n*.01)) AS drop_1pct,
 avg(bias) FILTER(r>ceil(n*.05)) AS drop_5pct,
 countif(r<=ceil(n*.05)) AS worst5,countif(r<=ceil(n*.05) AND bias<0) AS worst5_low,
 sum(mae) FILTER(r<=ceil(n*.05))/sum(mae) AS worst5_mae_share,
 countif(bias< -10) AS low10,countif(bias>10) AS high10,countif(bias< -20) AS low20,
 countif(bias>20) AS high20,countif(bias< -20 AND straddle) AS low20_cross,
 avg(bias) FILTER(mae<=20) AS trim20,avg(coverage) AS coverage,
 avg(ensemble_mean-actual) AS ensemble_mean_bias
 FROM ranked GROUP BY sample ORDER BY sample) TO 'errors.csv' (HEADER);

CREATE TABLE bins AS SELECT *,unnest(['all',if(straddle,'Z:required','Z:other'),
 if(strong,'A:strong','A:weak'),concat('H:',band,if(strong,':strong',':weak')),
 CASE WHEN flank=0 THEN 'R:zero' WHEN flank<=0.25 THEN 'R:0-25' WHEN flank<=0.5 THEN 'R:25-50'
 WHEN flank<=0.75 THEN 'R:50-75' ELSE 'R:75-100' END]) AS segment FROM samples;
COPY (SELECT sample,segment,count(*) AS events,count(DISTINCT station) AS sites,
 avg(hourly) AS hourly,avg(donor_hourly) AS donor_hourly,avg(bias) AS bias,median(bias) AS median_error,
 avg(mae) AS mae,countif(bias<0) AS low,countif(bias>0) AS high,
 countif(bias< -20) AS low20,countif(bias>20) AS high20,avg(bias) FILTER(mae<=20) AS trim20,
 avg(coverage) AS coverage,countif(missed_high) AS above_p95,countif(missed_low) AS below_p05,
 countif(beyond) AS above_all,countif(below) AS below_all,
 countif(straddle) AS required,avg(straddle::INT) AS frequency,avg(donor_prob) AS donor_frequency,
 avg(prob) AS draw_frequency,avg(align_error) AS alignment,avg(conc_error) AS concentration,
 sum(mae) AS total_absolute_error
 FROM bins GROUP BY ALL ORDER BY sample,segment) TO 'patterns.csv' (HEADER);

CREATE TABLE sites AS SELECT sample,state,station,class,count(*) AS events,avg(bias) AS bias,
 median(bias) AS median_error,avg(mae) AS mae,countif(straddle) AS required,
 countif(strong) AS n_strong,countif(NOT strong) AS n_weak,
 avg(bias) FILTER(strong) AS strong_bias,avg(bias) FILTER(NOT strong) AS weak_bias,
 countif(bias< -20) AS low20,countif(bias>20) AS high20 FROM samples GROUP BY ALL;
COPY (SELECT * FROM sites WHERE sample!='US' ORDER BY sample,state,station) TO 'sites.csv' (HEADER);
COPY (SELECT sample,count(*) AS sites,countif(bias<0) AS low_sites,avg(bias) AS equal_site_bias,
 avg(mae) AS equal_site_mae,countif(events>=20) AS sites20,countif(events>=20 AND bias<0) AS low_sites20,
 countif(n_strong>=5 AND n_weak>=5) AS paired,
 countif(n_strong>=5 AND n_weak>=5 AND strong_bias<weak_bias) AS paired_lower,
 avg(strong_bias-weak_bias) FILTER(n_strong>=5 AND n_weak>=5) AS within_site_delta
 FROM sites GROUP BY sample ORDER BY sample) TO 'paired.csv' (HEADER);
COPY (SELECT sample,state,count(*) AS events,count(DISTINCT station) AS sites,
 avg(bias) AS bias,median(bias) AS median_error,avg(mae) AS mae,
 countif(bias< -20) AS low20,countif(bias>20) AS high20,avg(bias) FILTER(mae<=20) AS trim20,
 avg(straddle::INT) AS required_rate,avg(strong::INT) AS strong_rate,
 avg(bias) FILTER(strong) AS strong_bias,avg(bias) FILTER(NOT strong) AS weak_bias
 FROM samples WHERE sample!='US' GROUP BY ALL ORDER BY sample,events DESC,state) TO 'states.csv' (HEADER);
-- A few examples help distinguish large over- and underestimates. No raw series.
COPY (SELECT sample,station,state,local_day,prev_h/100 AS prev_mm,hourly AS peak_mm,next_h/100 AS next_mm,
 actual,predicted,bias,lower_rate,upper_rate,max_rate,clock_ratio,concentration_ratio,prob
 FROM samples WHERE sample!='US' QUALIFY row_number() OVER(PARTITION BY sample,bias<0 ORDER BY mae DESC,key)<=5
 ORDER BY sample,bias,station,local_day) TO 'examples.csv' (HEADER);
