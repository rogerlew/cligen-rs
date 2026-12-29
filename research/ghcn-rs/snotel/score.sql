.bail on
SET threads=1;
SET VARIABLE expected=(SELECT 26304*count(*) FROM read_csv('pilot/ids',columns={id:'VARCHAR'},header=false));
CREATE TABLE hourly AS
 SELECT replace(split_part(split_part(filename,'/',-1),'.',1),'_',':') AS station,
 TIMESTAMP '2019-01-01'+local_index*INTERVAL 1 HOUR AS station_time,* EXCLUDE(filename)
 FROM read_parquet('pilot/predictions/*.parquet',filename=true) ORDER BY station,local_index;
CREATE TABLE input AS FROM 'pilot/input.parquet' ORDER BY id,local_index;
CREATE TABLE held AS SELECT station,local_index,hidden_hours,'precip' AS field,precip_truth AS truth,
 precip_era AS era,precip_local AS calibrated,precip_hybrid AS hybrid FROM hourly WHERE precip_truth IS NOT NULL
 UNION ALL SELECT station,local_index,hidden_hours,'temp' AS field,temp_truth AS truth,
 temp_era AS era,temp_local AS calibrated,temp_hybrid AS hybrid FROM hourly WHERE temp_truth IS NOT NULL
 UNION ALL SELECT station,local_index,hidden_hours,'humidity' AS field,humidity_truth AS truth,
 humidity_era AS era,humidity_local AS calibrated,humidity_hybrid AS hybrid FROM hourly WHERE humidity_truth IS NOT NULL
 UNION ALL SELECT station,local_index,hidden_hours,'speed' AS field,speed_truth AS truth,
 speed_era AS era,speed_local AS calibrated,speed_hybrid AS hybrid FROM hourly WHERE speed_truth IS NOT NULL
 UNION ALL SELECT station,local_index,hidden_hours,'direction' AS field,direction_truth AS truth,
 direction_era AS era,direction_local AS calibrated,direction_hybrid AS hybrid FROM hourly WHERE direction_truth IS NOT NULL ;
CREATE TEMP MACRO diff(field,x,y) AS if(field='direction',(x-y+540)%360-180,x-y);
CREATE TABLE scores AS
 WITH metric AS (UNPIVOT held ON era,calibrated,hybrid INTO NAME model VALUE predicted),
 errors AS (SELECT *,diff(field,predicted,truth) AS err FROM metric)
 SELECT field,model,coalesce(hidden_hours,0) AS block_hours,count(DISTINCT station) AS stations,
 count(*) AS n,round(avg(abs(err)),6) AS mae,round(sqrt(avg(err*err)),6) AS rmse,round(avg(err),6) AS bias
 FROM errors GROUP BY GROUPING SETS ((field,model),(field,model,hidden_hours))
 ORDER BY field,block_hours,model;
SELECT if(count(*)=getvariable('expected') AND count(DISTINCT (station,local_index))=getvariable('expected') AND
 countif(precip_filled<0 OR humidity_filled NOT BETWEEN 0 AND 100 OR speed_filled<0
 OR direction_filled NOT BETWEEN 0 AND 360 OR (speed_filled=0 AND direction_filled IS NOT NULL)
 OR (precip_obs IS NOT NULL AND precip_obs IS DISTINCT FROM precip_filled)
 OR (temp_obs IS NOT NULL AND temp_obs IS DISTINCT FROM temp_filled)
 OR (humidity_obs IS NOT NULL AND humidity_obs IS DISTINCT FROM humidity_filled)
 OR (speed_obs IS NOT NULL AND speed_obs IS DISTINCT FROM speed_filled)
 OR (direction_obs IS NOT NULL AND direction_obs IS DISTINCT FROM direction_filled))=0,
 'pass',error('calendar or observed value')) AS calendar FROM hourly;
SELECT if(count(*)>0 AND countif(truth IS NULL OR era IS NULL OR calibrated IS NULL OR hybrid IS NULL)=0,
 'pass',error('missing prediction')) AS aligned FROM held;
CREATE TABLE rain_days AS
 SELECT id,local_index//24 AS d,max(total_mm) AS mm,sum(precip) AS rises_mm,
 count(precip) AS available,countif(direct_precip) AS direct,countif(rain_method=2) AS constrained,
 sum(precip_filled) AS reconstructed_mm,sum(daily_shape) AS era_shape_mm
 FROM input JOIN (SELECT station AS id,* EXCLUDE(station,direct_precip) FROM hourly) USING(id,local_index)
 GROUP BY id,d ORDER BY id,d;
SELECT if(count(*)>0 AND max(abs(reconstructed_mm-mm))<1e-7,'pass',error('mass balance')) AS conservation
 FROM rain_days WHERE constrained=24;
COPY scores TO 'pilot/scores.csv' (HEADER);
COPY (SELECT count(*) AS days_with_controls,sum(available) AS candidate_hours,round(sum(rises_mm),3) AS candidate_mm,
 round(sum(mm),3) AS control_mm,countif(direct=0 AND constrained=24) AS checked_days,countif(direct>0 AND constrained=24) AS checked_mixed_days,
 countif(available=24) AS complete_input_days,round(sum(rises_mm) FILTER(available=24),3) AS complete_rises_mm,
 round(sum(mm) FILTER(available=24),3) AS complete_control_mm
 FROM rain_days WHERE mm IS NOT NULL) TO 'pilot/gauges.csv' (HEADER);
SELECT * FROM scores WHERE block_hours=0;
CHECKPOINT;
