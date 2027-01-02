SET threads=1;
CREATE TEMP TABLE sites AS SELECT station,lat,lon,elevation_m,offset_hours FROM 'panel.csv';
CREATE TEMP TABLE hourly AS
 WITH arrays AS (SELECT station,first(x) FILTER(field='temperature_2m') t,
 first(x) FILTER(field='dew_point_2m') td,first(x) FILTER(field='precipitation') rain,
 first(x) FILTER(field='shortwave_radiation') solar FROM 'weather.parquet' GROUP BY station)
 SELECT station,generate_subscripts(t,1)-1+341880 AS hr,unnest(t) t,unnest(td) dew,
 unnest(rain) rain,unnest(solar) solar FROM arrays;
CREATE TEMP TABLE aux AS
 WITH clocks AS (SELECT station,hr,(TIMESTAMP '1980-01-01'+(hr+offset_hours)*INTERVAL '1 hour')::DATE AS date,
 t,dew,rain,solar FROM hourly JOIN sites USING(station))
 SELECT station,date,min(t) tmin_c,max(t) tmax_c,round(avg(dew),6) td_c,
 round(sum(solar)*0.0036,5) solar_mj,round(sum(rain),4) rain_mm
 FROM clocks WHERE date BETWEEN '2019-01-01' AND '2021-12-31'
 GROUP BY station,date HAVING count(distinct hr)=24 AND count(*)=24 AND
 countif(isfinite(t+dew+rain+solar) AND rain>=0 AND solar>=0)=24;
SELECT if(count(*)=169*1096 AND count(distinct(station,date))=169*1096 AND countif(date='2020-02-29')=169,
'ok',error('calendar')) AS dates FROM aux;
CREATE TEMP TABLE masked AS
 SELECT station,date,tmin_c,tmax_c,td_c,NULL::DOUBLE rh_pct,solar_mj,
 round(s,5) wind_ms,round(d,5) wind_deg,rain_mm FROM aux
 LEFT JOIN (SELECT * FROM 'visible.parquet' WHERE strength>=0.1) USING(station,date);
CREATE TEMP TABLE cases AS
 SELECT station,date,obs,candidate,if(os>=0.1 AND ps>=0.1 AND unknown=0,od,NULL) wind_deg,pd
 FROM 'candidates.parquet';
SELECT if(count(*)=7641 AND count(distinct(station,date))=7641 AND count(distinct station)=169
 AND count(c.wind_deg)=7598 AND countif(m.wind_ms IS NULL AND m.wind_deg IS NULL)=7641
 AND countif(obs>=0 AND candidate>=0 AND isfinite(obs+candidate))=7641,
 'ok',error('cases')) AS matched FROM cases c JOIN masked m USING(station,date);
COPY (SELECT * FROM sites ORDER BY station) TO 'data/sites.csv' (HEADER);
COPY (SELECT * FROM masked ORDER BY station,date) TO 'data/masked.parquet' (FORMAT PARQUET,COMPRESSION ZSTD);
COPY (SELECT station,date,wind_deg IS NOT NULL direction FROM cases ORDER BY station,date) TO 'data/keys.csv' (HEADER);
COPY (SELECT station,date,obs wind_ms,wind_deg FROM cases ORDER BY station,date) TO 'data/truth.parquet' (FORMAT PARQUET,COMPRESSION ZSTD);
COPY (SELECT station,date,candidate wind_ms,if(wind_deg IS NULL,NULL,pd) wind_deg FROM cases ORDER BY station,date)
 TO 'data/native.parquet' (FORMAT PARQUET,COMPRESSION ZSTD);
COPY (SELECT station,count(*) days_scored,count(wind_deg) direction_days FROM cases GROUP BY station ORDER BY station)
 TO 'data/counts.csv' (HEADER);
