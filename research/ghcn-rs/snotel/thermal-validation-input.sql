.bail on
ATTACH 'cohort.duckdb' AS f (READ_ONLY);
ATTACH 'screening.duckdb' AS audit (READ_ONLY);
CREATE TEMP TABLE roster AS SELECT (row_number() OVER(ORDER BY id)-1)::INT sid,id,state,lat,lon,
 elevation_m,utc_offset,lo,hi AS stop,reserved_site,round((lat+90)*4)::INT||'_'||round((lon+180)*4)::INT AS cell
 FROM f.stations ;
SELECT if(count(*)=652 AND countif(reserved_site)=118 AND count(DISTINCT cell)=479 AND countif(state='AK')=30
 AND min(lo)=140256 AND max(stop)=403248 AND sum(stop-lo)=111898267 AND
 countif(utc_offset<>if(state='AK',-9,-8))=0,'pass',error('validation panel')) AS roster_check FROM roster;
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
COPY (FROM roster ORDER BY sid) TO 'stations.parquet';
