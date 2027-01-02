.bail on
ATTACH 'national.duckdb' AS national (READ_ONLY);
ATTACH 'baseline.duckdb' AS baseline (READ_ONLY);
CREATE TEMP TABLE nodes AS
 SELECT substr(line,1,11) id,substr(line,13,8)::DOUBLE lat,substr(line,22,9)::DOUBLE lon,
 substr(line,32,6)::DOUBLE z FROM read_csv('noaa.txt',columns={'line':'VARCHAR'},delim='|',header=false,quote='')
 WHERE id IN (SELECT column0 FROM read_csv('dev_ids',header=false)) AND z BETWEEN -500 AND 6000;
CREATE TEMP TABLE candidates AS
 SELECT a.station,b.id donor,12742000*asin(sqrt(sin(radians(b.lat-a.latitude)/2)^2+
 cos(radians(a.latitude))*cos(radians(b.lat))*sin(radians(b.lon-a.longitude)/2)^2)) AS meters,
 b.lat,b.lon,b.z,q.element
 FROM baseline.stations a CROSS JOIN nodes b JOIN national.quality q ON q.station=b.id
 WHERE q.eligible AND q.element IN ('temperature','precipitation','dew_point_temperature')
 AND a.station<>b.id AND meters BETWEEN 1000 AND 300000
 QUALIFY row_number() OVER (PARTITION BY a.station,q.element ORDER BY meters,b.id)<=8;
COPY (SELECT * FROM candidates ORDER BY station,element,meters,donor) TO 'edges.csv' (HEADER);
SELECT element,count(*),count(DISTINCT station),count(DISTINCT donor) FROM candidates GROUP BY ALL;
SELECT if(count(*)=50 AND sum(span_hours)=11512696 AND sum(whole_years_in_span)=1240,'ok',error('roster')) AS roster
 FROM baseline.stations JOIN nodes ON station=id;
COPY (SELECT station,latitude,longitude,offset_hours,state,first_local,last_local,elevation_m
 FROM baseline.stations ORDER BY station) TO 'sites.csv' (HEADER);
