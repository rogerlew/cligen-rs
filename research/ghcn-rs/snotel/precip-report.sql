.bail on
SET threads=8;
ATTACH 'development.duckdb' AS dev (READ_ONLY);
COPY (SELECT * FROM blocks ORDER BY block) TO 'mask-list' (HEADER false);
COPY (SELECT block,t,field,qc,mm FROM dev.answers ORDER BY block,field,t) TO 'dev-list' (HEADER false);
COPY (SELECT fold,kind,days,gauge_gap_h,count(*) AS blocks,count(DISTINCT id) AS stations,countif(era) AS era,
 countif(strict_site) AS strict_comparison,countif(era AND strict_site) AS shared
 FROM targets GROUP BY 1,2,3,4 ORDER BY 1,2,3,4) TO 'reports/design.csv' (HEADER);
COPY (SELECT reserved_site,era_hi>0 AS hourly_era,strict_site,count(*) AS stations,
 sum(hi-lo) AS panel_hours,sum(hi//24-(lo+23)//24) AS panel_days
 FROM stations GROUP BY 1,2,3 ORDER BY 1,2,3) TO 'reports/stations.csv' (HEADER);
COPY (SELECT kind,field,qc,count(DISTINCT id) AS stations,count(DISTINCT block) AS blocks,count(*) AS labels,
 CASE WHEN field<>'gauge' THEN countif(mm>0) END AS positive
 FROM dev.answers JOIN development_blocks USING(block) GROUP BY 1,2,3 ORDER BY 1,2,3)
 TO 'reports/development.csv' (HEADER);
COPY (SELECT kind,month(local_start) AS start_month,daily_qc,if(daily_mm>0,'wet','dry') AS class,
 count(*) AS days,count(DISTINCT b.id) AS stations
 FROM development_blocks b JOIN daily d ON d.id=b.id AND d.t>=core_start AND d.t<core_end
 WHERE kind<>'outage' GROUP BY 1,2,3,4 ORDER BY 1,2,3,4) TO 'reports/controls.csv' (HEADER);
COPY (SELECT days AS length_days,count(*) AS blocks,sum(days) AS target_days,
 sum(d.valid_days) AS v_days,countif(d.valid_days=days) AS all_v_blocks,
 sum(d.wet_v) AS wet_v_days FROM development_blocks b
 JOIN (SELECT block,countif(qc='V') valid_days,countif(qc='V' AND mm>0) wet_v FROM dev.answers
 WHERE field='daily' GROUP BY block) d USING(block)
 GROUP BY 1 ORDER BY 1) TO 'reports/outages.csv' (HEADER);
COPY (SELECT kind,count(*) AS complete_days,countif(observed_mm>0) AS wet_days,sum(wet_hours) AS wet_hours,
 countif(daily_mm IS NOT NULL) AS controlled_days,
 countif(abs(daily_mm-observed_mm)>0.000001) AS different_total
 FROM dev.complete_direct_days a JOIN development_blocks b USING(block)
 JOIN daily d ON b.id=d.id AND a.day_h=d.t GROUP BY 1 ORDER BY 1) TO 'reports/direct.csv' (HEADER);
COPY (SELECT field,sum(accepted) AS accepted,sum(retained) AS visible,sum(scored) AS held,
 sum(suppressed) AS unscored FROM read_csv('validation/*.csv',header=false,columns={
 id:'VARCHAR',field:'VARCHAR',accepted:'INT',retained:'INT',scored:'INT',suppressed:'INT'})
 GROUP BY 1 ORDER BY 1) TO 'reports/counts.csv' (HEADER);


-- Conditional hourly scores need the control and the actual hourly sum separately.
COPY (SELECT kind,coalesce(daily_qc,'hidden') AS control_qc,
 CASE WHEN daily_mm IS NULL THEN 'hidden'
      WHEN observed_mm>0 AND daily_mm>0 THEN 'both_wet'
      WHEN observed_mm>0 THEN 'hourly_only'
      WHEN daily_mm>0 THEN 'daily_only' ELSE 'both_dry' END AS occurrence,
 count(*) AS days,countif(abs(daily_mm-observed_mm)>0.000001) AS different_total,
 countif(abs(daily_mm-observed_mm)>2.540001) AS over_2_54_mm
 FROM dev.complete_direct_days a JOIN development_blocks b USING(block)
 JOIN daily d ON b.id=d.id AND a.day_h=d.t
 GROUP BY 1,2,3 ORDER BY 1,2,3) TO 'reports/direct-controls.csv' (HEADER);
COPY (WITH totals AS (
 SELECT t//24 AS day_index,sum(direct_mm) AS amount FROM training_hourly
 WHERE id='2170:NV:SNTL' GROUP BY 1 HAVING count(direct_mm)=24),
 neighbors AS (SELECT t//24 AS day_index,daily_mm FROM training_daily
 WHERE id='2170:NV:SNTL' AND daily_mm IS NOT NULL)
 SELECT count(*) AS days,round(avg(abs(amount-b.daily_mm)),6) AS previous_mae_mm,
 round(avg(abs(amount-d.daily_mm)),6) AS same_mae_mm,round(avg(abs(amount-a.daily_mm)),6) AS next_mae_mm
 FROM totals h JOIN neighbors d ON h.day_index=d.day_index
 JOIN neighbors b ON h.day_index-1=b.day_index JOIN neighbors a ON h.day_index+1=a.day_index)
 TO 'reports/clock.csv' (HEADER);
