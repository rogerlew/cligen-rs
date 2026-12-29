.bail on
SET threads=8;
CREATE TABLE era_missing AS FROM read_csv('causes/*.csv',header=false,columns={id:'VARCHAR',
 pattern:'VARCHAR',temperature:'VARCHAR',gauge:'VARCHAR',rain_control:'VARCHAR',rain:'VARCHAR',hours:'INT'});
CREATE TEMP TABLE sums AS SELECT id,field,sum(hours) AS h,max(hours) AS mx,
 sum(if(hours>=720,hours,0)) AS ln,sum(if(hours>2160,hours,0)) AS br
 FROM gaps GROUP BY id,field;
WITH m AS (SELECT id,field,sum(exposure_h) AS exposure,sum(accepted_h) AS observed FROM monthly GROUP BY ALL),
 s AS (SELECT id,field,sum(span) AS within_seg,sum(valid) AS kept FROM segments GROUP BY ALL)
SELECT if(count(*)=934*23 AND count(DISTINCT(q.id,q.field))=count(*)
 AND countif(coalesce(exposure,0)<>span OR coalesce(observed,0)<>valid OR coalesce(kept,0)<>valid
 OR coalesce(within_seg,0)+coalesce(br,0)<>span OR coalesce(h,0)<>missing OR coalesce(mx,0)<>longest
 OR coalesce(ln,0)<>long_hours OR (span=0 AND (eligible OR first_h IS NOT NULL OR end_h IS NOT NULL))
 OR (span>0 AND (first_h<0 OR end_h>403248 OR end_h-first_h<>span OR
 (slot_hours=1 AND (first_h<start_h OR end_h>stop_h)) OR
 (slot_hours=24 AND (first_local::DATE<start_day OR last_local::DATE>end_day)))))=0,
 'pass',error('station coverage mismatch')) AS conservation FROM quality q
 JOIN stations USING(id) LEFT JOIN sums USING(id,field) LEFT JOIN m USING(id,field) LEFT JOIN s USING(id,field);
SELECT if(count(*)=98711839 AND countif(g.start_h<=q.first_h OR g.start_h+hours>=q.end_h OR
 hours<=0 OR hours%slot_hours<>0 OR g.start_h%slot_hours<>0)=0,
 'pass',error('invalid gaps')) AS gaps_checked FROM gaps g JOIN quality q USING(id,field);
SELECT if(countif(longest>2160 OR valid<=0)=0,'pass',error('split failed')) AS splits FROM segments;
SELECT if(countif(off_schedule_missing_h<0 OR off_schedule_missing_h>missing_h
 OR (period_h>0 AND (exposure_h<672 OR aligned*10<9*accepted_h OR aligned*10<9*scheduled
 OR missing_h<>off_schedule_missing_h+scheduled-aligned)))=0,
 'pass',error('cadence')) AS cadence_checked FROM monthly;
SELECT if(count(*)=934 AND countif(coalesce(h,0)<>missing)=0,'pass',error('missing breakdown')) AS components
 FROM quality LEFT JOIN (SELECT id,sum(hours) h FROM era_missing GROUP BY id) USING(id) WHERE field='hourly_era';
SELECT if(count(*)=934 AND countif(full_triple AND NOT full_pair OR split_triple AND NOT split_pair)=0,
 'pass',error('joint overlap')) AS joint_check FROM station_screen;
SELECT if(count(*)=934*4 AND countif(covered_slots>missing_slots OR missing_slots*slot_hours<>missing)=0,
 'pass',error('alternate scope')) AS secondary_check FROM alternates a JOIN quality q ON q.id=a.id
 AND field=CASE WHEN alternate='PRCP::2' THEN 'rain_day' WHEN alternate='PREC::2' THEN 'gauge' ELSE 'temp' END;
SELECT if(count(*)=934*21 AND sum(in_window)=887087420,'pass',error('QC snapshot')) AS inputs_checked FROM input_qc;
CHECKPOINT;

-- Coverage of other predictors inside exactly the same candidate-hour windows.
-- Outside a channel's support is separate from missing time inside its record.
CREATE TABLE era_availability AS
WITH windows AS (
 SELECT q.id,q.field,e.span AS window_h,e.first_h AS a,e.end_h AS b,
 if(q.valid>0,greatest(0,least(q.end_h,e.end_h)-greatest(q.first_h,e.first_h)),0) AS supported_h
 FROM quality e JOIN quality q USING(id)
 WHERE e.field='hourly_era' AND e.eligible AND q.field IN
 ('temp','gauge','rain_day','gauge_pair','rain_direct','humidity','wind_speed','wind_vector','solar','swe','snow_depth','hourly_era')),
 loss AS (
 SELECT id,field,sum(least(g.start_h+hours,b)-greatest(g.start_h,a)) AS missing
 FROM gaps g JOIN windows USING(id,field) WHERE g.start_h<b AND g.start_h+hours>a GROUP BY 1,2)
SELECT id,field,window_h,window_h-supported_h AS outside_support_h,supported_h,
 coalesce(missing,0)::INT AS missing_h,supported_h-missing_h AS accepted_h
 FROM windows LEFT JOIN loss USING(id,field);
SELECT if(count(*)=643*12 AND countif(e.accepted_h<0 OR e.outside_support_h<0 OR
 (e.field='hourly_era' AND e.accepted_h<>q.valid))=0,'pass',error('era coverage mismatch')) AS era_checked
 FROM era_availability e JOIN quality q USING(id,field);
SET VARIABLE paths=(SELECT list(replace(filename,'.json','.parquet')) FROM sources WHERE duration='HOURLY'
 AND filename IS NOT NULL AND list_contains(string_split(split_part(request,' ',6),','),'PREC::1'));
CREATE TABLE era_gauge_flags AS
 SELECT qc,count(*) AS source_rows,count(value) AS non_null,min(value) AS min_in,max(value) AS max_in
 FROM read_parquet(getvariable('paths')) JOIN station_screen ON station=id
 WHERE element='PREC::1' AND era_candidate AND period-87648 BETWEEN
 date_diff('hour',date '1980-01-01',era_first) AND date_diff('hour',date '1980-01-01',era_last)
 GROUP BY qc ORDER BY source_rows DESC;
CHECKPOINT;
