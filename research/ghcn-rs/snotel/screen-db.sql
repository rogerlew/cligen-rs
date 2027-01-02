.bail on
SET threads=8;
SET memory_limit='14GB';
CREATE MACRO local_stamp(h) AS TIMESTAMP '1980-01-01' + h * INTERVAL 1 HOUR;
CREATE TEMP VIEW events AS FROM 'events/*.parquet';
CREATE TABLE input_qc AS FROM read_csv('counts/*.csv',header=false,
 columns={id:'VARCHAR',duration:'VARCHAR',element:'VARCHAR',in_window:'INT',bad_flag:'INT',
 bad_value:'INT',equal_copies:'INT',conflicting_labels:'INT',outside_range:'INT'});
CREATE TABLE alternates AS FROM read_csv('alternates/*.csv',header=false,
 columns={id:'VARCHAR',duration:'VARCHAR',alternate:'VARCHAR',missing_slots:'INT',covered_slots:'INT'});
CREATE TEMP VIEW screened AS
 SELECT id,field,kind,step AS slot_hours,if(valid>0,a,NULL) AS first_h,if(valid>0,b,NULL) AS end_h,
 local_stamp(first_h) AS first_local,local_stamp(end_h-step) AS last_local,
 b-a AS span,valid,b-a-valid AS missing,longest,long_hours,valid::DOUBLE/nullif(b-a,0) AS coverage,
 valid<87660 AS short_record,10*valid<9*(b-a) AS sparse,longest>2160 AS extended_gap,
 20*long_hours>b-a AS long_burden,
 NOT(short_record OR sparse OR extended_gap OR long_burden) AS eligible
 FROM events WHERE kind IN ('series','segment');
CREATE TABLE quality AS SELECT * EXCLUDE(kind) FROM screened WHERE kind='series' ORDER BY id,field;
CREATE TABLE segments AS SELECT * EXCLUDE(kind) FROM screened WHERE kind='segment' ORDER BY id,field,first_h;
CREATE TABLE monthly AS
 SELECT id,field,date_trunc('month',local_stamp(a))::DATE AS month_start,b-a AS exposure_h,
 valid AS accepted_h,b-a-valid AS missing_h,period_h,if(period_h>0,phase,NULL) AS phase,
 scheduled,aligned,if(period_h>0,b-a-scheduled-(valid-aligned),0) AS off_schedule_missing_h
 FROM events WHERE kind='month';
CREATE TABLE annual AS
 SELECT id,field,year(month_start) AS yr,sum(exposure_h)::INT AS exposure_h,
 sum(accepted_h)::INT AS accepted_h,sum(missing_h)::INT AS missing_h,
 date_diff('hour',make_date(yr,1,1),make_date(yr+1,1,1))::INT AS calendar_h,
 sum(off_schedule_missing_h)::INT AS off_schedule_missing_h
 FROM monthly GROUP BY 1,2,3;
CREATE TABLE gaps AS
 SELECT id,field,a AS start_h,b-a AS hours FROM events WHERE kind='gap';
CREATE VIEW outages AS
 SELECT *,local_stamp(start_h) AS start_local,local_stamp(start_h+hours) AS resume_local FROM gaps;
CREATE TABLE gap_summary AS
 SELECT id,field,month(local_stamp(start_h)) AS start_month,
 CASE WHEN hours=1 THEN '01 1h' WHEN hours<6 THEN '02 2-5h' WHEN hours<24 THEN '03 6-23h'
 WHEN hours<168 THEN '04 1-6d' WHEN hours<720 THEN '05 7-29d' WHEN hours<=2160 THEN '06 30-90d'
 ELSE '07 >90d' END AS duration,count(*) AS events,sum(hours)::BIGINT AS missing_h,
 max(hours) AS longest FROM gaps GROUP BY 1,2,3,4;
CREATE TABLE candidates AS
 WITH windows AS (
 SELECT 'full' AS policy,id,field,first_h,end_h FROM quality WHERE eligible
 UNION ALL SELECT 'split',id,field,first_h,end_h FROM segments WHERE eligible),
 pairs AS (
 SELECT t.id,t.policy,greatest(t.first_h,r.first_h) AS lo,least(t.end_h,r.end_h) AS hi
 FROM windows t JOIN windows r USING(id,policy)
 WHERE t.field='temp' AND r.field='rain_day' AND hi-lo>=87660),
 triples AS (
 SELECT p.id,p.policy,greatest(p.lo,g.first_h) AS lo3,least(p.hi,g.end_h) AS hi3
 FROM pairs p JOIN windows g USING(id,policy)
 WHERE g.field='gauge' AND hi3-lo3>=87660)
 SELECT id,policy,'temp_daily_rain' AS required,lo AS first_h,hi AS end_h,hi-lo AS overlap_h FROM pairs
 UNION ALL SELECT id,policy,'temp_daily_rain_gauge',lo3,hi3,hi3-lo3 FROM triples;
CREATE TABLE station_screen AS
 WITH joint AS (SELECT id,bool_or(policy='full') AS full_pair,
 bool_or(policy='full' AND required='temp_daily_rain_gauge') AS full_triple,
 bool_or(policy='split') AS split_pair,bool_or(policy='split' AND required='temp_daily_rain_gauge') AS split_triple
 FROM candidates GROUP BY id)
 SELECT s.*,coalesce(full_pair,false) AS full_pair,coalesce(full_triple,false) AS full_triple,
 coalesce(split_pair,false) AS split_pair,coalesce(split_triple,false) AS split_triple,
 j.eligible AS joint_full,e.eligible AS era_candidate,e.first_local AS era_first,e.last_local AS era_last,
 e.valid AS era_accepted_h,e.coverage AS era_coverage,e.longest AS era_longest
 FROM stations s LEFT JOIN joint USING(id) JOIN quality j USING(id) JOIN quality e USING(id)
 WHERE j.field='joint' AND e.field='hourly_era' ORDER BY id;
CHECKPOINT;
