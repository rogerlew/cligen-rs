CREATE TABLE sample AS
WITH a AS (SELECT DISTINCT station FROM 'alignment.parquet' WHERE pass),
meta AS (SELECT substr(line,1,11) station,trim(substr(line,32,6))::DOUBLE AS elevation_m
 FROM read_csv('hourly/ghcnh-station-list.txt',columns={'line':'VARCHAR'},delim='|',header=false,quote=''))
SELECT s.*,lat,lon,elevation_m,a.station IS NOT NULL AS aligned
 FROM 'sites.csv' s JOIN 'stations.csv' USING(station) JOIN meta USING(station) LEFT JOIN a USING(station)
 WHERE elevation_m BETWEEN -500 AND 6000
 QUALIFY row_number() OVER(PARTITION BY cohort,aligned ORDER BY sha256('combined-panel-v1/'||s.station))<=12;
SELECT cohort,aligned,count(*),min(coverage),max(coverage),sum(hi-lo) FROM sample GROUP BY ALL ORDER BY 1,2;
SELECT IF(count(*)=48 AND count(DISTINCT station)=48,'ok',error('sample')) FROM sample;
COPY (FROM sample ORDER BY station) TO 'panel.csv' (HEADER);
COPY (SELECT station,cohort,first_year,round(coverage,4) AS coverage,aligned FROM sample ORDER BY station)
 TO '../artifacts/panel.csv' (HEADER);
