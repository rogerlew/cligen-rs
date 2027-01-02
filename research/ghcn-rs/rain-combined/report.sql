SET memory_limit='4GB';
CREATE TABLE sites AS SELECT s.station,s.cohort AS network,s.coverage,
 CASE WHEN s.coverage<0.50 THEN '20-50' WHEN s.coverage<0.75 THEN '50-75' ELSE '75-90' END AS band,
 p.station IS NOT NULL AS panel,p.aligned
 FROM 'sites.csv' s LEFT JOIN 'panel.csv' p USING(station);
CREATE TABLE d AS SELECT s.*,r.* EXCLUDE(station),if(gap=24,'full','partial') AS kind,
 CASE WHEN used=gap THEN 'complete' WHEN used>0 THEN 'some' WHEN rejected>0 THEN 'conflict' ELSE 'none' END AS controls
 FROM 'scores/*.parquet' r JOIN sites s USING(station);
SELECT IF(count(*)=455080*6 AND count(DISTINCT(station,start,model))=count(*) AND sum(known)=6*2565562 AND
 countif(known=gap)=6*243095 AND sum(known) FILTER(panel)=6*82906 AND countif(known<used+rejected+shifted)=0,'ok',error('case support')) FROM d;
COPY (SELECT network,band,count(*) AS stations,sum("natural") AS missing,sum(controlled) AS constrained,sum(rejected) AS conflicts,
 sum(additional) AS shifted_extra,sum(short) AS short_including_masks,sum(unsupported) AS uncalibrated_including_masks
 FROM sites JOIN 'natural.csv' USING(station) JOIN 'fits.csv' USING(station)
 GROUP BY ALL ORDER BY 1,2) TO '../artifacts/natural.csv' (HEADER);
COPY (SELECT network,countif(sources>0) AS extra_stations,sum(used) AS applied,sum(conflict) AS conflicts,sum(overlap) AS overlaps
 FROM sites JOIN 'cutoff.csv' USING(station) GROUP BY ALL ORDER BY 1) TO '../artifacts/offsets.csv' (HEADER);
COPY (SELECT scope,model,count(DISTINCT station) AS stations,sum(known) AS hours,sum(used) AS controlled_hours,
 sum(rejected) AS conflicts,sum(shifted) AS shifted_extra,sum(short) AS short_hours,
 round(sum(ae)/sum(known),8) AS mae,round(sqrt(sum(se)/sum(known)),8) AS rmse,round(sum(depth-actual)/sum(known),8) AS bias,
 round(100*(sum(depth)/sum(actual)-1),4) AS pct_bias
 FROM d CROSS JOIN (VALUES ('national'),('panel')) v(scope) WHERE known>0 AND (scope='national' OR panel)
 GROUP BY ALL ORDER BY 1,2) TO '../artifacts/hourly.csv' (HEADER);
CREATE TABLE blocks AS FROM d WHERE known=gap;
COPY (SELECT kind,count(*) AS blocks,sum(known) AS hours,sum(dates) AS dates,countif(used>0) AS any_control,
 countif(used=gap) AS complete_control,countif(rejected>0) AS conflict,countif(shifted>0) AS extra,
 countif(short=gap) AS c5_blocks,count(DISTINCT station) AS stations,count(DISTINCT station) FILTER(used>0) AS stations_used,
 max(peak) AS highest_rate
 FROM blocks WHERE model='D5' GROUP BY ALL ORDER BY 1) TO '../artifacts/support.csv' (HEADER);
COPY (SELECT kind,coalesce(network,'all') AS cohort,coalesce(band,'all') AS coverage,
 coalesce(controls,'all') AS status,coalesce(midnight::VARCHAR,'all') AS crosses,
 coalesce(gap::VARCHAR,'all') AS duration,coalesce((shifted>0)::VARCHAR,'all') AS shifted_used,model,
 count(*) AS blocks,count(DISTINCT station) AS stations,sum(dates) AS days,
 round(sum(ae)/sum(gap),6) AS hourly_mae,round(avg(abs(depth-actual)),6) AS block_mae,
 round(sum(day_depth_ae)/nullif(sum(dates),0),6) AS daily_depth_mae,
 round(sum(day_peak_ae)/nullif(sum(dates),0),6) AS daily_peak_mae,
 round(100*(sum(depth)/nullif(sum(actual),0)-1),4) AS pct_bias,
 countif(actual>1e-12) AS wet,countif(actual<=1e-12 AND depth>1e-12) AS false_wet,countif(actual>1e-12 AND depth<=1e-12) AS missed_wet,
 countif(peak>10) AS heavy,round(avg(high) FILTER(peak>10),4) AS estimated_heavy,round(avg(peak) FILTER(peak>10),4) AS reported_heavy
 FROM blocks GROUP BY GROUPING SETS ((kind,model),(kind,network,model),(kind,band,model),(kind,controls,model),
 (kind,midnight,gap,model),(kind,shifted>0,model))
 ORDER BY 1,2,3,4,5,6,7,8) TO '../artifacts/blocks.csv' (HEADER);
COPY (SELECT network,station,model,avg(abs(depth-actual) ORDER BY start) AS block_mae,
 sum(ae ORDER BY start)/sum(gap) AS hourly,abs(sum(depth-actual ORDER BY start))/sum(gap) AS imbalance,
 bool_or(used>0) AS controlled,bool_or(shifted>0) AS shifted
 FROM blocks WHERE kind='partial' GROUP BY ALL ORDER BY 1,2,3) TO 'per-site.csv' (HEADER);
-- Post hoc diagnostic only. Keep every station and answer in the benchmark.
CREATE TABLE extremes AS SELECT DISTINCT station FROM d WHERE model='D5' AND peak>100;
COPY (SELECT scope,model,count(DISTINCT station) AS stations,sum(known) AS hours,
 round(sum(ae)/sum(known),7) AS mae,round(sqrt(sum(se)/sum(known)),7) AS rmse,
 round(sum(depth-actual)/sum(known),7) AS bias, round(100*(sum(depth)/sum(actual)-1),4) AS pct_bias
 FROM d CROSS JOIN (VALUES ('omit_high_sites'),('high_sites'),('panel_high_sites'),('panel_omit_high_sites'),('incomplete_gaps'),('complete_gaps')) q(scope)
 WHERE known>0 AND CASE scope WHEN 'omit_high_sites' THEN station NOT IN (FROM extremes)
 WHEN 'high_sites' THEN station IN (FROM extremes)
 WHEN 'panel_high_sites' THEN panel AND station IN (FROM extremes)
 WHEN 'panel_omit_high_sites' THEN panel AND station NOT IN (FROM extremes)
 WHEN 'complete_gaps' THEN known=gap ELSE known<gap END GROUP BY ALL ORDER BY 1,2)
 TO '../artifacts/sensitivity.csv' (HEADER);
COPY (SELECT kind,model,CASE WHEN a.station IS NOT NULL THEN 'midnight'
 WHEN c.sources>0 THEN 'offset' ELSE 'neither' END AS permission,
 count(DISTINCT b.station) AS stations,count(*) AS blocks,round(sum(ae)/sum(gap),6) AS hourly_mae,
 round(avg(abs(depth-actual)),6) AS block_mae,round(sum(day_peak_ae)/sum(dates),6) AS daily_peak_mae,
 round(100*(sum(depth)/sum(actual)-1),4) AS pct_bias
 FROM blocks b JOIN 'cutoff.csv' c USING(station) LEFT JOIN (SELECT DISTINCT station FROM 'alignment.parquet' WHERE pass) a USING(station)
 GROUP BY ALL ORDER BY 1,3,2) TO '../artifacts/strata.csv' (HEADER);
COPY (SELECT network,aligned,model,count(DISTINCT station) AS stations,sum(known) AS hours,
 round(sum(ae)/sum(known),8) AS mae,round(sqrt(sum(se)/sum(known)),8) AS rmse,round(sum(depth-actual)/sum(known),8) AS bias
 FROM d WHERE panel AND known>0 GROUP BY ALL ORDER BY 1,2,3) TO '../artifacts/panel-native.csv' (HEADER);
COPY (SELECT network,known=gap AS whole,model,sum(known) AS hours,
 round(sum(actual)/sum(known),6) AS reported,round(sum(depth)/sum(known),6) AS reconstructed,
 round(sum(ae)/sum(known),6) AS mae,round(sqrt(sum(se)/sum(known)),6) AS rmse,round(100*sum(used)/sum(known),4) AS pct_constrained
 FROM d WHERE known>0 GROUP BY ALL ORDER BY 1,2,3) TO '../artifacts/completeness.csv' (HEADER);
