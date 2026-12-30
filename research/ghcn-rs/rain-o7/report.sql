CREATE TABLE sites AS SELECT station,cohort,coverage,if(coverage<0.90,'primary','supplement') AS panel,
 station IN (SELECT station FROM 'alignment.parquet' WHERE pass) AS aligned,
 applied>0 AS changed,applied,conflicts,missing,extra FROM 'sites.csv'
 JOIN 'uptake.csv' USING(station) JOIN 'coverage.csv' USING(station);
SELECT IF(count(*)=368 AND countif(changed AND aligned)=0 AND countif(changed)=71
 AND sum(missing)=6411809,'ok',error('site support')) FROM sites;
COPY (SELECT panel,cohort,count(*) AS stations,countif(aligned) AS original,countif(changed) AS additional,
 sum(applied) AS windows_used,sum(conflicts) AS conflicts,sum(missing) AS missing_hours,sum(extra) AS extra_hours
 FROM sites GROUP BY ALL ORDER BY ALL) TO '../artifacts/uptake.csv' (HEADER);
CREATE TABLE d AS SELECT s.*,b.* EXCLUDE(station),if(gap=24,'full','partial') AS kind
 FROM 'scores/*.parquet' b JOIN sites s USING(station);
SELECT IF(count(*)=111951 AND bool_and(n=3 AND models=3 AND keys=1) AND sum(known)=685721 AND countif(known=gap)=65512,
 'ok',error('unmatched cases')) FROM (SELECT station,start,count(*) n,count(DISTINCT model) models,
 count(DISTINCT (gap,known,used,actual,wet,dates,starts,transitions)) AS keys,min(known) AS known,min(gap) AS gap
 FROM d GROUP BY 1,2);
COPY (SELECT panel,scope,model,count(DISTINCT station) AS stations,sum(known) AS hours,sum(used) AS hours_in_extension_windows,
 round(sum(actual),1) AS mm,round(sum(depth),3) AS estimated,round(sum(ae)/sum(known),7) AS mae,
 round(sqrt(sum(se)/sum(known)),7) AS rmse,round(100*(sum(depth)/sum(actual)-1),4) AS pct_bias
 FROM d CROSS JOIN (VALUES ('all'),('extra_sites'),('incomplete_extra_sites')) t(scope)
 WHERE known>0 AND (scope='all' OR changed AND (scope='extra_sites' OR known<gap)) GROUP BY ALL ORDER BY 1,2,3)
 TO '../artifacts/hourly.csv' (HEADER);
CREATE TABLE complete AS FROM d WHERE known=gap;
COPY (SELECT panel,scope,kind,model,count(DISTINCT station) AS stations,count(*) AS gaps,sum(dates) AS days,
 round(avg(abs(depth-actual)),6) AS gap_mae,round(sum(ae)/sum(gap),6) AS hourly_mae,
 round(sum(day_peak_ae)/sum(dates),6) AS daily_peak_mae,round(sum(day_depth_ae)/sum(dates),6) AS daily_depth_mae,
 round(sum(actual),1) AS measured,round(sum(depth),3) AS estimated,round(100*(sum(depth)/nullif(sum(actual),0)-1),4) AS pct_bias,
 countif(actual=0) AS dry,countif(actual=0 AND depth>=0.1-1e-12) AS false_wet_01,
 countif(actual=0 AND depth>=1-1e-12) AS false_wet_1,
 sum(wet) AS wet_dates,sum(estimated) AS estimated_wet,sum(false_wet) AS false_wet_dates,
 sum(transitions) AS pairs,sum(starts) AS starts,sum(predicted_starts) AS estimated_starts,sum(false_start) AS false_starts
 FROM complete CROSS JOIN (VALUES ('all'),('extra_sites'),('used_1h'),('used_6h'),('used_12h'),('used_24h')) t(scope)
 WHERE scope='all' OR (scope='extra_sites' AND changed) OR (scope='used_'||gap||'h' AND used>0)
 GROUP BY ALL ORDER BY 1,2,3,4) TO '../artifacts/blocks.csv' (HEADER);
COPY (SELECT cohort,station,model,avg(abs(depth-actual) ORDER BY start) AS block_mae,
 sum(ae ORDER BY start)/sum(gap) AS hourly,abs(sum(depth-actual ORDER BY start))/sum(gap) AS imbalance,
 bool_or(used>0) AS controlled,false AS unused
 FROM complete WHERE kind='partial' AND panel='primary' GROUP BY ALL ORDER BY 1,2,3) TO 'per-site.csv' (HEADER);
