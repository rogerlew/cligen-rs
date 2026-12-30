.bail on
SET threads=6;
SET memory_limit='5GB';
ATTACH 'weather.duckdb' AS w (READ_ONLY);
CREATE TABLE element_support AS FROM w.element_support ORDER BY station,element;
CREATE TABLE sensor_review AS FROM w.sensor_review ORDER BY station,begin_utc;
CREATE TABLE links AS FROM 'weather/edges.csv' ORDER BY station,element,meters,donor;
CREATE TABLE rain_review AS FROM '../artifacts/extremes.csv' ORDER BY station,hr;
CREATE TABLE rain_alignment AS FROM 'alignment.parquet' ORDER BY station,source;
CREATE TABLE rain_fits AS FROM 'fits.csv' ORDER BY station;
CREATE TABLE rain_windows AS
 SELECT station, timestamp '1980-01-01'+hr*interval 1 hour AS utc_start,clock_level::UTINYINT AS clock_level,
 tenths/10. AS reported_mm,missing::UTINYINT AS missing_hours,route::TINYINT AS route,weight,before_mm,after_mm
 FROM 'windows.csv' ORDER BY station,hr;
SELECT IF(count(*)=count(distinct (station,utc_start)) AND countif(route>0)>0 AND countif(route<0)>0 AND countif(clock_level>0)=0
 AND bool_and(abs(after_mm-(before_mm*(1-weight)+weight*reported_mm))<1e-7),'ok',error('controls')) FROM rain_windows;
CREATE TABLE i7_factors AS FROM 'i7/factors.csv' ORDER BY station;
CREATE TABLE i7_monthly AS FROM 'i7/months.csv' ORDER BY station,month;
CREATE TABLE sites AS
 SELECT s.*,f.class AS climate_class,f.factor AS fullhart_factor,coalesce(f.factor,i.factor) AS mx30_factor,
 if(f.factor IS NULL,'I7','Fullhart') AS mx30_method,
 CASE WHEN q.eligible THEN 'eligible' WHEN q.measured>0 THEN 'partial' ELSE 'absent' END AS direction_screen,
 CASE WHEN station IN (SELECT station FROM rain_alignment WHERE pass) THEN 'D5'
 WHEN station IN (SELECT station FROM rain_windows WHERE clock_level>0 AND route>0) THEN 'O7'
 ELSE 'C5/F4' END AS rain_model
 FROM w.stations s JOIN 'factors.parquet' f USING(station) LEFT JOIN i7_factors i USING(station)
 JOIN element_support q USING(station) WHERE q.element='wind_direction' AND s.latitude=f.lat AND s.longitude=f.lon
 ORDER BY station;
SELECT IF(count(*)=1077 AND count(distinct station)=1077 AND count(fullhart_factor)=1058 AND count(mx30_factor)=1077
 AND countif(mx30_method='I7')=19 AND countif(rain_model='D5')=1035 AND min(mx30_factor)>0,'ok',error('roster')) FROM sites;
CREATE TABLE sources AS FROM w.sources UNION ALL
 SELECT NULL,'climate/'||filename,digest FROM 'inputs.csv' ORDER BY source;
SELECT IF(count(*)=count(DISTINCT source) AND countif(length(sha256)=64)=count(*),'ok',error('digests')) FROM sources;
CREATE TABLE identity AS SELECT 'station-climate-v4' AS schema_id,'US expanded joint records, retrospective' AS scope,
 DATE '1996-01-01' AS window_start, DATE '2025-12-31' AS window_end, 'fixed offset, interval start' AS hour_basis,
 version() AS duckdb_version,sha256(string_agg(source||':'||sha256,chr(10) ORDER BY source)) AS inputs_sha256 FROM sources;
CHECKPOINT;
CREATE TABLE rain_episodes AS FROM '../artifacts/clusters.csv' ORDER BY station,dt;
CREATE TABLE rain_blocks AS SELECT station,timestamp '1980-01-01'+hr*interval 1 hour AS utc_start,
 duration::UTINYINT AS duration,reported_tenths/10. AS reported_mm,applied_tenths/10. AS applied_mm
 FROM 'blocks.csv' ORDER BY station,utc_start,duration;
SELECT IF(count(*)=count(distinct (station,utc_start,duration)) AND min(reported_mm)>=0
 AND bool_and(duration IN (3,6) AND abs(reported_mm-applied_mm)<=0.05*(duration+1)+1e-9),'ok',error('blocks')) FROM rain_blocks;
