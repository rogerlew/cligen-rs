CREATE TABLE sample AS WITH meta AS (
 SELECT substr(line,1,11) station,trim(substr(line,32,6))::DOUBLE AS elevation_m
 FROM read_csv('prior/hourly/ghcnh-station-list.txt',columns={'line':'VARCHAR'},delim='|',header=false,quote=''))
 SELECT s.*,lat,lon,elevation_m FROM 'sites.csv' s JOIN 'prior/stations.csv' USING(station)
 JOIN meta USING(station) JOIN 'uptake.csv' USING(station)
 WHERE elevation_m BETWEEN -500 AND 6000 AND applied>0
 ORDER BY sha256('obstime-panel-v1/'||s.station) LIMIT 48;
SELECT IF(count(*)=48 AND count(DISTINCT station)=48 AND countif(station IN (SELECT station FROM 'prior/panel.csv'))=0,
 'ok',error('panel')) FROM sample;
COPY (FROM sample ORDER BY station) TO 'panel.csv' (HEADER);
COPY (SELECT station,cohort,first_year,round(coverage,4) AS coverage FROM sample ORDER BY station)
 TO '../artifacts/panel.csv' (HEADER);
SELECT sum(h1+h6+h12+h24) FROM sample JOIN 'prior/counts.csv' USING(station);
