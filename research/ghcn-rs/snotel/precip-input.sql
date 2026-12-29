.bail on
ATTACH 'screening.duckdb' AS audit (READ_ONLY);
-- All 136 overlapping hourly-era windows nest inside the strict window.
CREATE TABLE panel AS
WITH t AS (SELECT id,first_h a,end_h b FROM audit.candidates
 WHERE policy='full' AND required='temp_daily_rain_gauge')
SELECT s.id,s.name,s.state,s.lat,s.lon,s.elevation_m,s.utc_offset,
 coalesce(t.a,q.first_h) AS lo,coalesce(t.b,q.end_h) AS hi,
 if(s.era_candidate,q.first_h,0) AS era_lo,if(s.era_candidate,q.end_h,0) AS era_hi,s.full_triple AS strict_site
 FROM audit.quality q JOIN audit.station_screen s USING(id) LEFT JOIN t USING(id)
 WHERE q.field='hourly_era' AND (s.era_candidate OR s.full_triple) ORDER BY s.id;
SELECT if(count(*)=652 AND count(distinct id)=652 AND countif(strict_site)=145
 AND countif(era_hi>0)=643 AND countif(era_hi>0 AND (era_lo<lo OR era_hi>hi))=0
 AND sum(hi-lo)=111898267 AND sum(hi//24-(lo+23)//24)=4662394 AND min(lo)>=0 AND max(hi)<=403248,
 'pass',error('cohort or station clock changed')) AS cohort FROM panel;
-- Compute the number of valid labels independently from screened gap intervals.
CREATE TEMP TABLE limits AS
 SELECT p.id,field,slot_hours AS step,
 greatest(if(slot_hours=24,(lo+23)//24*24,lo),first_h) AS a,
 least(if(slot_hours=24,hi//24*24,hi),end_h) AS b,
 if(q.valid>0,greatest(b-a,0),0) AS span_h
 FROM panel p JOIN audit.quality q USING(id) WHERE field IN ('temp','rain_day','gauge','rain_direct');
CREATE TABLE expected AS
 WITH loss AS (
 SELECT id,field,sum(least(start_h+hours,b)-greatest(a,start_h)) AS missed
 FROM audit.gaps JOIN limits USING(id,field) WHERE start_h<b AND start_h+hours>a GROUP BY 1,2)
 SELECT id,field,((span_h-coalesce(missed,0))//step)::INT AS n FROM limits LEFT JOIN loss USING(id,field);
COPY (SELECT id,lo,hi,era_lo,era_hi,strict_site::INT,
 max(n) FILTER(field='temp'),max(n) FILTER(field='gauge'),max(n) FILTER(field='rain_day'),max(n) FILTER(field='rain_direct')
 FROM panel JOIN expected USING(id) GROUP BY ALL ORDER BY id) TO 'windows' (HEADER false,DELIMITER ' ');
SELECT field,sum(n) FROM expected GROUP BY 1 ORDER BY 1;
