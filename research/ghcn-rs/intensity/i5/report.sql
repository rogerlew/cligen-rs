.bail on
SET threads=1;
CREATE VIEW reference_scores AS SELECT * EXCLUDE(model) FROM 'baseline.parquet' WHERE model='multi';
CREATE TABLE repeated AS SELECT parse_dirname(filename) AS experiment,* EXCLUDE(filename)
 FROM read_parquet('*/scores.parquet',filename=true);
WITH delta AS (
 SELECT experiment,r.* FROM (SELECT DISTINCT experiment FROM repeated) CROSS JOIN reference_scores r
 EXCEPT ALL SELECT * EXCLUDE(model) FROM repeated WHERE model='rain'
)
SELECT IF((SELECT count(*) FROM repeated)=477270 AND (SELECT count(*) FROM reference_scores)=31818
 AND (SELECT count(DISTINCT experiment) FROM repeated)=5 AND count(*)=0,
 'pass',error('I3 changed')) AS control FROM delta;
CREATE TABLE scores AS SELECT * EXCLUDE(experiment) FROM repeated WHERE model!='rain' OR experiment='joint';
SELECT IF(count(*)=349998 AND count(DISTINCT (key,model))=349998,
 'pass',error('duplicate or missing scores')) AS keys FROM scores;

CREATE TABLE available AS
 SELECT key,'instability' AS model,use_instability AS used,ess_instability AS ess FROM 'thermo/draws.parquet'
 UNION ALL
 SELECT key,'moisture' AS model,use_moisture AS used,ess_moisture AS ess FROM 'thermo/draws.parquet'
 UNION ALL
 SELECT key,'ascent' AS model,use_ascent AS used,ess_ascent AS ess FROM 'flow/draws.parquet'
 UNION ALL
 SELECT key,'motion' AS model,use_motion AS used,ess_motion AS ess FROM 'flow/draws.parquet'
 UNION ALL
 SELECT key,'mask' AS model,use_mask AS used,ess_mask AS ess FROM 'joint/draws.parquet'
 UNION ALL
 SELECT key,'joint' AS model,use_joint AS used,ess_joint AS ess FROM 'joint/draws.parquet'
 UNION ALL
 SELECT key,'early_mask' AS model,use_early_mask AS used,ess_early_mask AS ess FROM 'early/draws.parquet'
 UNION ALL
 SELECT key,'early' AS model,use_early AS used,ess_early AS ess FROM 'early/draws.parquet'
 UNION ALL
 SELECT key,'terrain_mask' AS model,use_terrain_mask AS used,ess_terrain_mask AS ess FROM 'terrain/draws.parquet'
 UNION ALL
 SELECT key,'terrain' AS model,use_terrain AS used,ess_terrain AS ess FROM 'terrain/draws.parquet';
SELECT IF(count(*)=318180 AND countif(used IN (0,1) AND ess>0 AND ess<=64.000001)=318180 AND
 (SELECT countif(use_terrain!=use_terrain_mask OR ess_terrain>ess_terrain_mask+1e-6) FROM 'terrain/draws.parquet')=0 AND
 (SELECT countif(use_mask!=use_joint OR ess_joint>ess_mask+1e-6) FROM 'joint/draws.parquet')=0 AND
 (SELECT countif(use_early_mask!=use_early OR ess_early>ess_early_mask+1e-6) FROM 'early/draws.parquet')=0,
 'pass',error('support mismatch')) AS support FROM available;
COPY (SELECT model,countif(used=1) AS active,countif(used=0) AS fallback,
 count(DISTINCT station) FILTER(used=1) AS sites,
 round(avg(ess) FILTER(used=1),3) AS mean_ess,
 round(median(ess) FILTER(used=1),3) AS median_ess,
 round(min(ess) FILTER(used=1),3) AS min_ess
 FROM available JOIN scores USING(key,model) GROUP BY model ORDER BY model)
 TO 'support.csv' (HEADER);
CREATE TABLE groups AS
SELECT s.*,unnest(['all',if(h100>=1000,'h>=10',if(h100<=100,'h<=1','1<h<10')),
   if(p30_100>h100,'ratio>2','ratio<=2'),if(use_joint=1,'eligible','fallback')]) AS segment
FROM scores s JOIN 'joint/draws.parquet' USING(key);

CREATE TABLE grouped AS
SELECT model,segment,station,state,count(*) AS events,countif(p30_100>1400) AS tail,
       avg(bias) FILTER (WHERE p30_100>1400) AS tail_bias,
       avg(COLUMNS('^(crps|mae|bias|coverage|width|brier|timing|nearest|wet_mae|wet_bias|concentration|alignment)$'))
FROM groups GROUP BY ALL;
CREATE VIEW totals AS
 SELECT 'site' AS weight,model,segment,count(*) AS sites,sum(events) AS events,sum(tail) AS tail,
 count(tail_bias) AS tail_sites,avg(tail_bias) AS tail_bias,
 avg(COLUMNS('^(crps|mae|bias|coverage|width|brier|timing|nearest|wet_mae|wet_bias|concentration|alignment)$'))
 FROM grouped GROUP BY ALL
 UNION ALL
 SELECT 'pooled',model,segment,count(DISTINCT station),count(*),countif(p30_100>1400),
 count(DISTINCT station) FILTER (WHERE p30_100>1400),avg(bias) FILTER (WHERE p30_100>1400),
 avg(COLUMNS('^(crps|mae|bias|coverage|width|brier|timing|nearest|wet_mae|wet_bias|concentration|alignment)$'))
 FROM groups GROUP BY ALL;
COPY (SELECT weight,model,segment,sites,events,tail,tail_sites,
      round(COLUMNS(* EXCLUDE(weight,model,segment,sites,events,tail,tail_sites)),7)
      FROM totals ORDER BY segment,weight,model) TO 'metrics.csv' (HEADER);
COPY (WITH by_state AS (
  SELECT state,model,count(*) AS sites,sum(events) AS events,avg(crps) AS crps,avg(mae) AS mae,
     avg(timing) AS timing,avg(brier) AS brier,avg(coverage) AS coverage,avg(tail_bias) AS tail_bias,
     sum(crps) AS total
  FROM grouped WHERE segment='all' GROUP BY ALL
)
SELECT state,model,sites,events,round(crps,7) AS crps,round(mae,7) AS mae,
   round(timing,5) AS timing_min,round(brier,7) AS brier,round(coverage,7) AS coverage,
   round(tail_bias,5) AS tail_bias,
   round((sum(total) OVER(PARTITION BY model)-total)/(118-sites),7) AS omit_crps
FROM by_state ORDER BY state,model) TO 'states.csv' (HEADER);
COPY (SELECT model,round(100*(1-crps/u),6) AS site_gain_pct,
    round(100*(1-mae/m),6) AS site_mae_gain_pct FROM (
 SELECT model,crps,mae,max(crps) FILTER(model='rain') OVER() AS u,
 max(mae) FILTER(model='rain') OVER() AS m
 FROM totals WHERE segment='all' AND weight='site'
) ORDER BY model) TO 'gain.csv' (HEADER);
