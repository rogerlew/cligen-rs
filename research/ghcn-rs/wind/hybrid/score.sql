SET threads=8;
SET memory_limit='5GB';
CREATE TEMP TABLE visible AS SELECT * FROM 'fixture/inputs/training.parquet';
CREATE TEMP TABLE pred AS
 SELECT parse_filename(filename,true) station,* EXCLUDE(filename)
 FROM read_parquet('pred/*.parquet',filename=true);
-- Rebuild run geometry solely from visible keys. Validate all output,
-- including natural gaps and previous masks before selecting truth.
WITH seq AS (
 SELECT station,hr,lead(hr) OVER (PARTITION BY station ORDER BY hr) next_hr,
 count(*) OVER (PARTITION BY station) pairs FROM visible
), expected AS (
 SELECT station,unnest(range(hr+1,next_hr)) hr,next_hr-hr-1 gap_hours,pairs calibration_pairs FROM seq
)
SELECT if(count(*)=@PRED@ AND count(distinct(station,hr))=count(*)
 AND count(p.donors)=count(*) AND count(e.hr)=count(*)
 AND min(p.donors)>=0 AND max(p.donors)<169,'ok',error('unexpected interior predictions')) AS keys_ok
 FROM pred p FULL JOIN expected e USING(station,hr,gap_hours,calibration_pairs);
SELECT if(count(*)=0,'ok',error('hybrid invariants')) AS weights_ok
 FROM pred WHERE (gap_hours=1 AND ((W4_s,W4_d,W4_r) IS DISTINCT FROM (TIME_s,TIME_d,TIME_r)
 OR (W5_s,W5_d,W5_r) IS DISTINCT FROM (TIME_s,TIME_d,TIME_r)))
 OR (gap_hours>6 AND (W4_s,W4_d,W4_r) IS DISTINCT FROM (W2_s,W2_d,W2_r));
CREATE TEMP TABLE eval AS
 WITH cutoff AS (SELECT station,quantile_disc(speed,0.9) p90 FROM available GROUP BY station)
 SELECT p.*,width,speed,bearing,basin_fold basin,p90 FROM pred p JOIN truth USING(station,hr)
 JOIN sites USING(station) JOIN cutoff USING(station);
SELECT if(count(*)=@SCORED@ AND countif(width IN (1,6))=@SHORT@ AND countif(speed=0)=@CALM@
 AND countif(hr>=352056 AND hr<352080)=@LEAP@ AND countif(gap_hours<width)=0
 AND count(distinct(station,width))=845,'ok',error('score membership')) AS scored FROM eval;
COPY (SELECT width,count(*) n,countif(gap_hours=width) exact_length,
 countif(gap_hours<=6) temporal_blend,countif(donors=0) grid_only
 FROM eval GROUP BY width ORDER BY width) TO 'support.csv' (HEADER);

CREATE TEMP TABLE errors AS
WITH unpivoted AS (
 SELECT * FROM eval UNPIVOT INCLUDE NULLS ((s,d,r) FOR arm IN ( (W2_s,W2_d,W2_r) AS W2,(TIME_s,TIME_d,TIME_r) AS TIME,
 (W4_s,W4_d,W4_r) AS W4,(W5_s,W5_d,W5_r) AS W5@GUARD@
 ))
)
SELECT station,basin,width,arm,speed,bearing,s,d,r,p90,least(abs(d-bearing),360-abs(d-bearing)) angle_error
 FROM unpivoted;
SELECT if(count(*)=@ARMS@*@SCORED@ AND countif(isfinite(s) AND s>=0 AND isfinite(r) AND r>=0
 AND ((d IS NULL AND (s=0 OR r<greatest(0.1,0.1*s))) OR
 (d IS NOT NULL AND d BETWEEN 0 AND 360 AND s>0 AND r>=greatest(0.1,0.1*s))))=count(*),
 'ok',error('invalid wind')) AS wind_ok FROM errors;
CREATE TEMP TABLE results AS
WITH labeled AS (
 SELECT *,unnest(if(width<=6,['all','short',width::VARCHAR],['all',width::VARCHAR])) AS scope FROM errors
)
SELECT scope,station,basin,arm,count(*) n,avg(abs(s-speed)) mae,avg(s-speed) bias,
 sqrt(avg(if(d IS NULL,speed*speed,greatest(0,s*s+speed*speed-2*s*speed*cos(radians(angle_error)))))) vrmse,
 avg(angle_error) FILTER(speed>=2) deg_mae,count(d) FILTER(speed>=2)/nullif(countif(speed>=2),0) coverage,
 avg(s-speed) FILTER(speed>=p90) tail_bias,avg(abs(s-speed)) FILTER(speed>=p90) tail_mae,
 avg((s<0.5)::INT) calm,avg((speed=0)::INT) observed,avg(((s<0.5)<>(speed=0))::INT) misclassified,
 countif(s<0.5 AND speed=0) hits,countif(s<0.5 AND speed>0) false_alarms,countif(s>=0.5 AND speed=0) misses
 FROM labeled GROUP BY ALL;
COPY (SELECT scope,arm,count(*) sites,sum(n) n,round(avg(mae),6) mae,round(avg(bias),6) bias,
 round(avg(vrmse),6) vrmse,round(avg(deg_mae),5) direction_mae,round(avg(coverage),6) coverage,
 round(avg(tail_bias),6) tail_bias,round(avg(abs(tail_bias)),6) abs_site_tail_bias,
 round(avg(tail_mae),6) tail_mae,round(avg(calm),6) calm,round(avg(observed),6) observed,
 round(avg(abs(calm-observed)),6) calm_rate_error,round(avg(misclassified),6) misclassified,
 sum(hits) hits,sum(false_alarms) false_alarms,sum(misses) misses
 FROM results GROUP BY scope,arm ORDER BY scope,arm) TO 'scores.csv' (HEADER);
COPY (WITH deltas AS (
 SELECT a.scope,a.arm,b.arm AS reference,a.basin,count(*) n,sum(a.mae-b.mae) delta,
 sum(a.vrmse-b.vrmse) vector_delta,countif(a.mae<b.mae) wins
 FROM results a JOIN results b USING(scope,station)
 WHERE (a.arm='W4' AND b.arm IN ('W2','TIME')) OR (a.arm IN ('W5','W5G') AND b.arm='W4')
 GROUP BY ALL
), regions AS (SELECT DISTINCT basin FROM results),
 draws AS (SELECT i,j,(SELECT list(basin ORDER BY basin) FROM regions)[1+(md5_number_lower('wind45/'||i||'/'||j)%16)::INT] AS basin
 FROM range(2000) a(i),range(16) b(j)),
 boot AS (SELECT scope,arm,reference,i,sum(delta)/sum(n) diff,sum(vector_delta)/sum(n) vd
 FROM deltas JOIN draws USING(basin) GROUP BY ALL),
 stats AS (SELECT scope,arm,reference,sum(wins) wins,sum(delta)/sum(n) delta,sum(vector_delta)/sum(n) vector_delta
 FROM deltas GROUP BY ALL)
SELECT scope,arm,reference,wins,round(delta,6) delta_mae,round(quantile_cont(diff,0.025),6) lo,
 round(quantile_cont(diff,0.975),6) hi,round(vector_delta,6) delta_vrmse,round(quantile_cont(vd,0.025),6) vlo,
 round(quantile_cont(vd,0.975),6) vhi FROM boot JOIN stats USING(scope,arm,reference)
 GROUP BY ALL ORDER BY scope,arm,reference) TO 'contrasts.csv' (HEADER);
