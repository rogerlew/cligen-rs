SET memory_limit='4GB';
CREATE TABLE sites AS SELECT s.station,s.cohort, u.* EXCLUDE(station), c.* EXCLUDE(station),
 station IN (SELECT station FROM 'prior/panel.csv') AS original,
 station IN (SELECT station FROM 'panel.csv') AS targeted
 FROM 'sites.csv' s JOIN 'coverage.csv' c USING(station) JOIN 'uptake.csv' u USING(station);
SELECT IF(count(*)=1496 AND count(DISTINCT station)=1496 AND countif(original)=48 AND countif(targeted)=48
 AND countif(original AND applied>0)=0 AND sum(missing)=29228967,'ok',error('stations')) FROM sites;
COPY (SELECT cohort,count(*) AS stations,countif(eligible>0) AS passed,countif(high>0) AS strict_passed,
 sum(applied) AS applied,sum(conflicts) AS conflicts,sum("overlaps") AS overlapping,
 sum(strict_applied) AS strict_applied,sum(strict_conflicts) AS strict_conflicts,
 sum(missing) AS natural_hours,sum(extra) AS extra_hours,sum(strict_extra) AS strict_extra_hours
 FROM sites GROUP BY ALL ORDER BY 1) TO '../artifacts/uptake.csv' (HEADER);
CREATE TABLE scores AS
 SELECT station,start,model,gap,known,ae,se,actual,depth,dates,day_depth_ae,day_peak_ae,used,rejected FROM 'scores/*.parquet'
 UNION ALL
 SELECT station,start,model,gap,known,ae,se,actual,depth,dates,day_depth_ae,day_peak_ae,
 if(model='S5',shifted,0),0 FROM 'prior/scores/*.parquet' WHERE model IN ('D5','S5');
SELECT IF(count(*)=455080 AND bool_and(n=5 AND methods=5 AND nkeys=1),'ok',error('blocks'))
 FROM (SELECT station,start,count(*) n,count(DISTINCT model) methods,count(DISTINCT(gap,known,actual,dates)) nkeys
 FROM scores GROUP BY ALL);
CREATE TABLE d AS SELECT r.*,s.* EXCLUDE(station),o.used AS controlled,o.rejected AS conflict,
 if(r.gap=24,'full','partial') AS kind FROM scores r JOIN sites s USING(station)
 JOIN (SELECT station,start,used,rejected FROM scores WHERE model='O5') o USING(station,start);
SELECT IF(sum(known)=2565562*5 AND countif(known=gap)=243095*5 AND sum(known) FILTER(original)=82906*5
 AND sum(known) FILTER(targeted)=81560*5 AND countif(used+rejected>known)=0 AND
 round(sum(actual) FILTER(original),1)=9061.5*5,'ok',error('answers')) FROM d;
COPY (SELECT scope,model,count(DISTINCT station) AS sites,sum(known) AS hours,sum(used) AS additional_hours,
 round(sum(actual),1) AS measured_mm,round(sum(depth),3) AS estimated_mm,
 round(sum(ae)/sum(known),8) AS mae,round(sqrt(sum(se)/sum(known)),8) AS rmse,
 round(sum(depth-actual)/sum(known),8) AS bias,round(100*(sum(depth)/sum(actual)-1),4) AS pct_bias
 FROM d CROSS JOIN (VALUES ('all'),('original'),('targeted'),('extension'),('incomplete_extension')) q(scope)
 WHERE known>0 AND CASE scope WHEN 'all' THEN true WHEN 'original' THEN original WHEN 'targeted' THEN targeted
 WHEN 'extension' THEN applied>0 ELSE applied>0 AND known<gap END GROUP BY ALL ORDER BY 1,2)
 TO '../artifacts/hourly.csv' (HEADER);
CREATE TABLE complete AS FROM d WHERE gap=known;
COPY (SELECT scope,kind,model,count(DISTINCT station) AS stations,count(*) AS blocks,sum(dates) AS days,
 round(avg(abs(depth-actual)),6) AS block_mae,round(sum(ae)/sum(gap),6) AS hourly_mae,
 round(sum(day_depth_ae)/nullif(sum(dates),0),6) AS daily_depth_mae,
 round(sum(day_peak_ae)/nullif(sum(dates),0),6) AS daily_peak_mae,
 round(sum(actual),1) AS measured_mm,round(sum(depth),2) AS estimated_mm,
 round(100*(sum(depth)/nullif(sum(actual),0)-1),4) AS pct_bias,
 countif(actual=0 AND depth>1e-12) AS false_wet,round(sum(depth) FILTER(actual=0),2) AS dry_estimate_mm
 FROM complete CROSS JOIN (VALUES ('all'),('extension'),('strict_sites'),('used'),('conflict'),('used_1h'),('used_6h'),('used_12h')) q(scope)
 WHERE CASE scope WHEN 'all' THEN true WHEN 'extension' THEN applied>0 WHEN 'strict_sites' THEN strict_applied>0
 WHEN 'used' THEN controlled>0 WHEN 'conflict' THEN conflict>0 AND controlled=0
 ELSE controlled>0 AND scope='used_'||gap||'h' END GROUP BY ALL ORDER BY 1,2,3)
 TO '../artifacts/blocks.csv' (HEADER);
COPY (SELECT cohort,station,model,avg(abs(depth-actual) ORDER BY start) AS block_mae,
 sum(ae ORDER BY start)/sum(gap) AS hourly,abs(sum(depth-actual ORDER BY start))/sum(gap) AS imbalance,
 bool_or(controlled>0) AS controlled,bool_or(controlled>0 AND strict_applied>0) AS strict_site
 FROM complete WHERE kind='partial' GROUP BY ALL ORDER BY 1,2,3) TO 'per-site.csv' (HEADER);
-- Diagnose which outages account for O5's signed water balance, without changing predictions.
CREATE TABLE pairs AS SELECT o.station,o.start,o.gap,o.actual,o.depth AS est,b.depth AS base,
 o.depth-o.actual AS err, o.depth-b.depth AS change, o.se-b.se AS delta_se,
 row_number() OVER(PARTITION BY o.gap ORDER BY o.depth-o.actual DESC,o.station,o.start) AS rank_err
 FROM complete o JOIN complete b USING(station,start)
 WHERE o.model='O5' AND b.model='D5' AND o.controlled>0;
COPY (SELECT gap,subset,count(*) AS blocks,count(DISTINCT station) AS sites,
 round(sum(actual),2) AS measured,round(sum(base),2) AS d5_mm,round(sum(est),2) AS o5_mm,
 round(sum(err),2) AS excess,round(sum(change),2) AS added_mm,round(sum(delta_se),2) AS hourly_change_sse,
 round(max(err),2) AS max_excess FROM pairs
 CROSS JOIN (VALUES ('all'),('dry'),('wet'),('largest_10'),('excess_gt_10mm'),('excluding_largest_10')) v(subset)
 WHERE CASE subset WHEN 'all' THEN true WHEN 'dry' THEN actual=0 WHEN 'wet' THEN actual>0
 WHEN 'largest_10' THEN rank_err<=10 WHEN 'excess_gt_10mm' THEN err>10 ELSE rank_err>10 END
 GROUP BY ALL ORDER BY 1,2) TO '../artifacts/excess.csv' (HEADER);
COPY (WITH per_site AS (SELECT station,gap,sum(err) AS excess,sum(actual) AS rain,
 sum(abs(err)-abs(base-actual)) AS diff FROM pairs GROUP BY ALL)
 SELECT gap,count(*) AS sites,countif(rain>0) AS wet_sites,countif(excess>1e-9) AS positive,
 countif(excess< -1e-9) AS negative,countif(diff< -1e-9) AS improved,
 round(max(excess),2) AS maximum_excess,round(median(excess),2) AS median_excess
 FROM per_site GROUP BY ALL ORDER BY 1) TO '../artifacts/stations.csv' (HEADER);
-- Small positive amounts survive blending. Count measurable amounts separately.
COPY (SELECT model,threshold_mm,countif(actual=0) AS dry,countif(actual>0) AS wet,
 countif(actual=0 AND if(threshold_mm=1e-12,depth>1e-12,depth>=threshold_mm)) AS false_wet,
 countif(actual>0 AND if(threshold_mm=1e-12,depth>1e-12,depth>=threshold_mm)) AS wet_detected,
 round(sum(depth) FILTER(actual=0 AND if(threshold_mm=1e-12,depth>1e-12,depth>=threshold_mm)),3) AS false_mm
 FROM complete CROSS JOIN (VALUES (1e-12),(0.1),(0.25),(1.0)) t(threshold_mm)
 WHERE kind='partial' AND applied>0 GROUP BY ALL ORDER BY threshold_mm,model)
 TO '../artifacts/occurrence.csv' (HEADER);
