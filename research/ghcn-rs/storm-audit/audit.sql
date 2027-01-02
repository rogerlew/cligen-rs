.bail on
CREATE TEMP TABLE days AS
select distinct station,local_date,local_date-offset_hours*interval 1 hour a,offset_hours,missing_hours, reported_mm, before_mm
from 'flagged.csv' join stations using(station);
SET VARIABLE files=(select list('original/'||year(local_date)||'/GHCNh_'||station||'_'||year(local_date)||'.parquet') from days);
COPY (select station,date::timestamp t,precipitation p,precipitation_measurement_code m,precipitation_quality_code q,precipitation_report_type r,precipitation_source_code s,precipitation_3_hour p3,precipitation_6_hour p6,precipitation_24_hour p24,precipitation_5_minute p5,precipitation_15_minute p15,precipitation_6_hour_quality_code q6,precipitation_6_hour_report_type r6,precipitation_6_hour_measurement_code m6 from read_parquet(getvariable('files')) join days using(station) where t between a-interval 1 hour and a+interval 25 hour order by station,t) to 'reports.parquet';
CREATE TEMP TABLE site AS
 SELECT column0 id,'USW000'||column2 station,strptime(column3,'%Y%m%d')::DATE AS local_date
 FROM read_csv('sites.txt',delim=' ',header=false,all_varchar=true);
CREATE TEMP TABLE hours AS
 SELECT id,station,local_date,utc_start,utc_start+offset_hours*interval 1 hour AS lst,
 obs_precip_mm,precip_mm,rain_gap,rain_control,reported_mm,missing_hours,before_mm
 FROM hourly JOIN days USING(station,local_date) JOIN site USING(station,local_date);
SELECT IF(count(*)=288 AND count(DISTINCT(station,utc_start))=288 AND count(DISTINCT station)=12
 AND countif(precip_mm>100 AND rain_gap>0)=13 AND bool_and(rain_gap=0 OR rain_control=1),
 'ok',error('hours')) FROM hours;
SELECT IF(count(*)=12 AND bool_and(n=24 AND gaps=missing_hours AND abs(total-reported_mm)<1e-7),
 'ok',error('days')) FROM (SELECT station,missing_hours,reported_mm,count(*) n,sum(precip_mm) total,
 countif(rain_gap>0) gaps FROM hours GROUP BY ALL);
SELECT IF(count(*)=13 AND bool_and(h.precip_mm=f.precip_mm AND h.rain_gap=f.rain_gap),'ok',error('keys'))
 FROM 'flagged.csv' f JOIN hours h USING(station,utc_start);
-- The stamp is the reported time. Do not add running SPECI totals.
CREATE TEMP TABLE isd AS
 SELECT id,strptime(line[16:27],'%Y%m%d%H%M') AS t,trim(line[42:46]) kind,
 regexp_extract(line,'AA[1-4]24([0-9]{4})[0-9A-Z]([0-9A-Z])',1) AS day_tenths,
 regexp_extract(line,'AA[1-4]24([0-9]{4})[0-9A-Z]([0-9A-Z])',2) AS day_q,
 regexp_extract(line,'REMMET[0-9]{3}(.*?)(EQD|$)',1) AS metar
 FROM read_csv('isd.tsv',delim='\t',quote='',header=false,columns={'id':'VARCHAR','line':'VARCHAR'});
-- Fixed local minute labels. Use only unbracketed numeric increments.
CREATE TEMP TABLE minutes AS
 WITH raw AS (SELECT line[1:5] wban,try_strptime(line[14:25],'%Y%m%d%H%M') AS stamp,
 line[26:29] hhmm,trim(line[43:50]) amount
 FROM read_csv('*.dat',delim='\t',quote='',header=false,columns={'line':'VARCHAR'}))
 SELECT id,stamp,hhmm,amount,IF(regexp_full_match(amount,'[0-9]+[.][0-9]{2}'),amount::DECIMAL(5,2),NULL) inches
 FROM raw JOIN site ON wban=right(station,5) AND stamp BETWEEN local_date AND local_date+interval 1 day;
SELECT IF(count(*)=count(DISTINCT(id,stamp)) AND bool_and(hhmm=strftime(utc_start+minute(stamp)*interval 1 minute,'%H%M')),
 'ok',error('minute labels')) FROM minutes JOIN hours USING(id) WHERE date_trunc('hour',stamp)=lst;
CREATE TEMP TABLE slots AS
 WITH minute_bins AS (
 SELECT id,date_trunc('hour',stamp) lst,count(*) samples,count(inches) numeric_minutes,
 IF(count(inches)=60,sum(inches)*25.4,NULL) minute_sum_mm FROM minutes GROUP BY 1,2),
 remarks AS (SELECT id,date_trunc('hour',t) utc_start,
 bool_or(regexp_matches(metar,'(^| )PNO( |$)')) pno,
 bool_or(contains(metar,'PWINO')) pwino,bool_or(contains(metar,'6////')) incomplete_accumulation,
 bool_or(contains(metar,'RVRNO RMK') AND NOT contains(metar,'RMK AO2')) sparse_report
 FROM isd WHERE kind='FM-15' AND metar<>'' GROUP BY 1,2)
 SELECT h.*,samples,numeric_minutes,minute_sum_mm,pno,pwino,incomplete_accumulation,sparse_report,
 r.r end_type,r.p end_mm,r.q end_q,r.p6 end_6h_mm
 FROM hours h LEFT JOIN minute_bins USING(id,lst) LEFT JOIN remarks USING(id,utc_start)
 LEFT JOIN 'reports.parquet' r ON h.station=r.station AND r.t=h.utc_start+interval 1 hour AND r.r IN ('FM15','SYMT');
SELECT IF(count(*)=288,'ok',error('slot duplicates')) FROM slots;
COPY (SELECT id,station,utc_start,lst,obs_precip_mm,round(precip_mm,3) assembled_mm,rain_gap,
 end_type,end_mm,end_q,end_6h_mm,samples,numeric_minutes,minute_sum_mm,pno,pwino,incomplete_accumulation,sparse_report
 FROM slots ORDER BY id,utc_start) TO '../artifacts/hours.csv' (HEADER);
COPY (SELECT id,t,p,m,q,r,s,p3,p6,p24,q6,r6 FROM 'reports.parquet' JOIN site USING(station)
 WHERE p IS NOT NULL OR coalesce(p3,p6,p24) IS NOT NULL ORDER BY id,t) TO '../artifacts/reports.csv' (HEADER);
COPY (WITH per_day AS (SELECT id,station,local_date,reported_mm,missing_hours,
 round(sum(obs_precip_mm),1) retained_mm,round(before_mm,2) before_mm,
 count(end_mm) end_reports, round(sum(end_mm),1) end_sum_mm,max(end_mm) end_peak_mm,
 countif(obs_precip_mm=0 AND pno) zeros_pno,countif(obs_precip_mm=0 AND pwino) zeros_pwino,
 countif(obs_precip_mm=0 AND sparse_report) zeros_sparse,
 count(minute_sum_mm) complete_minute_bins, max(minute_sum_mm) max_complete_mm,
 max(utc_start)+interval 59 minute close_utc FROM slots GROUP BY ALL)
 SELECT d.* EXCLUDE(close_utc),try_cast(day_tenths AS INT)/10. AS isd_sod_mm,day_q
 FROM per_day d LEFT JOIN isd i ON i.id=d.id AND i.kind='SOD' AND i.t=d.close_utc ORDER BY d.id)
 TO '../artifacts/days.csv' (HEADER);
COPY (SELECT id,t,kind,metar FROM isd JOIN site USING(id) JOIN days USING(station,local_date)
 WHERE t>=a AND t<a+interval 24 hour AND kind='FM-15' AND metar<>'' ORDER BY id,t,metar)
 TO 'metar.parquet' (FORMAT parquet);
-- Sensitivity to the event year. Omit that one full month, never individual
-- wet hours. This is not a proposed replacement climatology.
COPY (WITH peaks AS (
 SELECT id,station,local_date,max(precip_mm) AS event_peak FROM slots GROUP BY ALL),
 others AS (
 SELECT id,station,local_date,event_peak,count(month_peak_mm) n,avg(month_peak_mm) all_years,
 avg(month_peak_mm) FILTER(y<>year(local_date)) other_years,
 max(month_peak_mm) FILTER(y=year(local_date)) month_peak
 FROM peaks JOIN support USING(station) WHERE m=month(local_date) GROUP BY ALL)
 SELECT id,station,local_date,round(event_peak,3) event_mm,n,
 round(mx1_mm_h,3) profile_mx1,round(other_years,3) without_year_mx1,
 round(mx30_mm_h,3) profile_mx30,round(other_years*mx30_factor,3) without_year_mx30,
 round(100*(1-other_years/mx1_mm_h),2) percent_drop
 FROM others JOIN monthly USING(station) JOIN stations USING(station)
 WHERE month=month(local_date) AND IF(n=complete_months AND abs(all_years-mx1_mm_h)<1e-8
 AND n>1 AND event_peak=month_peak,true,error('monthly evidence'))
 ORDER BY percent_drop DESC) TO '../artifacts/sensitivity.csv' (HEADER);
SELECT IF(count(*)=12 AND count(DISTINCT id)=12,'ok',error('month inventory')) FROM '../artifacts/sensitivity.csv';
-- Compare clock hour with the window ending on the minute of the routine METAR.
COPY (WITH checks AS (
 SELECT * FROM (VALUES ('PNS',timestamp '2014-04-29 03:53:00'),('PNS',timestamp '2014-04-29 04:53:00'),
 ('PNS',timestamp '2014-04-29 20:53:00'),('MKE',timestamp '2000-07-02 23:52:00')) v(id,stamp_end)),
 bins AS (
 SELECT id,stamp_end,window_end,count(inches) n,
 IF(count(inches)=60,sum(inches)*25.4,NULL) AS depth
 FROM checks CROSS JOIN LATERAL (VALUES (stamp_end),(date_trunc('hour',stamp_end)+interval 1 hour)) e(window_end)
 JOIN minutes USING(id) WHERE stamp>window_end-interval 1 hour AND stamp<=window_end GROUP BY ALL)
 SELECT id,s.utc_start,round(s.precip_mm,3) AS assembled_mm,s.minute_sum_mm labelled_mm,
 max(depth) FILTER(window_end<>stamp_end) clock_ending_mm,
 stamp_end AS metar_end_lst,max(depth) FILTER(window_end=stamp_end) aligned_mm,
 regexp_extract(metar,' P([0-9]{4})',1)::INT*0.254 AS metar_mm
 FROM bins JOIN slots s USING(id) JOIN isd USING(id)
 WHERE s.lst=date_trunc('hour',stamp_end) AND t=s.utc_start+minute(stamp_end)*interval 1 minute AND kind='FM-15'
 GROUP BY ALL ORDER BY id,utc_start) TO '../artifacts/minutes.csv' (HEADER);
FROM '../artifacts/minutes.csv';
SELECT IF(count(*)=4 AND count(aligned_mm)=4 AND bool_and(aligned_mm=metar_mm)
 AND countif(id='PNS' AND assembled_mm=0 AND labelled_mm>100)=1
 AND countif(assembled_mm>100 AND labelled_mm<40 AND clock_ending_mm<40)=3,
 'ok',error('ASOS vs METAR')) FROM '../artifacts/minutes.csv';
SELECT IF(count(*)=12 AND countif(end_reports=24 AND abs(end_sum_mm-reported_mm)<0.5)=2
 AND countif(id='HBG' AND zeros_pno=17)=1 AND countif(id='ILM' AND zeros_sparse=8)=1,
 'ok',error('station evidence')) FROM '../artifacts/days.csv';
