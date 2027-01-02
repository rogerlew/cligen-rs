.bail on
SET threads=1;
CREATE TEMP TABLE target AS
 SELECT station,row_number() OVER(ORDER BY station)::INT AS sid,(lo+offset_hours)::INT AS first_t,
 (hi+offset_hours)::INT AS stop_t,offset_hours FROM stations JOIN 'factors.parquet' USING(station) WHERE factor IS NULL;
SELECT IF(count(*)=19 AND count(distinct station)=19,'ok',error('I7 targets')) FROM target;
COPY (FROM target ORDER BY sid) TO 'i7/inputs.csv' (HEADER);
SET VARIABLE files=(SELECT list('rain/'||station||'.parquet') FROM target);
CREATE TEMP TABLE target_hours AS
 SELECT sid,(hr+offset_hours)::INT AS t,((year(local_date)-1996)*12+month(local_date)-1)::INT AS m,
 round(precip_mm*100)::INT AS ticks,temp_c
 FROM hourly h JOIN target USING(station) JOIN read_parquet(getvariable('files')) r
 ON r.station=h.station AND hr=date_diff('hour',timestamp '1980-01-01',utc_start);
SELECT IF(count(*)=(SELECT sum(stop_t-first_t) FROM target) AND min(ticks)>=0 AND countif(ticks IS NULL OR temp_c IS NULL)=0,
 'ok',error('I7 input')) FROM target_hours;
COPY (FROM target_hours ORDER BY sid,t) TO 'i7/hours.parquet' (FORMAT parquet,compression zstd);
