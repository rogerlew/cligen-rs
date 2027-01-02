SET threads=1;
CREATE TEMP TABLE sites AS
SELECT station,lat,lon,elevation_m,offset_hours FROM '@SITES@/regional-sites.csv'
JOIN '@SITES@/temperature-offsets.csv' USING(station)
JOIN (SELECT DISTINCT site station FROM '@SOLAR@/artifacts/sites.csv' WHERE scope='daily-MJ') USING(station);
SELECT if(count(*)=27 AND count(DISTINCT station)=27,'ok',error('sites')) AS cohort FROM sites;
CREATE TEMP TABLE obs AS SELECT parse_filename(filename,true) station,hour,obs FROM
read_parquet('@SOLAR@/raw/fixture/inputs/*.parquet',filename=true);
CREATE TEMP TABLE ref AS SELECT parse_filename(filename,true) station,hour,truth,block FROM
read_parquet('@SOLAR@/raw/fixture/private/*.parquet',filename=true);
CREATE TEMP TABLE fc AS SELECT parse_filename(filename,true) station,hour,S2 FROM
read_parquet('@FC@/*.parquet',filename=true);
CREATE TEMP TABLE grid AS
WITH strips AS (SELECT station,first(x) FILTER (field='temperature_2m') t,
first(x) FILTER (field='dew_point_2m') td,first(x) FILTER (field='precipitation') rain,
first(x) FILTER (field='wind_u_component_10m') u,first(x) FILTER (field='wind_v_component_10m') v
FROM 'weather.parquet' GROUP BY station)
SELECT station,generate_subscripts(t,1)-1+341880 AS hour,unnest(t) t,unnest(td) dew,unnest(rain) rain,
unnest(u) u,unnest(v) v FROM strips;
CREATE TEMP TABLE calendar AS
SELECT station,hour,(TIMESTAMP '1980-01-01'+(hour+offset_hours)*INTERVAL '1 hour')::date AS date,
t,dew,rain,u,v,obs FROM grid JOIN sites USING(station) LEFT JOIN obs USING(station,hour)
WHERE date BETWEEN DATE '2019-01-01' AND DATE '2021-12-31';
SELECT if(count(*)=27*26304 AND count(DISTINCT(station,hour))=27*26304 AND
 countif(isfinite(t+dew+rain+u+v) AND rain>=0)=27*26304,'ok',error('calendar')) AS axis FROM calendar;
CREATE TEMP TABLE export AS
SELECT station,date,min(t) tmin_c,max(t) tmax_c,round(avg(dew),6) td_c,NULL::DOUBLE rh_pct,
 IF(count(obs)=24,round(sum(obs)*0.0036,5),NULL) solar_mj,
 round(avg(sqrt(u*u+v*v)),5) wind_ms,round((degrees(atan2(-avg(u),-avg(v)))+360)%360,5) wind_deg,
 round(sum(rain),4) rain_mm
FROM calendar GROUP BY station,date HAVING count(*)=24;
SELECT IF(count(*)=27*1096 AND countif(date='2020-02-29')=27,'ok',error('day count')) AS days FROM export;
CREATE TEMP TABLE cases AS
SELECT station,date,sum(truth)*0.0036 solar_mj,sum(S2)*0.0036 candidate
FROM calendar JOIN ref USING(station,hour) JOIN fc USING(station,hour)
GROUP BY station,date HAVING count(*)=24 AND min(block)>=24 AND count(truth)=24 AND count(S2)=24 AND count(obs)=0;
SELECT IF(count(*)=1008 AND count(DISTINCT station)=27 AND count(x.solar_mj)=0,
'ok',error('targets')) AS targets FROM cases JOIN export x USING(station,date);
SELECT IF(count(*)=27 AND bool_and(n=nc AND abs(mae-err)<0.000006),'ok',error('frozen S2')) AS parity
FROM (SELECT station,count(*) nc,avg(abs(candidate-solar_mj)) err FROM cases GROUP BY station)
JOIN (SELECT site AS station,n,mae FROM '@SOLAR@/artifacts/sites.csv' WHERE scope='daily-MJ' AND arm='S2') USING(station);
COPY (SELECT station,date FROM cases ORDER BY station,date) TO 'keys.csv' (HEADER);
COPY (SELECT station,date,solar_mj FROM cases ORDER BY station,date) TO 'truth.parquet' (format parquet,compression zstd);
COPY (SELECT station,date,candidate solar_mj FROM cases ORDER BY station,date) TO 'native.parquet' (format parquet,compression zstd);
COPY (SELECT station,count(*) AS days FROM cases GROUP BY station ORDER BY station) TO 'counts.csv' (header);
COPY (FROM export ORDER BY station,date) TO 'masked.parquet' (format parquet,compression zstd);
COPY (FROM sites ORDER BY station) TO 'sites.csv' (header);
