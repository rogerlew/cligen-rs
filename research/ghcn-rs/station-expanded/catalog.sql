-- Standalone weather supplement for research. No masked targets or model fitting.
ATTACH 'roster.duckdb' AS base (READ_ONLY);
CREATE TABLE element_support AS SELECT * REPLACE (
 if(span_hours=0,NULL,first_utc) AS first_utc, if(span_hours=0,NULL,last_utc) AS last_utc)
 FROM 'spans.parquet' ORDER BY station,element;
SELECT IF(count(*)=6462 AND count(DISTINCT (station,element))=6462 AND bool_and(
 CASE WHEN span_hours=0 THEN first_utc IS NULL AND last_utc IS NULL
 ELSE first_utc IS NOT NULL AND last_utc IS NOT NULL AND date_diff('hour',first_utc,last_utc)+1=span_hours END
 AND measured+gaps=span_hours),'ok',error('sensor support')) FROM element_support;
CREATE TABLE stations AS
 WITH vectors AS (SELECT station,count(*) AS n,min(hr) AS a,max(hr) AS b FROM 'vectors/*/*.parquet' GROUP BY station),
 sun AS (SELECT left(parse_filename(filename),11) AS station,countif(method='observed') AS n,
 min(hour) FILTER(method='observed') AS a,max(hour) FILTER(method='observed') AS b
 FROM read_parquet('energy/*.parquet',filename=true) GROUP BY station)
 SELECT s.*,if(state IN ('AK','HI'),'T13','T14') AS air_model, 'H13' AS moisture_model,
 state NOT IN ('AK','HI') AS prism,coalesce(v.n,0) AS vector_hours,v.a AS first_vector_hr,v.b AS last_vector_hr,
 CASE WHEN v.n>=720 THEN 'W5G' WHEN v.n>0 THEN 'sparse' ELSE 'spatial' END AS wind_model,
 sun.n AS solar_hours,sun.a AS first_solar_hr,sun.b AS last_solar_hr,
 if(sun.n>0,'observed/S2/F4/F0','F4/F0') AS solar_model
 FROM base.stations s LEFT JOIN vectors v USING(station) JOIN sun USING(station) ORDER BY station;
SELECT IF(count(*)=1077 AND count(DISTINCT station)=1077 AND sum(span_hours)=213529709 AND sum(vector_hours)=161220270,
 'ok',error('station support')) FROM stations;
CREATE TABLE links AS FROM 'edges.csv' WHERE element<>'precipitation' ORDER BY station,element,meters;
CREATE TABLE sources AS SELECT station,path AS source,sha256 FROM 'reports.csv'
 UNION ALL SELECT station,'USCRN/'||file,digest FROM read_csv('sun/packed/*.sources',
 columns={'station':'VARCHAR','file':'VARCHAR','digest':'VARCHAR'},header=false)
 UNION ALL SELECT NULL,filename,digest FROM 'inputs.csv' ORDER BY source;
SELECT IF(countif(station IS NOT NULL)=29991+2872 AND count(*)=count(DISTINCT source) AND bool_and(length(sha256)=64),
 'ok',error('provenance')) FROM sources;
CREATE TABLE identity AS SELECT 'ghcn-weather-supplement-v1' AS schema_id,'retrospective, unmasked' AS scope,
 DATE '1996-01-01' AS window_start, DATE '2025-12-31' AS window_end, 'fixed offset, interval start' AS hour_basis,
 version() AS duckdb_version,sha256(string_agg(source||':'||sha256,chr(10) ORDER BY source)) AS inputs_sha256 FROM sources;
CREATE TABLE sensor_review AS FROM 'sensor-review.csv' ORDER BY station,begin_utc;
