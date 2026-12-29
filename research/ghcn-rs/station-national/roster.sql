.bail on
ATTACH 'national.duckdb' AS national (READ_ONLY);
CREATE TABLE stations AS
SELECT r.*,f.lat AS latitude,f.lon AS longitude,substr(line,32,6)::DOUBLE AS elevation_m,
 f.class AS climate_class,f.factor AS fullhart_factor
 FROM 'station-records.csv' r JOIN 'factors.parquet' f USING(station)
 JOIN read_csv('noaa.txt',columns={'line':'VARCHAR'},delim='|',header=false,quote='') ON station=substr(line,1,11)
 WHERE f.lat=substr(line,13,8)::DOUBLE AND f.lon=substr(line,22,9)::DOUBLE AND factor>0
 ORDER BY station;
SELECT if(count(*)=202 AND sum(span_hours)=39857321 AND sum(joint_observed_hours)=38569472
 AND sum(date_diff('day',first_local,last_local)+1)=1660896 AND sum(whole_years_in_span)=4246
 AND count(DISTINCT station)=202 AND min(first_local)>='1996-01-01' AND max(last_local)<'2026-01-01',
 'pass',error('national calendar')) AS calendar FROM stations;
COPY (SELECT station,latitude,longitude,offset_hours,state,first_local,last_local,elevation_m
 FROM stations ORDER BY station) TO 'sites.csv' (HEADER);
