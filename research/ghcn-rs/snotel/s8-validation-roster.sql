.bail on
SET threads=2;
SET memory_limit='1450MB';
ATTACH 'cohort.duckdb' AS f (READ_ONLY);
ATTACH 'screening.duckdb' AS audit (READ_ONLY);
CREATE TEMP TABLE extra AS
WITH span AS (
 SELECT id,min(yr) AS y0,max(yr) AS y1 FROM audit.annual ANTI JOIN f.stations USING(id)
 WHERE field='temp' AND yr>=1996 AND accepted_h>=0.9*calendar_h GROUP BY id
), limits AS (SELECT id,
 greatest(first_h,date_diff('hour',DATE '1980-01-01',make_date(y0,1,1)))::INT AS lo,
 least(end_h,date_diff('hour',DATE '1980-01-01',make_date(y1+1,1,1)))::INT AS stop
 FROM span JOIN audit.quality USING(id) WHERE field='temp'),
g AS (SELECT id,least(start_h+hours,stop)-greatest(start_h,lo) AS gap
 FROM limits JOIN audit.gaps USING(id) WHERE field='temp' AND start_h<stop AND start_h+hours>lo),
good AS (SELECT id,lo,stop FROM limits LEFT JOIN g USING(id)
 GROUP BY id,lo,stop HAVING stop-lo-coalesce(sum(gap),0)>=87660
 AND coalesce(sum(gap),0)<=(stop-lo)*0.10 AND coalesce(max(gap),0)<=2160
 AND coalesce(sum(gap) FILTER(gap>=720),0)<=(stop-lo)*0.05)
SELECT id,state,lat,lon,elevation_m,utc_offset,lo,stop,true AS reserved_site,
 round((lat+90)*4)::INT||'_'||round((lon+180)*4)::INT AS cell
 FROM good JOIN audit.stations USING(id);
SELECT if(count(*)=41 AND countif(state='AK')=8 AND countif(stop<=368184 OR lo<140256)=0,
 'pass',error('new site selection')) AS new_sites FROM extra;
CREATE TEMP TABLE roster AS
 WITH combined AS (SELECT id,state,lat,lon,elevation_m,utc_offset,lo,hi AS stop,reserved_site,
 round((lat+90)*4)::INT||'_'||round((lon+180)*4)::INT AS cell,false AS fresh FROM f.stations
 UNION ALL SELECT *,true AS fresh FROM extra)
 SELECT (row_number() OVER(ORDER BY fresh,id)-1)::INT AS sid,* FROM combined;
SELECT if(count(*)=693 AND count(DISTINCT id)=693 AND countif(reserved_site)=159
 AND count(DISTINCT cell)=506 AND countif(utc_offset<>if(state='AK',-9,-8))=0,
 'pass',error('roster')) AS roster_check FROM roster;
COPY (FROM roster ORDER BY sid) TO 'stations.parquet';
COPY (SELECT DISTINCT replace(cell,'_',' ') AS point FROM extra WHERE cell NOT IN
 (SELECT cell FROM roster WHERE NOT fresh) ORDER BY 1) TO 'cells' (HEADER false);
COPY (SELECT 'S'||replace(id,':','_') AS Name,lat AS Latitude,lon AS Longitude,id,state
 FROM extra WHERE state<>'AK' ORDER BY id) TO 'new-sites.csv' (HEADER);
COPY (WITH limits AS (
 SELECT r.id,field,slot_hours AS step,
 greatest(if(slot_hours=24,(lo+23)//24*24,lo),first_h) AS a,
 least(if(slot_hours=24,stop//24*24,stop),end_h) AS b,
 if(valid>0,greatest(b-a,0),0) AS span_h
 FROM roster r JOIN audit.quality USING(id) WHERE field IN ('temp','tmin_day','tmax_day')),
loss AS (
 SELECT id,field,sum(least(start_h+hours,b)-greatest(a,start_h)) AS missed
 FROM audit.gaps JOIN limits USING(id,field) WHERE start_h<b AND start_h+hours>a GROUP BY 1,2),
expected AS (SELECT id,field,((span_h-coalesce(missed,0))//step)::INT AS n FROM limits LEFT JOIN loss USING(id,field))
SELECT sid,id,lo,stop,max(n) FILTER(field='temp'),max(n) FILTER(field='tmin_day'),max(n) FILTER(field='tmax_day'),reserved_site::INT
 FROM roster JOIN expected USING(id) GROUP BY ALL ORDER BY sid) TO 'windows' (HEADER false,DELIMITER ' ');
