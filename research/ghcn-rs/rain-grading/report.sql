CREATE TABLE sites AS SELECT * FROM 'sites.csv' JOIN 'status.csv' USING(station);
CREATE TABLE days AS SELECT *,DATE '1980-01-01'+day_index AS dt FROM 'scores/*.parquet' SEMI JOIN (FROM sites WHERE status='ok') USING(station);
CREATE TABLE months AS
 SELECT station,date_trunc('month',dt)::DATE AS dt_month,max(gap) AS gap,
 countif(route>0) AS controlled,
 sum(truth ORDER BY dt) AS depth,sum(era ORDER BY dt) AS era_depth,sum(storm ORDER BY dt) AS storm_depth,sum(hybrid ORDER BY dt) AS hybrid_depth,
 countif(truth>0) AS wet,countif(era>0) AS era_wet,countif(storm>0) AS storm_wet,countif(hybrid>0) AS hybrid_wet,
 max(truth_peak) AS peak,max(era_peak) AS era_peak,max(storm_peak) AS storm_peak,max(hybrid_peak) AS hybrid_peak
 FROM days GROUP BY station,dt_month
 HAVING min(support)=24 AND count(*)=day(last_day(dt_month)) AND max(gap)>0;
COPY (SELECT cohort,status,count(*) AS stations,sum(day+week+month) AS hidden_hours,
 countif(complete_days=0) AS no_full_days FROM sites JOIN 'counts.csv' USING(station) GROUP BY ALL ORDER BY 1,2)
 TO '../artifacts/roster.csv' (HEADER);
COPY (SELECT cohort,gap,count(DISTINCT station) AS stations,sum(support) AS hours,
 countif(support=24) AS days,countif(support=24 AND route>0) AS controlled_days,
 round(sum(era_ae)/sum(support),5) AS era_hourly_mae,
 round(sum(storm_ae)/sum(support),5) AS storm_hourly_mae,round(sum(hybrid_ae)/sum(support),5) AS hybrid_hourly_mae,
 round(avg(abs(era-truth)) FILTER(support=24),4) AS era_daily_mae,
 round(avg(abs(storm-truth)) FILTER(support=24),4) AS storm_daily_mae,
 round(avg(abs(hybrid-truth)) FILTER(support=24),4) AS hybrid_daily_mae
 FROM days JOIN sites USING(station) WHERE gap>0 AND support>0 GROUP BY ALL ORDER BY 1,2)
 TO '../artifacts/hidden.csv' (HEADER);
COPY (SELECT cohort,gap,count(*) AS months,count(DISTINCT station) AS stations,
 round(avg(abs(era_depth-depth)),3) AS era_mm,round(avg(abs(storm_depth-depth)),3) AS storm_mm,round(avg(abs(hybrid_depth-depth)),3) AS hybrid_mm,
 round(avg(abs(era_wet-wet)),3) AS era_days,round(avg(abs(storm_wet-wet)),3) AS storm_days,round(avg(abs(hybrid_wet-wet)),3) AS hybrid_days,
 round(avg(abs(era_peak-peak)),3) AS era_mmh,round(avg(abs(storm_peak-peak)),3) AS storm_mmh,round(avg(abs(hybrid_peak-peak)),3) AS hybrid_mmh
 FROM months JOIN sites USING(station) GROUP BY ALL ORDER BY 1,2)
 TO '../artifacts/months.csv' (HEADER);
-- Post-fit diagnostics. Do not assign a station grade from these subsets.
COPY (SELECT cohort,CASE WHEN controlled=0 THEN 'none' WHEN controlled=day(last_day(dt_month))
      THEN 'all' ELSE 'some' END AS days_controlled,count(*) AS months,
      round(avg(abs(era_depth-depth)),3) AS era_mm,round(avg(abs(storm_depth-depth)),3) AS storm_mm,
      round(avg(abs(hybrid_depth-depth)),3) AS hybrid_mm,round(avg(abs(hybrid_peak-peak)),3) AS hybrid_mmh
      FROM months JOIN sites USING(station) WHERE gap=30 GROUP BY ALL ORDER BY 1,2)
      TO '../artifacts/controls.csv' (HEADER);
CREATE TABLE stats AS SELECT station,count(*) AS n,count(DISTINCT quarter(dt_month)) AS quarters,
 count(DISTINCT year(dt_month)) AS years,sum(controlled) AS controlled_days,
 avg(abs(era_depth-depth) ORDER BY dt_month) AS era_depth,
 avg(abs(storm_depth-depth) ORDER BY dt_month) AS storm_depth,
 avg(abs(hybrid_depth-depth) ORDER BY dt_month) AS hybrid_depth,
 avg(abs(era_wet-wet) ORDER BY dt_month) AS era_wet,
 avg(abs(storm_wet-wet) ORDER BY dt_month) AS storm_wet,
 avg(abs(hybrid_wet-wet) ORDER BY dt_month) AS hybrid_wet,
 avg(abs(era_peak-peak) ORDER BY dt_month) AS era_peak,
 avg(abs(storm_peak-peak) ORDER BY dt_month) AS storm_peak,
 avg(abs(hybrid_peak-peak) ORDER BY dt_month) AS hybrid_peak
 FROM months WHERE gap=30 GROUP BY station;
CREATE TABLE grades AS WITH metrics AS (
 SELECT station,cohort,status,lo,hi,offset_hours,n,quarters,years,controlled_days,u.* FROM sites LEFT JOIN stats USING(station)
 CROSS JOIN LATERAL (VALUES
 ('depth_mm',era_depth,storm_depth,hybrid_depth),('wet_days',era_wet,storm_wet,hybrid_wet),
 ('peak_mm_h',era_peak,storm_peak,hybrid_peak)) u(measure,baseline,storm,hybrid))
SELECT * FROM metrics CROSS JOIN LATERAL (VALUES ('storm',storm),('hybrid',hybrid)) v(model,mae);
-- Wet-day errors are integer counts. Compare totals exactly, including ties.
CREATE MACRO wet_band(test_count,ref_count,pct) AS CASE
 WHEN 100*test_count<ref_count*(100-pct) THEN 'lower'
 WHEN 100*test_count>ref_count*(100+pct) THEN 'higher'
 ELSE 'comparable' END;
SELECT IF(wet_band(45,50,10)='comparable' AND wet_band(55,50,10)='comparable'
 AND wet_band(44,55,20)='comparable' AND wet_band(32,40,20)='comparable'
 AND wet_band(0,0,5)='comparable' AND wet_band(44,50,10)='lower'
 AND wet_band(56,50,10)='higher','ok',error('band boundary'));
CREATE MACRO grade(tol) AS CASE WHEN status<>'ok' OR coalesce(n,0)<8 OR years<3 OR quarters<4 THEN 'insufficient'
 WHEN measure='wet_days' THEN wet_band(round(mae*n)::BIGINT,round(baseline*n)::BIGINT,round(100*tol)::INT)
 WHEN mae<baseline*(1-tol) THEN 'lower' WHEN mae>baseline*(1+tol) THEN 'higher' ELSE 'comparable' END;
CREATE TABLE labels AS SELECT *,grade(tol) AS label FROM grades CROSS JOIN (VALUES (.05),(.10),(.20)) t(tol);
COPY (SELECT cohort,measure,model,tol,countif(label='lower') AS lower_error,countif(label='comparable') AS comparable,
 countif(label='higher') AS higher_error,countif(label='insufficient') AS insufficient FROM labels
 GROUP BY ALL ORDER BY 1,2,3,4) TO '../artifacts/grades.csv' (HEADER);
ATTACH 'grading.duckdb' AS g;
CREATE OR REPLACE TABLE g.grades AS SELECT * EXCLUDE(storm,hybrid,tol) FROM labels WHERE tol=.10 ORDER BY station,measure,model;
CREATE OR REPLACE TABLE g.months AS FROM months ORDER BY station,dt_month;
CREATE OR REPLACE TABLE g.sources AS FROM 'alignment.parquet';
CREATE OR REPLACE TABLE g.sites AS FROM sites;
SELECT IF(count(*)=6462 AND count(DISTINCT(station,measure,model))=6462,'ok',error('grade keys')) FROM g.grades;
DETACH g;
