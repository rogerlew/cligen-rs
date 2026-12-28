SET threads=8;
SET memory_limit='6GB';
CREATE TEMP VIEW predictions AS SELECT parse_filename(filename,true) station,
 split_part(filename,'/',-2) AS fold,* EXCLUDE(filename)
 FROM read_parquet('forecasts/*/*.parquet',filename=true,union_by_name=true);
SELECT if(count(*)=3*169 AND bool_and(ok),'ok',error('forecast coverage')) AS coverage FROM (
 SELECT station,fold,count(*)=count(distinct hr) AND min(hr)=min(first_hr) AND max(hr)=max(last_hr)
 AND count(*)=max(last_hr)-min(first_hr)+1 AND bool_and(fold IN ('G',site_fold,basin_fold)
 AND mode BETWEEN -3 AND 3 AND donors>=0) ok FROM predictions LEFT JOIN sites USING(station)
 GROUP BY station,fold);
CREATE TEMP TABLE test AS
WITH cutoff AS (SELECT station,quantile_disc(speed,0.9) p90 FROM truth GROUP BY station)
SELECT p.*,speed,bearing,p90,basin_fold, left(fold,1) AS task,if(fold='G',width,0) AS gap
FROM predictions p JOIN truth USING(station,hr) JOIN sites USING(station)
 JOIN cutoff USING(station) LEFT JOIN hidden USING(station,hr)
WHERE fold<>'G' OR width IS NOT NULL;
SELECT if(countif(task='G')=432541 AND countif(task='S')=4110273 AND countif(task='B')=4110273,'ok',error('membership')) AS scored FROM test;
COPY (SELECT task,count(*) n,countif(mode=3) triangle,countif(mode<0) idw,countif(mode=0) grid_only,
 round(avg(donors),3) mean_donors FROM test GROUP BY task ORDER BY task) TO 'support.csv' (HEADER);
CREATE TEMP TABLE errors(task VARCHAR,station VARCHAR,basin VARCHAR,arm VARCHAR,gap INTEGER,n BIGINT,
 mae DOUBLE,bias DOUBLE,mse DOUBLE,angular DOUBLE,coverage DOUBLE,tail DOUBLE,calm DOUBLE,observed_calm DOUBLE);
-- Reject invalid predictions. Unresolved vectors incur the error of a zero vector.
CREATE TEMP MACRO check_speed(x) AS IF(isfinite(x) AND x>=0,x,error('speed'));
CREATE TEMP MACRO check_angle(x,r,s) AS IF(isfinite(r) AND r>=0 AND
 ((x IS NULL AND (s=0 OR r<greatest(0.1,0.1*s))) OR
 (x IS NOT NULL AND x BETWEEN 0 AND 360 AND s>0 AND r>=greatest(0.1,0.1*s))),x,error('angle'));
-- @ARMS@
CREATE TEMP TABLE by_site AS SELECT task,station,basin,arm,sum(n) n,
 sum(mae*n)/sum(n) mae,sum(bias*n)/sum(n) bias,sqrt(sum(mse*n)/sum(n)) vrmse
 FROM errors WHERE gap=-1 GROUP BY ALL;
CREATE TEMP VIEW extra AS SELECT task,arm,station,angular,coverage,tail,calm,observed_calm FROM errors WHERE gap=-1;
COPY (SELECT * FROM by_site ORDER BY task,station,arm) TO 'by-site.csv' (HEADER);
COPY (SELECT task,arm,count(*) sites,sum(n) n,round(avg(mae),5) mae,round(avg(bias),5) bias,
 round(avg(vrmse),5) vector_rmse,round(avg(angular),4) direction_mae,round(avg(coverage),6) bearing_coverage,
 round(avg(tail),5) tail_bias,round(avg(calm),6) calm,round(avg(observed_calm),6) actual_calm
 FROM by_site JOIN extra USING(task,arm,station) GROUP BY task,arm ORDER BY task,arm) TO 'summary.csv' (HEADER);
COPY (SELECT gap,arm,sum(n) n,round(avg(mae),5) mae,round(avg(sqrt(mse)),5) vrmse
 FROM errors WHERE task='G' AND gap>0 GROUP BY gap,arm ORDER BY gap,arm) TO 'outages.csv' (HEADER);
-- Paired HUC2 cluster bootstrap, drawing regions with replacement, then
-- weighting stations equally within the resulting sample.
COPY (WITH deltas AS (
 SELECT a.task,a.arm,b.arm AS reference,a.basin,count(*) n,sum(a.mae-b.mae) delta,countif(a.mae<b.mae) wins
 FROM by_site a JOIN by_site b USING(task,station)
 WHERE (a.arm IN ('W2','W3') AND b.arm IN ('W0','W1')) OR (a.arm='W3' AND b.arm='W2')
 GROUP BY ALL
), regions AS (SELECT DISTINCT basin FROM by_site),
 draws AS (SELECT i,j, (SELECT list(basin ORDER BY basin) FROM regions)[1+(md5_number_lower('wind/'||i||'/'||j)%16)::INT] AS basin
 FROM range(2000) a(i),range(16) b(j)),
 boot AS (SELECT task,arm,reference,i,sum(delta)/sum(n) diff FROM deltas JOIN draws USING(basin) GROUP BY ALL),
 stats AS (SELECT task,arm,reference,sum(wins) wins,sum(delta)/sum(n) delta FROM deltas GROUP BY ALL)
SELECT task,arm,reference,wins,round(delta,5) delta_mae,round(quantile_cont(diff,0.025),5) lo,
 round(quantile_cont(diff,0.975),5) hi FROM boot JOIN stats USING(task,arm,reference)
 GROUP BY ALL ORDER BY task,arm,reference) TO 'contrasts.csv' (HEADER);
