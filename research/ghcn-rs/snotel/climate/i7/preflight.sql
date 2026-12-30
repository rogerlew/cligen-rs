.bail on
SET threads=8;
SET memory_limit='9GB';
CREATE TEMP TABLE target AS SELECT * FROM stations WHERE climate_class='Dsb';
SELECT if(count(*)=139 AND count(fullhart_factor)=0 AND count(DISTINCT station)=139 AND
 sum(span_hours)=26387959 AND min(first_local)>='1996-01-01' AND max(last_local)<'2026-01-01' AND
 countif(offset_hours<>-8)=0 AND (SELECT schema_id FROM identity)='snotel-climate-v1','pass',error('station roster')) AS roster FROM target;
SELECT if(count(*)=1668 AND count(mx30_mm_h)=0 AND count(mx1_mm_h)=1668 AND
 (SELECT count(mx30_mm_h) FROM monthly)=6156,'pass',error('profile inventory')) AS profiles FROM monthly JOIN target USING(station);
CREATE TEMP TABLE inputs AS SELECT h.sid,h.t,precip_mm,temp_c,temp_grade,rain_method,review_mask,
 (year(local_date)-1996)*12+month(local_date)-1 AS m
 FROM hourly h JOIN target s USING(station,sid)
 WHERE if(h.t>=first_t AND h.t<stop_t AND local_date=date '1980-01-01'+(t//24)
 AND utc_start=timestamp '1980-01-01'+(t-offset_hours)*interval 1 hour,true,error('clock'));
SELECT if(count(*)=26387959 AND countif(precip_mm>0)=3999361 AND countif(temp_grade=0)=195294
 AND countif(precip_mm>0 AND precip_mm<0.005)=115 AND countif(precip_mm IS NULL OR temp_c IS NULL
 OR NOT isfinite(precip_mm+temp_c) OR precip_mm NOT BETWEEN 0 AND 100)=0
 AND countif(m=337 AND date '1980-01-01'+(t//24)=date '2024-02-29')>0,
 'pass',error('input masks')) AS inputs FROM inputs;
COPY (SELECT station,sid,first_t,stop_t,offset_hours,count(*) AS n,countif(temp_grade>0) AS observed_air,
 countif(rain_method=0) AS direct_rain,countif(precip_mm>0) wet_hours,countif(precip_mm>=0.005) wet_rounded,
 bit_xor(hash(t,temp_c,precip_mm,temp_grade,rain_method,review_mask)) AS signature FROM inputs JOIN target USING(sid)
 GROUP BY ALL ORDER BY station) TO 'inputs.csv' (HEADER);
SET threads=1;
COPY (SELECT sid,t,m::INT AS m,round(precip_mm*100)::INT AS ticks,temp_c FROM inputs ORDER BY sid,t)
 TO 'hours.parquet' (FORMAT parquet,compression zstd);
