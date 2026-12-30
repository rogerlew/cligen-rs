.bail on
ATTACH 'screening.duckdb' AS sc (READ_ONLY);
CREATE TEMP TABLE s AS FROM 'stations.parquet';
SELECT if(count(*)=652 AND count(distinct id)=652 AND sum(stop-lo)=111898267 AND
 sum(stop//24-(lo+23)//24)=4662394 AND min(lo)=140256 AND max(stop)=403248 AND
 countif(stop%24<>0)=22 AND countif(lo%24<>0)=54 AND
 timestamp '1980-01-01'+(455832-87648)*interval 1 hour=timestamp '2022-01-01' AND
 timestamp '1980-01-01'+(403248-1)*interval 1 hour=timestamp '2025-12-31 23:00' AND
 date_diff('hour',date '1980-01-01',date '2020-03-01')-24=date_diff('hour',date '1980-01-01',date '2020-02-29'),
 'pass',error('axis')) FROM s;
COPY (SELECT DISTINCT replace(cell,'_',' ') p FROM s ORDER BY p) TO 'cells' (HEADER false);
COPY (SELECT 'S'||replace(id,':','_') AS Name,lat AS Latitude,lon AS Longitude,id,state
 FROM s WHERE state<>'AK' ORDER BY sid) TO 'dew-sites.csv' (HEADER);
CREATE TEMP TABLE spans AS
 SELECT id,field,slot_hours AS step,if(field='solar',1,0) AS shift_h,
 greatest(if(slot_hours=24,(lo+23)//24*24,lo),first_h+shift_h) AS a,
 least(if(slot_hours=24,stop//24*24,stop),end_h+shift_h) AS b,
 if(valid>0,greatest(b-a,0),0) AS span_h
 FROM s JOIN sc.quality USING(id) WHERE field IN ('temp','tmin_day','tmax_day','gauge','rain_day','rain_direct','humidity','dewpoint','solar','wind_speed','wind_vector');
COPY (WITH losses AS (SELECT id,field,sum(least(start_h+shift_h+hours,b)-greatest(a,start_h+shift_h)) missed
 FROM sc.gaps JOIN spans USING(id,field) WHERE start_h+shift_h<b AND start_h+shift_h+hours>a GROUP BY 1,2)
 SELECT id,field,((span_h-coalesce(missed,0))//step)::INT n FROM spans LEFT JOIN losses USING(id,field) ORDER BY id,field) TO 'expected.parquet';
COPY (SELECT field,sum(n) observations,countif(n>0) sites FROM 'expected.parquet' GROUP BY 1 ORDER BY 1) TO 'counts.csv' (HEADER);
